//! Colour of a presented frame without the title's interface, for FSR frame
//! generation's UI exclusion (`hudless` input), gated on
//! `HostPolicy::fsr_hudless` (`LARP_AMD_FSR_HUDLESS`; default ON on Radeon,
//! OFF elsewhere).
//!
//! Adapted from VIctory Bogdy `hudless.rs` (GPL-3.0).
//!
//! When the interface is drawn into the presented texture by the title's
//! single-triangle interface composite (`INTERFACE_COMPOSITE`), the texture
//! before that draw is copied into a trimmable ring of 2..=6 textures, held
//! by an `Arc<()>` lease until the FSR FG command list completes, and passed
//! to `fsrfg::Context::generate` (only when dimensions match the output size
//! so the runtime never fails with `DXGI_ERROR_INVALID_CALL`).

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};

use windows::Win32::Graphics::Direct3D12::{
    D3D12_HEAP_FLAG_NONE, D3D12_HEAP_PROPERTIES, D3D12_HEAP_TYPE_DEFAULT,
    D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_TEXTURE2D, D3D12_RESOURCE_FLAG_NONE,
    D3D12_RESOURCE_STATE_COPY_DEST, ID3D12Resource,
};
use windows::core::Interface;

use crate::host::HostList;
use crate::object::This;
use crate::pipeline::host::HostPipeline;

/// The title's interface composite shader content hashes (blake3 first 16 hex digits).
pub(crate) const INTERFACE_COMPOSITE: [&str; 2] = ["0602c2384acbb3b2", "a78d088fa55aa495"];

const RING_MAX: usize = 6;
const RING_START: usize = 2;
const RING_IDLE_MS: u64 = 10_000;

/// Whether HUD-less capture is enabled by host policy (`HostPolicy::fsr_hudless`).
#[inline]
pub(crate) fn enabled() -> bool {
    crate::vendor::selected() && crate::vendor::policy().fsr_hudless
}

/// Fast per-draw check: true only when enabled and FSR frame generation is active.
#[inline]
pub(crate) fn wanted() -> bool {
    enabled()
        && crate::dlssfg::generated_each() != 0
        && crate::dlssfg::running() == Some(crate::dlssfg::Generator::Fsr)
}

fn ring_trim() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        !std::env::var("LARP_AMD_FSR_HUDLESS_TRIM")
            .ok()
            .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
    })
}

fn ring_first(trim: bool) -> usize {
    if trim { RING_START.min(RING_MAX) } else { RING_MAX }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

static HUD_HELD: Mutex<Vec<(usize, Weak<()>)>> = Mutex::new(Vec::new());

/// Leases `texture` while FSR frame generation reads it so the ring never
/// overwrites an in-flight HUD-less copy.
pub(crate) fn hold(texture: &ID3D12Resource) -> Option<Arc<()>> {
    if !enabled() || crate::dlssfg::running() != Some(crate::dlssfg::Generator::Fsr) {
        return None;
    }
    let lease = Arc::new(());
    let mut held = lock(&HUD_HELD);
    held.retain(|(_, l)| l.strong_count() > 0);
    held.push((texture.as_raw() as usize, Arc::downgrade(&lease)));
    Some(lease)
}

/// Drops a pending copy `id` recorded in a list that was skipped or reset unsubmitted.
pub(crate) fn cancel(id: u64) {
    if id == 0 {
        return;
    }
    let mut pending = lock(&HUD_PENDING);
    if let Some(i) = pending.iter().position(|c| c.id == id) {
        pending.swap_remove(i);
    }
}

static SHOWN: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
static SHOWN_NEXT: AtomicU32 = AtomicU32::new(0);

struct Copied {
    id: u64,
    target: usize,
    texture: ID3D12Resource,
}

static HUD_PENDING: Mutex<Vec<Copied>> = Mutex::new(Vec::new());
static HUD_SUBMITTED: Mutex<Vec<Copied>> = Mutex::new(Vec::new());
static HUD_NEXT_ID: AtomicU64 = AtomicU64::new(0);

struct RingTextures {
    size: [u32; 2],
    format: i32,
    textures: Vec<ID3D12Resource>,
    desc: D3D12_RESOURCE_DESC,
}

static HUD_TEXTURES: Mutex<Option<RingTextures>> = Mutex::new(None);
static RING_WANTED_MS: AtomicU64 = AtomicU64::new(0);

static HUD_COUNTS: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];
const HUD_COPIES: usize = 0;
const HUD_TAGGED: usize = 1;
const HUD_MISSING: usize = 2;
const HUD_AGAIN: usize = 3;
const HUD_BUSY: usize = 4;

fn create_ring_texture(desc: &D3D12_RESOURCE_DESC) -> Option<ID3D12Resource> {
    let host = crate::host::host()?;
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let mut resource: Option<ID3D12Resource> = None;
    // SAFETY: plain committed texture creation on the live host device.
    unsafe {
        host.device
            .CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                desc,
                D3D12_RESOURCE_STATE_COPY_DEST,
                None,
                &mut resource,
            )
            .ok()?;
    }
    resource
}

fn hudless_texture(target: &ID3D12Resource, id: u64) -> Option<ID3D12Resource> {
    // SAFETY: live resource.
    let desc = unsafe { target.GetDesc() };
    let plain = desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
        && desc.DepthOrArraySize == 1
        && desc.MipLevels == 1
        && desc.SampleDesc.Count == 1;
    if !plain {
        return None;
    }
    let format = desc.Format;
    let size = [desc.Width as u32, desc.Height];
    let mut slot = lock(&HUD_TEXTURES);
    if slot.as_ref().is_none_or(|t| t.size != size || t.format != format.0) {
        let mut ours = desc;
        ours.Format = format;
        ours.Flags = D3D12_RESOURCE_FLAG_NONE;
        ours.Alignment = 0;
        let textures = (0..ring_first(ring_trim()))
            .map(|_| create_ring_texture(&ours))
            .collect::<Option<Vec<_>>>()?;
        *slot = Some(RingTextures { size, format: format.0, textures, desc: ours });
    }
    RING_WANTED_MS.store(crate::host::now_ms(), Ordering::Relaxed);
    let textures = &slot.as_ref()?.textures;
    let pending = lock(&HUD_PENDING);
    let submitted = lock(&HUD_SUBMITTED);
    let held = lock(&HUD_HELD);
    let busy = |t: &ID3D12Resource| {
        let at = t.as_raw() as usize;
        pending.iter().chain(submitted.iter()).any(|c| c.texture.as_raw() as usize == at)
            || held.iter().any(|(a, l)| *a == at && l.strong_count() > 0)
    };
    let count = textures.len();
    for i in 0..count {
        let pick = (id as usize + i) % count;
        if !busy(&textures[pick]) {
            return Some(textures[pick].clone());
        }
    }
    drop((pending, submitted, held));
    if ring_trim() && count < RING_MAX {
        let ring = slot.as_mut()?;
        if let Some(more) = create_ring_texture(&ring.desc) {
            ring.textures.push(more.clone());
            tracing::debug!(textures = ring.textures.len(), "FSR HUD-less ring grew (LARP_AMD_FSR_HUDLESS_TRIM)");
            return Some(more);
        }
    }
    HUD_COUNTS[HUD_BUSY].fetch_add(1, Ordering::Relaxed);
    None
}

fn trim_ring() {
    if !ring_trim() || wanted() {
        return;
    }
    if crate::host::now_ms().saturating_sub(RING_WANTED_MS.load(Ordering::Relaxed)) < RING_IDLE_MS {
        return;
    }
    let mut slot = lock(&HUD_TEXTURES);
    if slot.is_none() {
        return;
    }
    let idle = lock(&HUD_PENDING).is_empty()
        && lock(&HUD_SUBMITTED).is_empty()
        && lock(&HUD_HELD).iter().all(|(_, l)| l.strong_count() == 0);
    if idle {
        let gone = slot.take();
        drop(slot);
        tracing::debug!(
            textures = gone.map_or(0, |r| r.textures.len()),
            "FSR HUD-less ring released after 10 s idle"
        );
    }
}

/// Copies the presented color target right before the title's interface
/// composite triangle draw when `wanted()` is true.
pub(crate) fn before_target_draw(list: &HostList, target: This, pipeline: &HostPipeline, triangle: bool) {
    if !triangle || !wanted() {
        return;
    }
    let Some(host_texture) = crate::resource::host_copy(target) else { return };
    let texture = &host_texture.texture;
    let shown = texture.as_raw() as usize;
    if !SHOWN.iter().any(|s| s.load(Ordering::Relaxed) == shown) {
        return;
    }
    let composite = INTERFACE_COMPOSITE
        .iter()
        .all(|hash| pipeline.stages.iter().any(|s| s.shader.hash == *hash));
    if !composite {
        return;
    }
    if list.hudless() != 0 {
        HUD_COUNTS[HUD_AGAIN].fetch_add(1, Ordering::Relaxed);
        return;
    }
    let Some(layout) = list.layout_of_now(&host_texture, 0) else { return };
    let id = HUD_NEXT_ID.fetch_add(1, Ordering::Relaxed) + 1;
    let Some(copy) = hudless_texture(texture, id) else { return };
    let [to, back] = crate::barriers::around(
        texture,
        crate::barriers::WHOLE,
        layout,
        crate::barriers::ACCESS_COPY_SOURCE,
    );
    list.flush_pending_barriers();
    crate::barriers::record_textures(&list.list, std::slice::from_ref(&to));
    // SAFETY: open list; source transitioned to copy-source, destination is copy-dest.
    unsafe { list.list.CopyResource(&copy, texture) };
    crate::barriers::record_textures(&list.list, std::slice::from_ref(&back));
    list.keep(&copy);
    static ONCE: AtomicBool = AtomicBool::new(false);
    let first_desc = (!ONCE.swap(true, Ordering::Relaxed)).then(|| {
        // SAFETY: live texture.
        unsafe { texture.GetDesc() }
    });
    list.hold(Box::new(host_texture));
    let mut pending = lock(&HUD_PENDING);
    pending.retain(|c| id.saturating_sub(c.id) < 16);
    pending.push(Copied { id, target: shown, texture: copy });
    drop(pending);
    list.mark_hudless(id);
    HUD_COUNTS[HUD_COPIES].fetch_add(1, Ordering::Relaxed);
    if let Some(desc) = first_desc {
        tracing::info!(
            width = desc.Width,
            height = desc.Height,
            format = desc.Format.0,
            pipeline = %pipeline.name,
            "FSR frame generation: capturing HUD-less picture before interface composite (LARP_AMD_FSR_HUDLESS)"
        );
    }
}

/// Promotes copy `id` from pending to submitted in submission order.
pub(crate) fn submitted(id: u64) {
    if id == 0 {
        return;
    }
    let copied = {
        let mut pending = lock(&HUD_PENDING);
        pending.iter().position(|c| c.id == id).map(|i| pending.swap_remove(i))
    };
    if let Some(copied) = copied {
        let mut submitted = lock(&HUD_SUBMITTED);
        if submitted.len() >= 8 {
            submitted.remove(0);
        }
        submitted.push(copied);
    }
}

/// Registers `shown` as a presented texture and returns the matching HUD-less
/// copy submitted since its last present, if any.
pub(crate) fn presented(shown: &ID3D12Resource) -> Option<ID3D12Resource> {
    if !enabled() {
        return None;
    }
    let shown_addr = shown.as_raw() as usize;
    if !SHOWN.iter().any(|s| s.load(Ordering::Relaxed) == shown_addr) {
        SHOWN[SHOWN_NEXT.fetch_add(1, Ordering::Relaxed) as usize % SHOWN.len()]
            .store(shown_addr, Ordering::Relaxed);
    }
    let mut submitted = lock(&HUD_SUBMITTED);
    let first = submitted.iter().position(|c| c.target == shown_addr).map(|i| submitted.remove(i));
    submitted.retain(|c| c.target != shown_addr);
    drop(submitted);
    if first.is_some() {
        HUD_COUNTS[HUD_TAGGED].fetch_add(1, Ordering::Relaxed);
    } else if wanted() {
        HUD_COUNTS[HUD_MISSING].fetch_add(1, Ordering::Relaxed);
    }
    static REPORT: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut report = lock(&REPORT);
    let now = std::time::Instant::now();
    if report.is_none_or(|last| now.duration_since(last) >= std::time::Duration::from_secs(10)) {
        *report = Some(now);
        drop(report);
        trim_ring();
        let take = |n: usize| HUD_COUNTS[n].swap(0, Ordering::Relaxed);
        let copies = take(HUD_COPIES);
        let tagged = take(HUD_TAGGED);
        let missing = take(HUD_MISSING);
        let again = take(HUD_AGAIN);
        let busy = take(HUD_BUSY);
        if copies != 0 || tagged != 0 || missing != 0 || busy != 0 {
            tracing::debug!(copies, tagged, missing, again, busy, "FSR HUD-less copies, last 10 s");
        }
    }
    first.map(|c| c.texture)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unselected_vendor_captures_nothing_and_ring_trim_defaults_start_at_two() {
        if !crate::vendor::selected() {
            assert!(!enabled());
            assert!(!wanted());
        }
        assert_eq!(ring_first(false), 6);
        assert_eq!(ring_first(true), RING_START);
        assert_eq!(INTERFACE_COMPOSITE.len(), 2);
    }
}
