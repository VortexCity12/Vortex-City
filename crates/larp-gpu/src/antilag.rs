// The interface id, structures, bit field and call sequence below follow
// AMD's `ffx_antilag2_dx12.h` (Anti-Lag 2.0 SDK), which carries this notice:
//
// Copyright (c) 2024 Advanced Micro Devices, Inc. All rights reserved.
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

//! Radeon Anti-Lag 2 (opt-in driver low-latency mode,
//! `LARP_AMD_ANTILAG2=1`, native Radeon only): calls `UpdateAntiLagState` on
//! the already-loaded `amdxc64.dll`'s `IAmdExtAntiLagApi` before each in-game
//! tick. Automatically pauses while frame generation runs unless
//! `LARP_AMD_ANTILAG2_WITH_FG=1` is set.
//!
//! Adapted from VIctory Bogdy `antilag.rs` (GPL-3.0). Off by default so the
//! hot-path cost on both AMD (default) and other adapters is a single
//! `Relaxed` atomic load.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Instant;

use windows::core::{GUID, Interface};

pub const SWITCH: &str = "LARP_AMD_ANTILAG2";
pub const MAX_FPS_SWITCH: &str = "LARP_AMD_ANTILAG2_MAX_FPS";
pub const WITH_FG_SWITCH: &str = "LARP_AMD_ANTILAG2_WITH_FG";

/// `IAmdExtAntiLagApi` interface ID.
const IID_ANTILAG_API: GUID = GUID::from_u128(0x44085fbe_e839_40c5_bf38_0ebc5ab4d0a6);

#[repr(C)]
struct Vtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    update_anti_lag_state: unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32,
}

#[repr(C)]
struct StateV1 {
    size: u32,
    version: u32,
    mode: u32,
    control: *const u8,
    control_length: u32,
    max_fps: u32,
}

#[repr(C)]
struct SignalsV2 {
    size: u32,
    version: u32,
    flags: u32,
    frame_index: u64,
    reserved: [u64; 19],
}

const _: () = assert!(size_of::<StateV1>() == 32 && size_of::<SignalsV2>() == 176);
const _: () = assert!(
    std::mem::offset_of!(StateV1, control) == 16
        && std::mem::offset_of!(SignalsV2, frame_index) == 16
);

const MODE_ON: u32 = 1;
const MODE_OFF: u32 = 2;

const SIGNAL_END_OF_FRAME: u32 = 1 << 5;

struct Api {
    iface: usize,
}

impl Api {
    fn update(&self, data: *mut c_void) -> i32 {
        let this = self.iface as *mut c_void;
        // SAFETY: live `IAmdExtAntiLagApi` COM object with null or valid v1/v2 struct.
        unsafe {
            let vtbl = *this.cast::<*const Vtbl>();
            ((*vtbl).update_anti_lag_state)(this, data)
        }
    }

    fn signal(&self, flags: u32) -> i32 {
        let mut data = SignalsV2 {
            size: size_of::<SignalsV2>() as u32,
            version: 2,
            flags,
            frame_index: 0,
            reserved: [0; 19],
        };
        self.update((&raw mut data).cast())
    }
}

pub fn asked(text: Option<&str>) -> bool {
    text.is_some_and(|t| {
        matches!(
            t.trim().to_ascii_lowercase().as_str(),
            "1" | "on" | "true" | "yes"
        )
    })
}

pub fn max_fps(text: Option<&str>) -> u32 {
    text.and_then(|t| t.trim().parse::<u32>().ok())
        .unwrap_or(0)
        .min(1000)
}

const fn word(on: bool, fps: u32) -> u64 {
    (on as u64) << 32 | fps as u64
}

const fn unword(w: u64) -> (bool, u32) {
    (w >> 32 & 1 != 0, w as u32)
}

static WANTED: AtomicU64 = AtomicU64::new(UNREAD);
static GIVEN: AtomicU64 = AtomicU64::new(NONE);
static ACTIVE: AtomicBool = AtomicBool::new(false);

const UNREAD: u64 = u64::MAX;
const NONE: u64 = u64::MAX - 1;

static API: OnceLock<Result<Api, String>> = OnceLock::new();

pub fn reload() {
    WANTED.store(
        word(
            asked(std::env::var(SWITCH).ok().as_deref()),
            max_fps(std::env::var(MAX_FPS_SWITCH).ok().as_deref()),
        ),
        Relaxed,
    );
}

#[inline]
fn wanted() -> u64 {
    let w = WANTED.load(Relaxed);
    if w != UNREAD {
        return w;
    }
    reload();
    WANTED.load(Relaxed)
}

fn with_fg() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| asked(std::env::var(WITH_FG_SWITCH).ok().as_deref()))
}

fn fg_running() -> bool {
    crate::dlssfg::generated_each() != 0 || crate::xefg::presents()
}

const fn paused_for_fg(wanted: u64, fg: bool, with_fg: bool) -> u64 {
    if wanted >= NONE {
        return wanted;
    }
    let (on, fps) = unword(wanted);
    if on && fg && !with_fg { word(false, fps) } else { wanted }
}

fn load() -> Result<Api, String> {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    let host = crate::host::host().ok_or("no host device")?;
    if !crate::vendor::policy().radeon_antilag2_eligible {
        return Err("adapter is not eligible for native Radeon Anti-Lag 2".into());
    }
    let name: Vec<u16> = "amdxc64.dll\0".encode_utf16().collect();
    // SAFETY: NUL-terminated module name; lookup only, never loads a DLL.
    let module = unsafe { GetModuleHandleW(name.as_ptr()) };
    if module.is_null() {
        return Err("amdxc64.dll is not loaded".into());
    }
    // SAFETY: loaded driver module and NUL-terminated export name.
    let create = unsafe { GetProcAddress(module, c"AmdExtD3DCreateInterface".as_ptr().cast()) }
        .ok_or("amdxc64.dll lacks AmdExtD3DCreateInterface")?;
    // SAFETY: matches `PFNAmdExtD3DCreateInterface` (`__cdecl`).
    let create: unsafe extern "C" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32 =
        unsafe { std::mem::transmute(create) };
    let mut iface: *mut c_void = std::ptr::null_mut();
    // SAFETY: live host device, interface GUID, writable out pointer.
    let hr = unsafe { create(host.device.as_raw(), &IID_ANTILAG_API, &mut iface) };
    if hr != 0 || iface.is_null() {
        return Err(format!("driver does not offer Anti-Lag 2 (hr {hr:#x})"));
    }
    let api = Api { iface: iface as usize };
    let mut state = StateV1 {
        size: size_of::<StateV1>() as u32,
        version: 1,
        mode: MODE_OFF,
        control: std::ptr::null(),
        control_length: 0,
        max_fps: 0,
    };
    let hr = api.update((&raw mut state).cast());
    if hr != 0 {
        // SAFETY: release the interface we just obtained.
        unsafe {
            let vtbl = *iface.cast::<*const Vtbl>();
            ((*vtbl).release)(iface);
        }
        return Err(format!("driver refused initial Anti-Lag 2 state (hr {hr:#x})"));
    }
    tracing::info!("Anti-Lag 2: initialized via amdxc64.dll");
    Ok(api)
}

#[cold]
fn give(wanted: u64) {
    static GIVING: Mutex<()> = Mutex::new(());
    let _one = GIVING.lock().unwrap_or_else(PoisonError::into_inner);
    if GIVEN.load(Relaxed) == wanted {
        return;
    }
    let (on, fps) = unword(wanted);
    if on && API.get().is_none() && crate::host::host().is_none() {
        return;
    }
    let api = if on {
        Some(API.get_or_init(load))
    } else {
        API.get()
    };
    let active = match api {
        None => false,
        Some(Err(why)) => {
            if on {
                tracing::info!("Anti-Lag 2: unavailable, staying off: {why}");
            }
            false
        }
        Some(Ok(api)) => {
            let mut state = StateV1 {
                size: size_of::<StateV1>() as u32,
                version: 1,
                mode: if on { MODE_ON } else { MODE_OFF },
                control: std::ptr::null(),
                control_length: 0,
                max_fps: fps,
            };
            let hr = api.update((&raw mut state).cast());
            if hr < 0 {
                tracing::warn!(hr = format_args!("{hr:#x}"), on, "Anti-Lag 2: driver refused mode update");
                false
            } else {
                tracing::info!(on, max_fps = fps, "Anti-Lag 2: mode updated");
                on
            }
        }
    };
    ACTIVE.store(active, Relaxed);
    GIVEN.store(wanted, Relaxed);
}

fn active() -> Option<&'static Api> {
    if ACTIVE.load(Relaxed) {
        API.get()?.as_ref().ok()
    } else {
        None
    }
}

static WAITS: AtomicU64 = AtomicU64::new(0);
static WAITED_US: AtomicU64 = AtomicU64::new(0);

/// Called right before each in-game tick reads input.
/// When disabled (the default), costs one `Relaxed` atomic load.
pub fn tick_begin() {
    let raw = wanted();
    if raw == word(false, 0) && !ACTIVE.load(Relaxed) {
        return;
    }
    let effective = if raw < NONE && unword(raw).0 {
        paused_for_fg(raw, fg_running(), with_fg())
    } else {
        raw
    };
    if GIVEN.load(Relaxed) != effective {
        give(effective);
    }
    let Some(api) = active() else { return };
    let before = Instant::now();
    let _ = api.update(std::ptr::null_mut());
    WAITS.fetch_add(1, Relaxed);
    WAITED_US.fetch_add(before.elapsed().as_micros() as u64, Relaxed);
}

/// Signals `MarkEndOfFrameRendering` at present when Anti-Lag 2 and frame
/// generation are both active.
pub(crate) fn frame_rendered() {
    let Some(api) = active() else { return };
    if !fg_running() {
        return;
    }
    let _ = api.signal(SIGNAL_END_OF_FRAME);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_switch_and_fps_cap() {
        for on in ["1", "on", " ON ", "true", "yes"] {
            assert!(asked(Some(on)), "{on:?}");
        }
        for off in ["0", "off", "", "2", "enabled"] {
            assert!(!asked(Some(off)), "{off:?}");
        }
        assert!(!asked(None));
        assert_eq!(max_fps(None), 0);
        assert_eq!(max_fps(Some(" 120 ")), 120);
        assert_eq!(max_fps(Some("-1")), 0);
        assert_eq!(max_fps(Some("5000")), 1000);
    }

    #[test]
    fn pauses_automatically_while_frame_generation_runs() {
        let on = word(true, 90);
        assert_eq!(paused_for_fg(on, true, false), word(false, 90));
        assert_eq!(paused_for_fg(on, true, true), on);
        assert_eq!(paused_for_fg(on, false, false), on);
        assert_eq!(paused_for_fg(word(false, 0), true, false), word(false, 0));
    }

    #[test]
    fn matches_sdk_v1_and_v2_layouts_and_guid() {
        assert_eq!(std::mem::offset_of!(StateV1, max_fps), 28);
        assert_eq!(std::mem::offset_of!(SignalsV2, flags), 8);
        assert_eq!(std::mem::offset_of!(SignalsV2, reserved), 24);
        assert_eq!(SIGNAL_END_OF_FRAME, 32);
        assert_eq!(
            format!("{IID_ANTILAG_API:?}").to_ascii_lowercase(),
            "44085fbe-e839-40c5-bf38-0ebc5ab4d0a6"
        );
    }

    #[test]
    fn is_noop_when_off() {
        tick_begin();
        frame_rendered();
        assert!(active().is_none());
    }
}
