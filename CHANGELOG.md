# Changelog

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
