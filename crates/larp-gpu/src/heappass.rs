//! Parallel helper threads for the per-frame heap buffer-view pass
//! (`crate::draw` `heap_buffers`), gated on `HostPolicy::heap_pass_helpers`
//! (`LARP_AMD_HEAP_PASS_HELPERS`; default auto on native Radeon, `0` off
//! elsewhere).
//!
//! Adapted from VGLALALA/vodka-rdna `c5764df` (GPL-3.0) and VIctory Bogdy
//! V2.8 `heappass.rs` (GPL-3.0).
//!
//! Making a slot descriptor is already safe from any thread (`VIEW_STRIPES`
//! locks per slot and publishes the key only after the descriptor is written).
//! When a pass has at least [`min_views`] dirty buffer slots, the persistent
//! helper pool builds them in parallel chunks while the pass thread takes its
//! own share; the pass thread's serial loop then hits cached slot keys and
//! records per-slot bookkeeping safely on the pass thread.

use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};

/// Most helper threads started.
const MOST: usize = 6;
/// Default minimum dirty buffer slots before waking the helpers.
const DEFAULT_MIN: usize = 128;
/// Maximum slots claimed per chunk.
const MOST_CHUNK: usize = 16;

/// Resolves the helper count from the policy setting and logical thread count.
fn resolve_helpers(setting: usize, logical_threads: usize) -> usize {
    if setting == 0 {
        0
    } else if setting == crate::vendor::HEAP_PASS_HELPERS_AUTO {
        (logical_threads / 2).clamp(1, 4)
    } else {
        setting.min(MOST)
    }
}

/// Parses `LARP_AMD_HEAP_PASS_MIN` (default 128, at least 1).
fn parse_min(value: Option<&str>) -> usize {
    value
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|&n| n >= 1)
        .unwrap_or(DEFAULT_MIN)
}

/// Minimum dirty buffer slots before waking helper threads.
pub(crate) fn min_views() -> usize {
    static MIN: OnceLock<usize> = OnceLock::new();
    *MIN.get_or_init(|| parse_min(std::env::var("LARP_AMD_HEAP_PASS_MIN").ok().as_deref()))
}

fn pool() -> Option<&'static Arc<Pool>> {
    if !crate::vendor::selected() {
        return None;
    }
    static POOL: OnceLock<Option<Arc<Pool>>> = OnceLock::new();
    POOL.get_or_init(|| {
        let asked = resolve_helpers(
            crate::vendor::policy().heap_pass_helpers,
            crate::host::effective_frame_threads(),
        );
        if asked == 0 {
            return None;
        }
        let pool = Pool::start(asked, "larp-heap-pass")?;
        tracing::info!(
            helpers = pool.threads,
            min = min_views(),
            "heap buffer views pass: parallel helpers active (LARP_AMD_HEAP_PASS_HELPERS)"
        );
        Some(pool)
    })
    .as_ref()
}

/// Runs `make(i)` for every `i` in `0..len` across the helper pool and the
/// calling thread, returning only after every helper has finished the batch.
/// Returns `false` when disabled, below [`min_views`], or busy (caller runs
/// serially as before).
pub(crate) fn premake(len: usize, make: &(dyn Fn(usize) + Sync)) -> bool {
    if len < min_views() || !crate::vendor::selected() {
        return false;
    }
    pool().is_some_and(|p| p.run(len, make))
}

/// Slots per claimed chunk: about eight chunks per worker, clamped to `1..=MOST_CHUNK`.
fn chunk_size(len: usize, workers: usize) -> usize {
    (len / (workers.max(1) * 8)).clamp(1, MOST_CHUNK)
}

/// Index range for `chunk`, if it lies within `0..len`.
fn chunk_range(chunk: usize, size: usize, len: usize) -> Option<std::ops::Range<usize>> {
    let start = chunk.checked_mul(size)?;
    (start < len).then(|| start..(start + size).min(len))
}

struct Batch<'a> {
    next: AtomicUsize,
    size: usize,
    len: usize,
    make: &'a (dyn Fn(usize) + Sync),
}

impl Batch<'_> {
    fn work(&self) -> usize {
        let mut ran = 0;
        while let Some(range) = chunk_range(self.next.fetch_add(1, Ordering::Relaxed), self.size, self.len) {
            range.for_each(self.make);
            ran += 1;
        }
        ran
    }
}

#[derive(Clone, Copy)]
struct Posted(*const Batch<'static>);
// SAFETY: `Batch` holds only an atomic counter and a `Sync` reference, and
// `Retire` waits until every helper exits before the stack frame returns.
unsafe impl Send for Posted {}

struct State {
    job: Option<Posted>,
    epoch: u64,
    active: usize,
    closed: bool,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    idle: Condvar,
}

struct Pool {
    shared: Arc<Shared>,
    threads: usize,
}

fn lock(m: &Mutex<State>) -> MutexGuard<'_, State> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Pool {
    fn start(threads: usize, name: &str) -> Option<Arc<Self>> {
        let shared = Arc::new(Shared {
            state: Mutex::new(State { job: None, epoch: 0, active: 0, closed: false }),
            wake: Condvar::new(),
            idle: Condvar::new(),
        });
        let mut started = 0;
        for i in 0..threads {
            let s = Arc::clone(&shared);
            if std::thread::Builder::new().name(format!("{name}-{i}")).spawn(move || s.helper()).is_ok() {
                started += 1;
            }
        }
        if started == 0 {
            return None;
        }
        if started < threads {
            tracing::warn!(started, threads, "heap pass helpers: started fewer threads than requested");
        }
        Some(Arc::new(Self { shared, threads: started }))
    }

    fn run(&self, len: usize, make: &(dyn Fn(usize) + Sync)) -> bool {
        let batch = Batch { next: AtomicUsize::new(0), size: chunk_size(len, self.threads + 1), len, make };
        {
            let mut s = lock(&self.shared.state);
            if s.job.is_some() || s.closed {
                return false;
            }
            s.job = Some(Posted(std::ptr::from_ref(&batch).cast()));
            s.epoch = s.epoch.wrapping_add(1);
        }
        self.shared.wake.notify_all();
        let _retire = Retire(&self.shared);
        batch.work();
        true
    }

    #[cfg(test)]
    fn close(&self) {
        lock(&self.shared.state).closed = true;
        self.shared.wake.notify_all();
    }
}

impl Shared {
    fn helper(&self) {
        let mut seen = 0;
        loop {
            let posted = {
                let mut s = lock(&self.state);
                loop {
                    if s.closed {
                        return;
                    }
                    if let Some(p) = s.job
                        && s.epoch != seen
                    {
                        seen = s.epoch;
                        s.active += 1;
                        break p;
                    }
                    s = self.wake.wait(s).unwrap_or_else(std::sync::PoisonError::into_inner);
                }
            };
            let _leave = Leave(self);
            // SAFETY: valid until `Retire` observes `active == 0`.
            let batch = unsafe { &*posted.0 };
            let _ = std::panic::catch_unwind(AssertUnwindSafe(|| batch.work()));
        }
    }
}

struct Leave<'a>(&'a Shared);

impl Drop for Leave<'_> {
    fn drop(&mut self) {
        let mut s = lock(&self.0.state);
        s.active -= 1;
        if s.active == 0 {
            self.0.idle.notify_all();
        }
    }
}

struct Retire<'a>(&'a Shared);

impl Drop for Retire<'_> {
    fn drop(&mut self) {
        let mut s = lock(&self.0.state);
        s.job = None;
        while s.active != 0 {
            s = self.0.idle.wait(s).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;

    #[test]
    fn resolves_auto_and_clamped_counts() {
        assert_eq!(resolve_helpers(0, 16), 0);
        assert_eq!(resolve_helpers(crate::vendor::HEAP_PASS_HELPERS_AUTO, 2), 1);
        assert_eq!(resolve_helpers(crate::vendor::HEAP_PASS_HELPERS_AUTO, 6), 3);
        assert_eq!(resolve_helpers(crate::vendor::HEAP_PASS_HELPERS_AUTO, 32), 4);
        assert_eq!(resolve_helpers(3, 16), 3);
        assert_eq!(resolve_helpers(99, 16), MOST);
    }

    #[test]
    fn parses_min_threshold_with_128_default() {
        assert_eq!(parse_min(None), 128);
        assert_eq!(parse_min(Some("0")), 128);
        assert_eq!(parse_min(Some("bad")), 128);
        assert_eq!(parse_min(Some(" 64 ")), 64);
        assert_eq!(parse_min(Some("1")), 1);
    }

    #[test]
    fn unselected_vendor_runs_nothing() {
        if !crate::vendor::selected() {
            assert!(!premake(10_000, &|_| panic!("must not run when unselected")));
        }
    }

    #[test]
    fn chunks_cover_every_item_once_in_order() {
        for len in [0, 1, 15, 16, 17, 127, 128, 1000, 2500] {
            for workers in [1, 2, 4, 7] {
                let size = chunk_size(len, workers);
                assert!((1..=MOST_CHUNK).contains(&size));
                let mut covered = Vec::new();
                let mut chunk = 0;
                while let Some(r) = chunk_range(chunk, size, len) {
                    assert!(!r.is_empty() && r.len() <= size);
                    covered.extend(r);
                    chunk += 1;
                }
                assert_eq!(covered, (0..len).collect::<Vec<_>>());
                assert!(chunk_range(chunk + 5, size, len).is_none());
            }
        }
        assert!(chunk_range(usize::MAX, 16, 10).is_none());
    }

    #[test]
    fn pool_runs_every_item_once_and_handles_reentrancy_and_panics() {
        let pool = Pool::start(3, "test-heap-pass").expect("threads");
        for len in [1, 128, 2500] {
            let counts: Vec<AtomicU32> = (0..len).map(|_| AtomicU32::new(0)).collect();
            assert!(pool.run(len, &|i| {
                counts[i].fetch_add(1, Ordering::Relaxed);
            }));
            assert!(counts.iter().all(|c| c.load(Ordering::Relaxed) == 1));
            let s = lock(&pool.shared.state);
            assert!(s.job.is_none() && s.active == 0);
        }
        let inner = Mutex::new(None);
        assert!(pool.run(100, &|i| {
            if i == 0 {
                *inner.lock().unwrap() = Some(pool.run(10, &|_| {}));
            }
        }));
        assert_eq!(*inner.lock().unwrap(), Some(false));

        let poster = std::thread::current().id();
        let ran = AtomicU32::new(0);
        assert!(pool.run(400, &|_| {
            ran.fetch_add(1, Ordering::Relaxed);
            if std::thread::current().id() != poster {
                panic!("helper panic");
            }
            std::thread::sleep(std::time::Duration::from_micros(50));
        }));
        assert!(ran.load(Ordering::Relaxed) >= 1);
        let counts: Vec<AtomicU32> = (0..300).map(|_| AtomicU32::new(0)).collect();
        assert!(pool.run(300, &|i| {
            counts[i].fetch_add(1, Ordering::Relaxed);
        }));
        assert!(counts.iter().all(|c| c.load(Ordering::Relaxed) == 1));
        pool.close();
    }
}
