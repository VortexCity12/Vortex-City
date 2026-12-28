# Vortex-City

Vortex-City is a standalone Windows x64 compatibility layer and desktop launcher for running a user-supplied Xbox Series copy of the title. It includes a custom royal purple & warm amber-gold interface, an in-game F9/F10 overlay, multi-GPU health diagnostics, an untrusted proxy-DLL scanner, controller support, and built-in ultrawide support.

**This repository and its packages contain no game files, game code, game assets, saves, caches, or proprietary SDK binaries.** Supply your own copy of the title. Vortex-City is independent of the title's developer and publisher. Replacement HLSL shaders are maintained in `shaders/replace/`; see `shaders/replace/README.md` in the source tree.

Official repository and releases: **[VortexCity12/Vortex-City](https://github.com/VortexCity12/Vortex-City)**.

## Highlights

- **Vortex-City desktop launcher & theme:** Branded as **Vortex-City** (`vortex-city.exe`, `vortex-city-launcher.exe`, `Vortex-City-Setup.exe`, `vortex-city-win64.zip`) with a royal purple & warm amber-gold palette, custom icons, WebGL backdrop, and updated F9/F10 overlay header and mark.
- **Health & security checks:**
  - **Untrusted proxy-DLL scanner** in **System → Health** flags proxy DLLs (`winmm.dll`, `dxgi.dll`, `d3d12.dll`, `version.dll`, `dinput8.dll`, `xinput1_*.dll`, `dwmapi.dll`, `dbghelp.dll`, `hid.dll`, `dsound.dll`) placed beside the game or runtime executable.
  - **Hardened launcher & IPC:** validates IPC request IDs in `orion-desktop`, restricts self-updates strictly to verified GitHub releases from VortexCity12/Vortex-City, and verifies runtime downloads against pinned SHA-256 digests.
- **Multi-GPU detection:** Model-name fallback recognition for OEM and mobile AMD Radeon RX 6000/7000/9000 GPUs (keeping unverified PCI IDs off the glass prepass), experimental Intel Arc detection, and WDDM user-mode driver reporting for AMD and Intel GPUs in **System → Health**.
- **Unsigned binaries:** Executables and installers carry no code signature. Windows SmartScreen will warn about an unknown publisher; always verify downloads against `SHA256SUMS.txt` from the same release before running.
- **Verified in-app updates & rollback (v1.4.0+):** Check for updates and roll back to previous paired releases (`v1.0.0+`) directly from the launcher on Windows, verified against `SHA256SUMS.txt` and paired build stamps while keeping settings, saves, and shader caches intact. *(Builds prior to `v1.4.0` require a one-time manual update to `v1.4.0`.)*

## Requirements

- **Minimum GPU:** **NVIDIA RTX** or **AMD Radeon RX 6000+ (RDNA 2+)** with **8 GB or more of VRAM**. GPUs without mesh shaders may show missing objects.
- AMD Radeon support is experimental (RDNA 2 or newer). Even high-end cards may crash, show missing textures, or fail to start. Start with FSR and frame generation off.
- Selected Radeon RX 7000 cards enable the car glass shader by default. RX 6000, RX 9000, and unrecognized Radeon devices skip it to avoid driver hangs or crashes during compilation. Car windows may appear dark or flicker when skipped. Set `LARP_AMD_GLASS_PREPASS=0` before launching to disable the shader on other Radeon cards.
- Intel Arc detection is experimental and unverified in live gameplay.
- Windows 10 or 11 x64 and an x86-64-v3 CPU with AVX2. For experimental Linux support, see the [Linux guide](linux/README.md).
- A Direct3D 12 GPU and driver with enhanced barriers, Shader Model 6.6, Resource Binding Tier 3 (direct descriptor indexing), and 32-lane waves. Hardware ray tracing requires DXR.
- On Windows, Microsoft Direct3D 12 Agility SDK 1.620.2 beside the executable. The launcher's runtime downloader also provides DLSS, FidelityFX, Streamline, XeSS, MFG-Unlocker, and SDL3 for the features you enable.

## Quick start

### Installer (recommended)

Download `Vortex-City-Setup.exe` and `SHA256SUMS.txt` from the same release. Verify the installer hash before running it:

```powershell
Get-FileHash -Algorithm SHA256 .\Vortex-City-Setup.exe
```

The installer installs for the current user only (default: `%LOCALAPPDATA%\Vortex-City`) without administrator rights. Uninstalling removes only shipped files and preserves settings, saves, caches, mods, and downloaded runtimes.

### Portable ZIP

Download `vortex-city-win64.zip` and `SHA256SUMS.txt` from the same release, verify the hash with `Get-FileHash -Algorithm SHA256 .\vortex-city-win64.zip`, and extract into a writable folder outside your game directory.

To keep launcher settings beside the executable, create an empty file named `vortex-city-portable.txt` next to `vortex-city-launcher.exe` before first launch. Existing legacy portable markers (`orion-portable.txt`, `vodka-portable.txt`) also remain supported.

New installations follow the Windows display language. Change it anytime in **Settings → Launcher → Language**.

### GUI launcher

Keep `vortex-city-launcher.exe` beside `vortex-city.exe`:

1. Select your game folder in **Settings → Launcher → Folders**. You can also customize save, settings, and shader cache locations there.
2. The launcher installs missing runtimes recommended for your GPU automatically. Use **System → Runtimes** to manage optional components or **Repair** files failing verification. Turn off **Install runtimes automatically** under **Settings → Launcher** if you prefer manual control.
3. Under **Settings → Graphics**, pick a **Console quality** profile and **Quality preset**. **Undo** reverts only the settings changed by your last profile/preset change in the session.
4. Configure resolution, HDR, and frame rate limit under **Settings → Display**, and remap keys under **Settings → Controls → Key bindings**. Changes save automatically. Click **Play** to start.

If the launcher reports a missing Microsoft Edge WebView2 Runtime, install or repair the Evergreen Runtime and restart it. The `vortex-city.exe` CLI works without WebView2.

To watch the opening videos, turn off **Settings → Game → Skip intro videos** before launching.

## In-game settings and performance

- **F9** cycles the performance overlay between compact, full (120-frame graph + hitch markers), and off.
- **F10** opens **Graphics**, **Display**, **Controls**, **Key bindings**, **DualSense**, **Controller**, and **Advanced**. Navigate with mouse, Tab/arrow keys, or controller shoulder buttons and D-pad.
- **Reset to default** (or Delete / controller X) restores any individual setting. An amber dot marks values that differ from default.

### Key options

- **Rain fix:** enabled by default on game version 1.0.2.1 to restore missing rain in free roam without touching mission or cutscene weather. Toggle in **Settings → Game → Fixes**, **F10 → Graphics → Effects → Rain fix**, or with `LARP_RAIN_FIX=0`.
- **Game display & window memory:** pick a target display under **Settings → Display → Screen** or with `LARP_DISPLAY` (`primary` or device name like `\\.\DISPLAY2`). Window position and size are remembered on Windows; set `LARP_WINDOW_MEMORY=0` to disable.
- **Smooth frame pacing:** keeps frames evenly spaced below the frame cap (default on). Toggle under **F10 → Graphics → Smoothness and response**, **Settings → Display → Screen**, or `LARP_FRAME_PACING=0`.
- **Overlays:** configure **Performance overlay key** (`panel_key` / `LARP_PANEL_KEY`), **size** (`LARP_PANEL_SCALE`), **position** (`LARP_PANEL_POSITION`), **Settings menu size** (`LARP_MENU_SCALE`), **Opacity** (`LARP_OVERLAY_OPACITY`), and **Performance alerts** (toggle/dismiss with **F11**).
- **First-person camera:** on game version 1.0.2.1, enable under **F10 → Display → Camera** or **Settings → Game → Camera**. Press **F7** to switch views; horizontal 16:9 FOV ranges from 70° to 120°.
- **Photo mode export:** in-game photo mode saves full-size SDR PNGs to the `screenshots` folder inside Vortex-City's active data directory (`vortex-city.exe config`). HDR10 captures convert to SDR automatically.

### HDR

Enable HDR in Windows and **Settings → Display**, then restart the game. Adjust sliders in the launcher or under **F10 → Display → Brightness and HDR**:

- **Peak brightness** (`hdr_peak_brightness`): 400–2000 nits (step 100), plus 2500, 3000, or 4000 (default 1000).
- **Black level** (`hdr_black_level`): 0–100 (step 5, default 50).
- **Picture brightness** (`hdr_brightness`): 0–100 (step 5, default 50).
- **HUD brightness** (`hdr_paper_white`): 80, 100, 120, 150 (default), 180, 203, 250, 300, 400, or 500 nits (`LARP_HDR_PAPER_WHITE`).

If the picture starts dim, nudge **Picture brightness** and change it back. Set `LARP_HDR_REFRESH=0` to disable the automatic one-frame refresh workaround.

### Effects

Available under **Settings → Graphics → Effects**, **F10 → Graphics → Effects**, and `settings.ini`:

- **Motion blur** (`motion_blur`)
- **Depth of field** (`depth_of_field` / `LARP_DEPTH_OF_FIELD=0`)
- **Colour filter** (`color_filter` in `[picture]`, 0–100% / `LARP_COLOR_FILTER=0..100`) — reduces yellow cast live without rebuilding shaders.
- **Vignette** (`vignette` / `LARP_VIGNETTE=0`) — toggling rebuilds about 13 shaders next launch.
- **Aim and speed vignette** (`aim_vignette` / `LARP_AIM_VIGNETTE=0`, version 1.0.2.1)
- **Dark screen edges** (`dark_edges` / `LARP_DARK_EDGES=0`)
- **Heat haze** (`heat_haze` / `LARP_HEAT_HAZE=0`)

## Linux launcher

Windows and Linux share the Tauri launcher. Install GTK 3 and WebKitGTK 4.1, extract `vortex-city-linux-x86_64.tar.gz` on a Linux filesystem, and run `./vortex-city-launcher`. In **System**, select Proton with umu or an initialized Wine prefix and click **Check setup**. Linux support is experimental; see the [Linux guide](linux/README.md).

## Command line

Open PowerShell in the extracted folder. To fetch runtimes (verified by pinned SHA-256 digests):

```powershell
.\scripts\get-runtimes.ps1 -Components D3D12,DLSS,Streamline,MFG,FSR,SDL3
$env:LARP_DLSS_PATH = Join-Path $PWD.Path 'dlss'
$env:LARP_STREAMLINE_DIR = Join-Path $PWD.Path 'streamline'
$env:LARP_MFG_UNLOCKER = Join-Path $PWD.Path 'mfg\MFGUnlocker.dll'
$env:LARP_FSR_PATH = Join-Path $PWD.Path 'fsr'
$env:LARP_RESOLUTION = '1920x1080'
$env:LARP_FRAME_RATE = '60'
.\vortex-city.exe run 'F:\Games\Xbox Series Title\game_scarlett_master.exe' --execute --console series-s
```

Use `-Components D3D12` for the Direct3D runtime alone. Run `.\vortex-city.exe config` to inspect active data and cache paths. On Windows they default to `%LOCALAPPDATA%\larp\data` and `%LOCALAPPDATA%\larp\cache` so existing saves and caches carry over; portable `data` / `cache` folders next to `vortex-city.exe` take precedence. Override with `LARP_DATA_DIR` and `LARP_CACHE_DIR`.

### Offline shader prewarming

Pre-translate shaders into `LARP_CACHE_DIR\shaders` before launching:

```powershell
.\vortex-city.exe prepare-shaders 'F:\Games\Xbox Series Title' --pipelines
```

Modes: **Full** (`--prepare-mode full` or `--pipelines`), **Balanced** (`--prepare-mode balanced`), and **Fast** (`--prepare-mode fast`, CLI default).

## Upscaling & Frame Generation

Supported upscalers include **Game Default (TAAU)**, **DLSS**, **FSR**, and **XeSS**, with modes `native` (DLAA with DLSS), `ultra quality`, `quality`, `balanced`, `performance`, and `ultra performance`. Scaled render sizes round to 16-pixel tiles for reflection buffer alignment.

- **DLSS Frame Generation (2×–4×) & Reflex:** available on NVIDIA RTX GPUs (RTX 20/30/40/50 via Streamline and MFG-Unlocker):

```ini
upscaler = dlss
upscaler_mode = quality
frame_generator = dlss
frame_generation = 2x
reflex = on
```

- **DLSS Neural Rendering:** experimental and off by default; requires native Windows, an active upscaler, a current NVIDIA driver, and the model installed under **System → Runtimes**.
- **XeSS Frame Generation:** install **Intel XeSS** under **System → Runtimes**, set **Frame generation** to **2x**, and pick **XeSS** under **Frame generation type** on NVIDIA or AMD.
- **FSR Frame Generation:** set `frame_generator = fsr`, `frame_generation = 2x`.

## PC recommendations and save imports

Open **System → Health → PC recommendations** to inspect page file, GPU selection, driver, NVIDIA shader cache, HAGS, game files, untrusted proxy DLLs, controller remappers, overlays, RAM, disk space, and VRAM settings. **Apply all recommended** applies eligible fixes together (page file and HAGS changes require admin approval and restart).

To use saves from another folder, open **Saves** and click **Use this folder** (switches in place) or **Import** (copies only when the current folder is empty).

## Mods

Open **Mods → Folders** and place trusted `.dll` or `.asi` files inside the `mods` folder next to `vortex-city.exe`. Mods execute native code and can access your files.

- Use **Mods → New profile** to keep separate enabled sets (`mod-profiles.json`).
- **Native mods** and **VISE** are toggled separately. Close the game before switching mods; check **System → Logs** for load errors.
- CLI flags: `LARP_MODS_DIR` adds a search folder and `LARP_NO_MODS=1` disables native mods.

## Ultrawide

Filter **Resolution** by 16:9, 16:10, 21:9, 32:9, 3:2, or 4:3 under **Settings → Display**. An explicit **Resolution** (or `LARP_RESOLUTION`, e.g., `3440x1440`) automatically applies built-in aspect and HUD fixes inside `vortex-city.exe` with no extra `dxgi.dll`.

For custom FOV or HUD scaling, set **Resolution** to **Auto** and enable **Ultrawide options (`uw-options.ini`)** (or `LARP_ULTRAWIDE=1`). The first launch creates `ultrawide\uw-options.ini` beside `vortex-city.exe`. On Series X at `3440x1440` or `2560x1080` with default HUD scale, `LARP_UW_MAP=plane` can fix blocky HDR text or oversized map markers.

## Mouse, keyboard, and controllers

Configure aim sensitivity, driving, **Extra PC keys**, and **Button icons** in **F10 → Controls**, and remap actions in **F10 → Key bindings**.

- Default extra keys: **H** headlights, **G** quick throw/detonation, **X** shoulder swap, **Ctrl** crouch/dive, **Space** jump/handbrake, **Shift** sprint, **N** horn, **RMB** aim from vehicles without braking.
- **Shortcuts:** `F5` temporary on-foot controls · `F6` lock/unlock cursor · `F7` switch views · `F8` cycle camera auto-center (`auto` / `off` / `on`) · `[` / `]` adjust aim sensitivity · `Alt+Enter` toggle borderless fullscreen.
- **Partial trigger pressure:** hold **U** (LT) or **O** (RT), adjust with top-row `7`/`8` or `9`/`0` (add **Alt** if a prompt requires right-stick mouse mode).
- **Slow walk:** add `Walk = LAlt` to `bindings.ini` (adjust `WalkScale`, default `0.3`).
- **Gas ramp:** toggle under **F10 → Controls → Driving** or set `GasRiseMs` / `GasFallMs` in `bindings.ini`.
- **Aircraft:** toggle **Aircraft bumper yaw** under **F10 → Controls → Aircraft** or configure `AircraftYawLeft/Right`, `AircraftPitchForward/Back`, `AircraftRollLeft/Right`, `AircraftFire`, and `AircraftGear` in `bindings.ini`.
- **PlayStation DualSense:** native USB and Bluetooth support for adaptive triggers, vibration, haptics, light bar, touchpad, and controller speaker. If a pad is unresponsive, install **SDL3** under **System → Runtimes** and select **SDL** under **Settings → Controls → PlayStation controller input**.
- **High polling rate mice (e.g., 8 kHz):** try `LARP_MOUSE_RAW_BATCH=1`. Use `LARP_HIDE_PAD_CURSOR=1` to hide the pointer while using a controller. With multiple controllers, Auto duplicate checks can add ~16 ms delay to PlayStation pads.

## Diagnosing long frames and crashes

For repeatable GPU crashes, enable **Settings → Advanced → GPU crash diagnostics** (or `LARP_D3D12_DRED=hw`) and collect the log, then turn it back off. Frame intervals ≥ 65 ms are logged with `hitch: frame interval` (tune with `LARP_HITCH_MS=100`, or `0` to disable; add `LARP_LOG_HITCH_DETAIL=1` for submission breakdowns).

Common troubleshooting environment variables (restart after changing):

| Variable | Effect |
| --- | --- |
| `LARP_HITCH_MS=100` | Log frames of 100 ms or longer (`0` disables). |
| `LARP_JOIN_WAKE=0` | Disable main-thread task-graph join-wake (`1` default, `report`, `all`). |
| `LARP_JOINWAKE_5DF640=0` | Disable main-thread descriptor-wait wake hook. |
| `LARP_PHASE_QUEUE_WAIT=0` | Drop entries on a full 128-slot render-phase ring instead of waiting. |
| `LARP_LIGHTING_FIRST=1` | Swap lighting to the render-phase ring head when spare tokens allow (opt-in). |
| `LARP_CBUF_GUARD=0` | Disable early ring pool 1 constant-upload startup guard. |
| `LARP_PHONE_EXPOSURE=0` | Disable in-game phone auto-exposure easing fix. |
| `LARP_DSTORAGE_PREFETCH_MB=6144` | Opt-in standby-RAM file cache prefetcher budget in MB (records on first run). |
| `LARP_LOG_HITCH_DETAIL=1` | Include detailed preparation and submission timing in hitch reports. |
| `LARP_DSTORAGE_SHIELD=0` | Disable temporary priority boost for urgent storage reads. |
| `LARP_DSTORAGE_BARRIER_PRIO=0` | Disable FIFO realtime texture-ring draining and polled synchronous packfile reads. |
| `LARP_PLACE_VALUES=0` | Disable cross-branch reuse optimization on Radeon compute shaders (triggers shader rebuild). |
| `LARP_HELPER_AT_ENTRY=0` | Disable early helper-lane check for five pixel shaders on native RDNA 3 drivers. |
| `LARP_SCRIPT_GUARD=0` | Disable recovery from two known script crashes on version 1.0.2.1. |
| `LARP_RR_SPECULAR_MOTION=0` | Stop generating reflection motion vectors during DLSS Ray Reconstruction. |
| `LARP_RR_RAW=1` | Trace reflections at full render size for DLSS Ray Reconstruction (matches **Raw reflections**). |
| `LARP_ANISO_16=0` | Use the game's own anisotropic filtering instead of 16x. |
| `LARP_FULL_REFLECTIONS=1` | Trace reflections at full detail on every quality level. |
| `LARP_SECONDARY_MIP_BIAS=soft` | Softer textures with upscaling (`sharp` default, `off` disables). |
| `LARP_LAZY_PIPELINES=1` | Skip replaying the full startup pipeline list. |
| `LARP_KEEP_GRAPHICS_PIPELINES=base` | Keep extra base pipelines in RAM (`all` adds quad variants). |
| `LARP_HOST_RAM_FLOOR_MB=768` | Skip optional GPU copies when free RAM drops below 768 MiB. |
| `LARP_BG_ECORES=0` | Disable efficiency-core placement on hybrid CPUs. |
| `LARP_D3D12_BG_MODE=no-work` | Stop background D3D12 shader recompiles (requires Windows Developer Mode). |
| `LARP_LEAN_SHADERS=<hash>,...` | Run listed shader hashes without promoted bindings or replacements. |
| `LARP_DLSS_KEEP_SR=1` | Keep Super Resolution resident alongside Ray Reconstruction on all GPUs. |

### Reflex behavior

1. **Reflex off:** no delay or markers (DLSS FG turns Reflex on automatically; XeSS FG pauses it unless `LARP_REFLEX_WITH_XEFG=1`).
2. **Streamline Reflex:** controlled by `LARP_SL_REFLEX_SLEEP` (`1`/`0`) and `LARP_SL_REFLEX_LIMIT` (`1`/`base`/`output`/microseconds). Delay is skipped under MFG-Unlocker or DLSS INT8 FG.
3. **Direct driver Reflex:** controlled by `LARP_REFLEX_CPU_SLEEP` (`auto`, `always`, `never`). Frame generation keeps the delay in all modes.

Set `LARP_PRESENT_GATE=0` to keep capped frame waits entirely at the game's blocking flip.

## Build from source

Requirements: Rust (`rust-toolchain.toml`), Visual Studio Build Tools (C++ x64 workload + Windows SDK), x64 DirectX Shader Compiler (`DXC`), Node.js 24, pnpm, WebView2, and NSIS (for the Windows installer).

```powershell
.\scripts\check.ps1                   # Runtime and launcher checks
.\scripts\check.ps1 -Scope Runtime    # Runtime only
.\scripts\check.ps1 -Scope Launcher   # Launcher only
.\scripts\build-release.ps1           # Build portable folder, ZIP, installer, and SHA256SUMS.txt
```

Pass `-SkipInstaller` for a portable-only build, `-TargetDir` for a custom Cargo target directory, or `-AllowDirty` for local uncommitted test builds. Always keep `shader-replace/` beside `vortex-city.exe`.

## License & Attribution

Vortex-City is free software distributed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** as modified in 2026. This project is independent and not endorsed by upstream authors. Complete license terms and third-party notices for bundled libraries and Rust crates are provided in [LICENSE](LICENSE), [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt), and the `licenses/` folder of every release package. Corresponding source code for each binary release is available from this repository in accordance with GPLv3 Section 6.

Upstream open-source projects and contributors acknowledged under their respective licenses include: **Orion** (`jonydontcry04-design/Orion`), **VODKA** (`skuza-oss/vodka` / `git.gtahub.st/skuza/vodka` by **skuza**), **`larp` / LarpCity** (`larpcity/larp`), **VIctory** (**Marvisak**), **VIctory Bogdy** (`ByBogdy/victory-bogdy`), **Edynu (`Jarvis-69`)**, **XCL** (**ivall**), **Darner** (**TrustNo1**), **VI-Ultrawide** (**outcome**), **`vodka-rdna`** (**VGLALALA**, **Zalthor**), **`larp-amd`** (**iceboerg00**, **LeagueRaINi**, **lemonteaau**), **LarpCeption** (**larpalpatin**), **`larp-frontier`** (**cuddlyblanket**), **`larp-more-better`** (**EmanuelErnesto**), **OceanDrive** (**SpaYco**), **GIMZZY**, **MiniXS** (**Androtim**), **Boxon** (**CaullenOmdahl**), **DropItLikeItsHot** (**RicerBoy**), **Tequila** (`recompdev/tequila`), **PengVIn** (**joshdude**), **jaxe** (**MrEikka**), **Clancy** (**ka1qux**), **Whiskey** (**nerofrizzy**), **dualsense-ps5-parity** (**Chris346logo**), **`vodka-fw`** (**tomk134**), **Larp-Universal-Rain-Fix** (**KetcappDev**), **`larp-weather-fix`** (**sov87**), **MFG-Unlocker** (**dashdogy**), **`fast-bcpack`** (**SergeAx**), **AMD Radeon Anti-Lag 2.0 SDK** (`ffx_antilag2_dx12.h`, MIT, Advanced Micro Devices, Inc.), **D3D12MA**, **NVIDIA Image Scaling (NIS)**, **libdeflate**, **libopus**, **mimalloc**, **iced-x86**, and **Archivo (OFL)**.
