# Kittycar by xeo

Windows x64 launcher and graphics runtime for AMD Radeon cards. This fork keeps multithreaded command processing, uses the upstream FSR provider selection and offers separate controls for shader compilation and command translation.

## Install
1. Run **Kittycar-Setup.exe** from Releases. The unsigned installer installs for the current Windows user. It includes the launcher and engine.
2. Choose your own game folder under **Settings → Game & Paths**. If prompted, select the installed **kittycar.exe** beside the launcher.
3. Open **Runtimes → Install All Missing**. For XeSS frame generation, install Intel XeSS separately on that page.
4. Select **Play**. The first shader compilation can take several minutes.

No game files, keys, personal saves or third-party runtime downloads are included. The default profile folder is `%APPDATA%\app.kittycar.desktop`. The uninstaller leaves downloaded runtimes, settings, caches and saves in place.

## Graphics and CPU
The included [Radeon profile](packaging/Radeon.ini) targets 1080p with FSR Ultra Quality and XeSS 2×. To use it, close the launcher and game, back up your existing settings.ini, then copy Radeon.ini as data/7952987A/settings.ini under your profile. Setup applies this profile on a fresh install. It uses four LarpCity settings for sunlight and shadows. Upscaling and other graphics use the VODKA-RDNA baseline. Select FSR in the launcher to use AMD FSR 4.1 where the installed FidelityFX runtime and GPU support it. The runtime selects the compatible provider automatically.

**Settings → Advanced** lets you choose Auto or an explicit number of CPU threads for each pool. The maximum depends on the CPU and the engine limits of 24 compilation and 32 translation threads. Subrender Workers controls a separate set of 5–8 recording slots. Auto is recommended on AMD because more than eight concurrent pipeline builds can crash some drivers. More threads may reduce performance. Restart the game after changes.

## Build from source
Use PowerShell 7.3+, Rust 1.98.1 for x64 MSVC, Visual Studio 2022 C++ Build Tools, Windows SDK 10.0.26100, Node 24 and pnpm 11. Close the game and launcher. Run the following from the repository root in a dedicated build directory. Output goes to the parent directory.

```powershell
./Build.ps1
makensis.exe packaging/Kittycar.nsi
```

The second step uses NSIS 3.11 to create the installer. The engine uses x86-64-v3 and release LTO. The Tauri launcher has no automatic upstream update channel.

## Credits and license
See [source history and modifications](notices/Provenance.txt), [GPL license](LICENSE) and [third-party notices](notices). The user-supplied cat mark is included for the launcher and setup. This independent project is unaffiliated with the game publisher.
