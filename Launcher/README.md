# VIctory Launcher

A small Windows launcher for the NVIDIA VIctory build. It asks for three paths:

- Your game executable.
- NVIDIA Streamline's `bin\x64` folder for DLSS, when wanted.
- AMD FidelityFX's DLL folder for FSR 4 upscaling and FSR 3 frame generation, when wanted.

The launcher's graphics settings are intentionally limited to paths. Choose the console profile, DLSS or FSR mode, and frame generation in the game's **F1 menu**. Those choices are saved by the game and applied on the next launch. SDK folders may be left empty if unused. DLSS files and FidelityFX files are supplied by the user and are not bundled.

The launcher stores its settings, generated `victory.toml`, shader cache, game data, and logs under `%LOCALAPPDATA%\VIctory`. It stages the embedded NVIDIA executable and launch script there when first run. The game save data uses the configured VIctory data path in that generated config.

## Build

From the repository root, run:

```powershell
.\Launcher\build-release.ps1
```

The script builds the NVIDIA release runtime from `VIctory-NVIDIA` and embeds it with `scripts\play-foxhound.ps1`, then builds the Rust GUI as `Launcher\VIctoryLauncher.exe`. Runtime and launcher build files are kept under `Launcher\runtime-build`. The build needs the pinned Rust toolchain, Windows 10/11 x64, MSVC build tools, and Windows SDK resource compiler. The existing `Launcher\icon.ico` is compiled into the launcher executable.

## License and credits

Launcher copyright © 2026 TyuTheSavage. The embedded VIctory NVIDIA runtime and its required source and license notices follow that source project's GPL-3.0-or-later license.