//! `LARP_PHONE_EXPOSURE` (on by default on all GPU vendors; `0`/`off` turns it off):
//! opening or closing the in-game phone leaves scene auto-exposure easing instead of
//! snapping abruptly.
//!
//! The phone script sets a timecycle modifier as the phone appears (`+0x3c23680`) and
//! clears it as it closes (`+0x3c35f40`). Both end by writing `3` to the exposure reset
//! counter (`+0x7659800` via `+0x5b7d8f0`), which makes auto-exposure (`+0x55530a0`)
//! discard its history and snap to its target immediately. Around the phone modifier
//! (`0x89fc4a95`), this hook restores the previous counter value while preserving the
//! blur modifier and every unrelated modifier or camera-cut reset.
//!
//! Ported from `PengVIn` (`joshdude`, `phone_exposure.rs`, `GPL-3.0-or-later`),
//! `larp-more-better` (`EmanuelErnesto`, `GPL-3.0-or-later`), and `VIctory Bogdy` (`GPL-3.0`).
//! Enabled across all GPU vendors because this is a title script bug independent of GPU.

use std::sync::atomic::Ordering::{Acquire, Relaxed};
use std::sync::atomic::{AtomicI32, AtomicU32, AtomicUsize};

const KNOWN_BLAKE3: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
const SWITCH: &str = "LARP_PHONE_EXPOSURE";

/// The set by hash, whole: modifier looked up, stored with no transition, reset asked.
const SET_AT: usize = 0x3c2_3680;
const SET_BYTES: [u8; 16] = [
    0x48, 0x83, 0xec, 0x28, 0x89, 0xca, 0x48, 0x8d, 0x0d, 0x33, 0x32, 0xf2, 0x06, 0xe8, 0xae,
    0xe9,
];
/// `sub rsp, 0x28; mov edx, ecx`.
const SET_HEAD: usize = 6;

const CLEAR_AT: usize = 0x3c3_5f40;
const CLEAR_BYTES: [u8; 16] = [
    0x48, 0xb8, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x80, 0x3f, 0xb9, 0x03, 0x00, 0x00, 0x00,
    0x48,
];
/// `movabs rax, <none, strength 1>`.
const CLEAR_HEAD: usize = 10;

/// `mov [counter], ecx; ret`.
const REQUEST_AT: usize = 0x5b7_d8f0;
const REQUEST_BYTES: [u8; 7] = [0x89, 0x0d, 0x0a, 0xbf, 0xad, 0x01, 0xc3];

/// The three functions whole (set, clear, auto-exposure reader): RVA, length, FNV-1a.
const WHOLE: [(usize, usize, u64); 3] = [
    (SET_AT, 0x30, 0x2ed4_31b6_379c_cea2),
    (CLEAR_AT, 0x2c, 0xac2b_57c5_5cde_c7c1),
    (0x555_30a0, 0x1a5, 0x9e59_3af1_0098_09ac),
];

const COUNTER: usize = 0x765_9800;
/// The script's modifier, by index (-1 for none).
const MODIFIER: usize = 0xab4_bb04;
/// What a set and a clear write in the counter.
const ASKED: u32 = 3;
/// The phone's modifier, by hash.
const PHONE: u32 = 0x89fc_4a95;

static TITLES_SET: AtomicUsize = AtomicUsize::new(0);
static TITLES_CLEAR: AtomicUsize = AtomicUsize::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);
/// The phone's modifier by index, once its set has run.
static PHONE_INDEX: AtomicI32 = AtomicI32::new(-1);

fn on_unless_off(raw: Option<&str>) -> bool {
    !matches!(
        raw.map(|v| v.trim().to_ascii_lowercase()).as_deref(),
        Some("0" | "off" | "false" | "no")
    )
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    })
}

/// Runs `call`; for the phone's modifier, restores `counter` if it still holds
/// the call's own reset request (a frame that counted down in between keeps its count).
fn keeping<T>(counter: &AtomicU32, phone: bool, call: impl FnOnce() -> T) -> T {
    let before = counter.load(Relaxed);
    let got = call();
    if phone {
        let _ = counter.compare_exchange(ASKED, before, Relaxed, Relaxed);
    }
    got
}

/// Whether the modifier `current` is the phone's, whose index is `phone` once known.
fn is_phone(current: i32, phone: i32) -> bool {
    current >= 0 && current == phone
}

fn counter() -> &'static AtomicU32 {
    // SAFETY: the title's aligned word in its mapped data, for the process.
    unsafe { AtomicU32::from_ptr((BASE.load(Relaxed) + COUNTER) as *mut u32) }
}

fn modifier() -> i32 {
    // SAFETY: the title's word in its mapped data.
    unsafe { ((BASE.load(Relaxed) + MODIFIER) as *const i32).read_volatile() }
}

extern "system" fn set(hash: u32) -> u64 {
    type Set = extern "system" fn(u32) -> u64;
    // SAFETY: `detour` stored the function as it was before the hook could be reached.
    let title = unsafe { std::mem::transmute::<usize, Set>(TITLES_SET.load(Acquire)) };
    let got = keeping(counter(), hash == PHONE, || title(hash));
    if hash == PHONE {
        PHONE_INDEX.store(modifier(), Relaxed);
    }
    got
}

extern "system" fn clear() -> u64 {
    type Clear = extern "system" fn() -> u64;
    // SAFETY: as in `set`.
    let title = unsafe { std::mem::transmute::<usize, Clear>(TITLES_CLEAR.load(Acquire)) };
    let phone = is_phone(modifier(), PHONE_INDEX.load(Relaxed));
    keeping(counter(), phone, || title())
}

/// Installs the phone auto-exposure reset guard before any title thread runs.
///
/// # Safety
/// The image of `size` bytes at `base` is the supported title build, stays
/// mapped for the rest of the process, and no title thread runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize, size: usize) {
    if !on_unless_off(std::env::var(SWITCH).ok().as_deref()) {
        tracing::info!("phone exposure ({SWITCH}): off");
        return;
    }
    if !blake3_hex.eq_ignore_ascii_case(KNOWN_BLAKE3) {
        return;
    }
    let prefixes: [(&str, usize, &[u8]); 3] = [
        ("timecycle modifier set", SET_AT, &SET_BYTES),
        ("timecycle modifier clear", CLEAR_AT, &CLEAR_BYTES),
        ("exposure reset request", REQUEST_AT, &REQUEST_BYTES),
    ];
    let mut bad = Vec::new();
    for (what, at, expected) in prefixes {
        if at.checked_add(expected.len()).is_none_or(|end| end > size) {
            bad.push(format!("{what} (+{at:#x}): outside image"));
            continue;
        }
        // SAFETY: bounds checked above; mapped image before title execution.
        let found = unsafe { std::slice::from_raw_parts((base + at) as *const u8, expected.len()) };
        if found != expected {
            bad.push(format!("{what} (+{at:#x}): bytes differ"));
        }
    }
    for (at, len, hash) in WHOLE {
        if at.checked_add(len).is_none_or(|end| end > size)
            // SAFETY: inside the mapped image (checked above).
            || fnv(unsafe { std::slice::from_raw_parts((base + at) as *const u8, len) }) != hash
        {
            bad.push(format!("+{at:#x}: function hash mismatch"));
        }
    }
    if !bad.is_empty() || MODIFIER.checked_add(4).is_none_or(|end| end > size) {
        tracing::warn!(
            "phone exposure ({SWITCH}): left to the title, its bytes differ: {}",
            bad.join("; ")
        );
        return;
    }
    BASE.store(base, Relaxed);
    let hooks = [
        (
            "timecycle modifier set",
            SET_AT,
            &SET_BYTES[..SET_HEAD],
            set as *const () as usize,
            &TITLES_SET,
        ),
        (
            "timecycle modifier clear",
            CLEAR_AT,
            &CLEAR_BYTES[..CLEAR_HEAD],
            clear as *const () as usize,
            &TITLES_CLEAR,
        ),
    ];
    for (what, at, head, hook, original) in hooks {
        // SAFETY: whole instructions with no relative operand, compared above; the hooks have
        // the functions' arguments; nothing runs the title yet.
        if let Err(e) = unsafe { larp_loader::detour(base + at, head, &[], hook, original) } {
            // The set alone still does its half; the clear steps as the title's.
            tracing::warn!("phone exposure ({SWITCH}): {what} not hooked: {e}");
            return;
        }
    }
    tracing::info!("phone exposure ({SWITCH}): active (phone leaves exposure easing)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_default_on_and_honor_opt_out() {
        assert!(on_unless_off(None));
        for on in ["", "1", "on", "true", "yes"] {
            assert!(on_unless_off(Some(on)), "{on:?}");
        }
        for off in ["0", "off", "OFF", " false ", "no"] {
            assert!(!on_unless_off(Some(off)), "{off:?}");
        }
    }

    #[test]
    fn should_give_the_counter_back_what_it_held_for_the_phone() {
        for (what, phone, before, after, want) in [
            ("nothing pending", true, 0, ASKED, 0),
            ("a cut's reset pending", true, 2, ASKED, 2),
            ("another modifier", false, 0, ASKED, ASKED),
            ("a frame counted it down", true, 0, 2, 2),
        ] {
            let counter = AtomicU32::new(before);
            let got = keeping(&counter, phone, || {
                counter.store(after, Relaxed);
                7
            });
            assert_eq!((got, counter.load(Relaxed)), (7, want), "{what}");
        }
    }

    #[test]
    fn should_know_the_phone_s_modifier_once_it_was_set() {
        assert!(is_phone(3553, 3553));
        assert!(!is_phone(63, 3553), "another modifier");
        assert!(!is_phone(-1, -1), "none set, the phone's not known");
    }

    #[test]
    fn should_read_the_counter_the_request_writes() {
        let rel = i32::from_le_bytes(REQUEST_BYTES[2..6].try_into().unwrap());
        assert_eq!((REQUEST_AT + 6).wrapping_add_signed(rel as isize), COUNTER);
        assert_eq!(fnv(&REQUEST_BYTES), 0x6479_7bed_5051_5227);
    }

    #[test]
    fn should_leave_another_build_untouched() {
        let image = vec![0u8; 64];
        // SAFETY: buffer of ours, smaller than the target sites.
        unsafe { install(KNOWN_BLAKE3, image.as_ptr() as usize, image.len()) };
        assert!(image.iter().all(|&b| b == 0));
    }
}
