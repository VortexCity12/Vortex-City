# Changelog

## 1.0.0 - Initial Vortex-City release

- **Identity & Theme:** Full **Vortex-City** branding across executables (`vortex-city.exe`, `vortex-city-launcher.exe`), installer (`Vortex-City-Setup.exe`), portable archive (`vortex-city-win64.zip`), window titles, startup logs, F9/F10 overlay header and footer, custom icons, WebGL backdrop, and royal purple & warm amber-gold default palette.
- **Health & Security:** Added an untrusted proxy-DLL scanner (`proxydlls`) in **System → Health** for `winmm.dll`, `dxgi.dll`, `d3d12.dll`, `version.dll`, `dinput8.dll`, and related DLLs beside the game or runtime folder. Hardened WebView IPC message ID validation in `orion-desktop`, removed leftover bytecode and third-party donation links, and kept automatic updaters disabled.
- **Multi-GPU Detection:** Broadened AMD RDNA 2/3/4 recognition via model-name fallback for OEM and mobile GPUs while keeping unverified PCI IDs safe from the glass prepass. Added experimental Intel Arc detection and WDDM user-mode driver reporting for AMD and Intel GPUs in **System → Health**.
- **Compatibility:** Preserves existing settings, saves, caches, and legacy portable markers (`orion-portable.txt`, `vodka-portable.txt`) alongside `vortex-city-portable.txt`.
- **Shader & Cache:** Built with DXC `1.8.2502.11` (184 replacement shader files, `SHADER_PACK_SHA256` verified; `shader-key` manifest `50b0c247e2849ec4`, 25,904 programs).

---

*Modified 2026 under **GPL-3.0-or-later**. Based on open-source upstream work credited in [README.md](README.md#license--attribution), [LICENSE](LICENSE), and [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).*
