# Six-Seven Launcher Linux

This is a separate Linux build of the Six-Seven launcher. The Windows `Launcher/` directory is unchanged. The interface is based on the Windows launcher; Larp itself runs as a Windows executable through Steam Proton/umu.

## Build

The build script compiles the Larp checkout at `~/Documents/larp` and then builds the native Linux GUI. It requires the Larp Linux build dependencies described in that checkout's `docs/linux.md`, plus Cargo dependencies for the GUI. A ready-to-run release archive is built with `./Launcher-Linux/package-release.sh`.

```bash
./Launcher-Linux/build.sh
```

To rebuild only the launcher UI while keeping the included Larp runtime, use `./Launcher-Linux/build.sh --launcher-only`. To use a different Larp checkout for a full rebuild, set `LARP_SOURCE=/path/to/larp`. The source must be at release commit `e6e2350ba34e094f3c546530d7d6636e2f81a9f0` (`v1.2.6-linux-rc.1`). The script places the native launcher at `Launcher-Linux/Launcher-Linux` and the compiled Larp executable at `Launcher-Linux/runtime/larp/bin/larp.exe`.

## Run

```bash
./Launcher-Linux/Launcher-Linux
```

The release archive includes the native launcher, Larp executable, replacement shaders, FSR files, D3D12 runtime, and Linux setup scripts. Extract it and run `./Launcher-Linux`; no source checkout or build step is needed. The launcher runs the included setup script when starting a game.

External requirements: your own game files, Steam Proton (Experimental or a compatible newer build), `umu-run`, and `winetricks`. NVIDIA DLSS upscaling needs an `nvngx_dlss.dll` you are licensed to use. To add an app-menu icon after extraction, run `./install-desktop.sh`.

## Data locations

The app starts with `~/.local/share/Six-Seven Launcher Linux`. Use **Choose folder…** in the window to select another base folder; the app copies files that are not already present and stores the selection for future launches.

Inside that folder:

- `settings.json`, `config/`, and `logs/` store launcher settings, Linux runtime configuration, and logs.
- `Larp/` stores Larp saves, caches, Proton prefix, and play log.
- The AMD profile editor writes its runtime options to `Larp/options.ini`. Game settings and control bindings remain managed by Larp itself.

The selected folder is remembered in `${XDG_CONFIG_HOME:-~/.config}/six-seven-launcher-linux/storage-location.json`. The game executable is selected in the launcher with **Browse…**. The game itself and Proton installation are not bundled.
