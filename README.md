<div align="center">
  <img src="launcher/src/kittycar.png" alt="Kittycar cat icon" width="110">
  <h1>Kittycar by xeo</h1>
  <p>A Windows D3D12 compatibility layer and launcher tuned for AMD Radeon.</p>
  <p>
    <a href="https://github.com/Kittycarmeow/Kittycar/releases/latest/download/Kittycar-Setup.exe"><strong>Download Windows setup</strong></a>
    · <a href="https://github.com/Kittycarmeow/Kittycar/releases">Release notes</a>
    · <a href="https://github.com/Kittycarmeow/Kittycar/issues">Report an issue</a>
  </p>
</div>

Kittycar is based on VODKA-RDNA and LarpCity. It runs a supported Xbox Series title from your own game files and provides a desktop launcher for graphics, runtimes and controls. The download contains the compatibility layer and launcher.

## Features

- **Radeon graphics.** Hardware ray tracing, AMD FSR upscaling and optional FSR or XeSS frame generation. FSR 4.1.2 was verified on an RX 6750 XT at 1080p. Available providers depend on your GPU and installed runtimes. With FSR selected, choose **Auto**, **FSR 3.1**, or **FSR 4** in **FSR version** and restart the game. Auto lets the runtime choose. An unavailable selection falls back to its default. The option affects upscaling only. In the launcher log, the FSR context line shows the provider actually running.
- **Direct GPU uploads.** Kittycar tries direct writes on compatible D3D12 devices and falls back to the copy queue. To compare modes, change **Settings → Advanced → Direct GPU uploads** and restart the game.
- **Experimental CPU options.** Leave **Wake idle workers** and **CPU wait polling** off initially. Try one at a time in the same scene and compare frame times. Polling can increase CPU use. Worker wakeups require a recognized game build. Based on [VODKA-RDNA #79](https://github.com/VGLALALA/vodka-rdna/pull/79) from [Revive #106](https://github.com/VictoryX-dev/Revive/pull/106).
- **VRAM management.** Kittycar checks the current Windows video memory budget. Near the limit, it retires unused ray-tracing data and idle geometry sooner. If usage continues climbing, it reduces distant texture detail first. Required resources can still exceed the budget.
- **Automatic VRAM budget.** Leave Card VRAM Budget at Default. Kittycar uses the current Windows GPU memory budget for every adapter and adjusts optional buffer placement as available memory changes. A manual limit can lower that budget. Idle buffer cleanup continues while memory is tight.
- **Automatic scene cleanup.** After gameplay begins, a drop in draw calls or rapid VRAM growth near the budget can trigger six seconds of extra cleanup. Reaching the budget also triggers it. Cleanup targets unused resources and leaves the disk shader cache intact. A 30-second cooldown limits repeated passes. These signals can miss a mission change or occur outside one.
- **Background shader compiler.** In Settings → Advanced, Auto allows 1–3 background pipeline workers during gameplay. You can select 1–4 instead. Low VRAM limits background work to one worker. The engine prioritizes pipelines needed for the current frame. Keep Lazy Pipeline Compilation off for full startup preparation. With it on, the engine can also prepare newly created graphics pipelines during play when there is room. First-use stutters remain possible.
- **CPU tuning.** Separate controls for shader compilation and command translation, plus the engine's command recording workers.
- **Keyboard and mouse.** An editable LarpCity-style preset in the Keybinds tab.
- **Radeon profile.** Series S at 1080p with FSR Ultra Quality and dynamic ray-traced shadows on and soft shadows set to High.

## Quick start

1. Download and run [Kittycar-Setup.exe](https://github.com/Kittycarmeow/Kittycar/releases/latest/download/Kittycar-Setup.exe). The installer is unsigned and installs for the current Windows user.
2. Open Kittycar and select your game folder in **Settings → Game & Paths**. If prompted, select **kittycar.exe** beside the launcher.
3. In **Runtimes**, choose **Install All Missing**. Install **Intel XeSS** separately there if you want XeSS frame generation.
4. Choose **Play**. The first launch can spend several minutes compiling shaders. Later launches reuse the cache.

The release page includes the installer checksum. Your configuration, shader cache and saves live under `%APPDATA%\app.kittycar.desktop`. Setup keeps an existing profile. The uninstaller leaves your settings and saves in place.

### Keyboard and mouse update

The latest setup includes the updated launcher. Open **Settings → Keybinds → Use LarpCity-style controls**.

With the game's **Classic** controller scheme, Space sprints, B jumps, Shift crouches and Ctrl reloads. Mouse aim and fire are available. The preset is stored in a separate file, and some actions share a controller button, including crouch and horn.

## Requirements and tuning

- **Windows x64** on an **x86-64-v3 CPU** with AVX2.
- **D3D12 GPU and driver** with Shader Model 6.6, mesh shaders and hardware ray tracing support.
- **Microsoft Edge WebView2** for the launcher and supported game files you supply.

Series S is the included Radeon profile. FSR Ultra Quality trades some render resolution for performance. If you need the default settings again, the [Radeon profile](packaging/Radeon.ini) is included in setup as `Radeon.ini`. Back up your existing `settings.ini` before replacing it under `%APPDATA%\app.kittycar.desktop\data\7952987A`.

In **Settings → Advanced**, start with **Auto** for shader compilation and command translation. The upper limits are 24 and 32 threads respectively, subject to CPU availability. More than eight simultaneous pipeline compilations can cause driver crashes on some Radeon setups. Subrender Workers is a separate pool with five to eight recording slots.

## Known issues and reporting

Black stair-step outlines around foliage against the sky were reproduced at the same intersection in Kittycar and LarpCity on an RX 6750 XT. The artifact persisted with FSR and frame generation off.

For a graphics report, include the Kittycar version, GPU and driver, console profile, resolution, upscaler and frame generation settings. A screenshot and the in-game location make the issue easier to reproduce. Launcher logs are under `%APPDATA%\app.kittycar.desktop\logs`. Review logs for personal paths before posting them.

## Build from source

Use PowerShell 7.3+, Rust 1.98.1 with the x64 MSVC target, Visual Studio 2022 C++ Build Tools, Windows SDK 10.0.26100, Node.js 24 and pnpm 11. Install NSIS 3.11 if you also want the setup executable.

```powershell
./Build.ps1
makensis.exe packaging/Kittycar.nsi
```

The executables are written to the parent directory. The engine uses x86-64-v3 and release LTO. Download updates from Kittycar Releases.

## Credits and license

Kittycar is maintained by **xeo**. Thanks to the VODKA-RDNA, VODKA and LarpCity contributors. See the [upstream credits and changes](notices/Provenance.txt), [GPLv3 license](LICENSE) and [third-party notices](notices). Kittycar is an independent project unaffiliated with the game publisher.
