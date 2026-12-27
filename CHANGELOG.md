# Changelog

## 1.3.0 - Vortex-City launcher redesign

- **No shader rebuilds:** Keep your existing shader and pipeline cache (`shader-key` manifest `50b0c247e2849ec4`, `SHADER_PACK_SHA256` unchanged).
- **Twilight Skyline & Vortex backdrop:** Replaced the outer-space planet shader with a procedural 3-layer city skyline, swirling royal-purple & amber-gold atmospheric vortex, shoreline highway light trails, and animated bay water reflections (still pauses automatically while the game runs or the window is hidden).
- **Panoramic splash & floating-capsule shell:** Replaced the left sidebar and sharp polygonal chamfers with a rounded frosted-glass top navigation capsule (`Home`, `Settings`, `Saves`, `Mods`, `System`, repository/support icons, exit) and an asymmetric bottom launch dock anchored around the primary `Play` action.
- **Interactive Home Hero Dashboard:** Displays GPU/VRAM readiness, active graphics summary, primary `Play` / `Prepare & play` / `Palette Studio` actions, and three live status cards (`Shaders`, `Runtimes`, `Health`). Kept quick navigation exclusively in the top bar.
- **Unlocked Theme & Palette Studio:** Theme selection and Palette Studio are now visible and editable in **Settings → Launcher** for the default Vortex-City theme.

## 1.2.0 - Task-graph join-wake, render ring wait, startup/exposure guards & standby-RAM prefetcher

- **No shader rebuilds:** Keep your existing shader and pipeline cache (`shader-key` manifest `50b0c247e2849ec4`, `SHADER_PACK_SHA256` unchanged). All 12 new runtime switches are registered as `RUNTIME_ONLY` in the pipeline manifest.
- **Task-graph & descriptor join-wake (`LARP_JOIN_WAKE`):** On the title's main thread, entering an incomplete task-graph join (`TaskGraph_WaitAndReset`) or descriptor wait (`LARP_JOINWAKE_5DF640`) wakes idle job workers for queued work instead of waiting for Windows to schedule them. Defaults on (`1`); set `LARP_JOIN_WAKE=0` to disable, `LARP_JOIN_WAKE=report` to measure only, `LARP_JOIN_WAKE_LEAN=1` to skip stats, or `LARP_MAIN_PRIO=0|1|2` to control main-thread priority elevation.
- **Render-phase ring wait (`LARP_PHASE_QUEUE_WAIT`) & optional lighting-first (`LARP_LIGHTING_FIRST`):** Pushes onto a full 128-entry parallel render-phase ring now flush held worker wakeups and wait for room instead of dropping the job and tripping the watchdog (`LARP_PHASE_QUEUE_WAIT=0` restores stock drop behavior). Optional `LARP_LIGHTING_FIRST=1` (off by default) swaps lighting to the ring head when spare command-buffer tokens allow.
- **Ring pool 1 startup crash guard (`LARP_CBUF_GUARD`):** Skips early loading-screen constant uploads from ring pool 1 until pool 1 is initialized across all GPU vendors (NVIDIA, AMD, Intel), avoiding the `+0x31f50` trap (`LARP_CBUF_GUARD=0` disables).
- **In-game phone auto-exposure fix (`LARP_PHONE_EXPOSURE`):** Preserves the exposure reset counter across the phone's timecycle modifier set/clear across all GPU vendors so auto-exposure eases smoothly while keeping the blur and all other camera-cut resets intact (`LARP_PHONE_EXPOSURE=0` disables).
- **Standby-RAM DirectStorage prefetcher (`LARP_DSTORAGE_PREFETCH_MB`):** Opt-in background prefetcher (off by default; e.g. `6144` on 32 GB systems) that records (`LARP_DSTORAGE_PREFETCH_RECORD=1`) and warms Windows' standby file cache at lowest CPU/I/O priority, pausing whenever DirectStorage reads are queued and stopping below `LARP_DSTORAGE_PREFETCH_MIN_FREE_MB` (default `4096` MB). Accepts both `larp-prefetch 2` and legacy `bogdy-prefetch 2` lists.

## 1.1.0 - Streaming, DirectStorage & audio SIMD optimizations

- **No shader rebuilds:** Keep your existing shader and pipeline cache (`shader-key` manifest `50b0c247e2849ec4`, `SHADER_PACK_SHA256` unchanged).
- **SIMD C codegen (`clang-cl`):** Native Windows release builds automatically compile `libdeflate 1.27` (`/clang:-O3`) and `libopus 1.5.2` (baseline + AVX2 CELT/SILK kernels) with `clang-cl.exe` when installed, keeping runtime CPU feature detection and `cl.exe` fallback intact.
- **Faster SGD5 raw-DEFLATE unpacking:** `larp-deflate` now exposes whole-buffer raw-DEFLATE decompression (`deflate` / `deflate_uninit`), and `larp-game` (`sgd5.rs`) uses it with uninitialized exact-capacity output buffers and a safe size-ratio guard (`zlib_rs` fallback for >64 KiB high-ratio streams).
- **Faster DirectStorage cache hashing:** Replaced byte-at-a-time FNV hashing in `store.rs` (`KeyHasher`) and SipHash-1-3 in `inflate_cache.rs` (`Shard`) with 64-bit word hashing. Disk cache format is 100% unchanged.

## 1.0.0 - Initial Vortex-City release

- **Identity & Theme:** Full **Vortex-City** branding across executables (`vortex-city.exe`, `vortex-city-launcher.exe`), installer (`Vortex-City-Setup.exe`), portable archive (`vortex-city-win64.zip`), window titles, startup logs, F9/F10 overlay header and footer, custom icons, WebGL backdrop, and royal purple & warm amber-gold default palette.
- **Health & Security:** Added an untrusted proxy-DLL scanner (`proxydlls`) in **System → Health** for `winmm.dll`, `dxgi.dll`, `d3d12.dll`, `version.dll`, `dinput8.dll`, and related DLLs beside the game or runtime folder. Hardened WebView IPC message ID validation in `orion-desktop`, removed leftover bytecode and third-party donation links, and kept automatic updaters disabled.
- **Multi-GPU Detection:** Broadened AMD RDNA 2/3/4 recognition via model-name fallback for OEM and mobile GPUs while keeping unverified PCI IDs safe from the glass prepass. Added experimental Intel Arc detection and WDDM user-mode driver reporting for AMD and Intel GPUs in **System → Health**.
- **Compatibility:** Preserves existing settings, saves, caches, and legacy portable markers (`orion-portable.txt`, `vodka-portable.txt`) alongside `vortex-city-portable.txt`.
- **Shader & Cache:** Built with DXC `1.8.2502.11` (184 replacement shader files, `SHADER_PACK_SHA256` verified; `shader-key` manifest `50b0c247e2849ec4`, 25,904 programs).

---

*Modified 2026 under **GPL-3.0-or-later**. Based on open-source upstream work credited in [README.md](README.md#license--attribution), [LICENSE](LICENSE), and [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).*
