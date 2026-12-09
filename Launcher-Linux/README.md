# Six-Seven Launcher Linux

This is a separate Linux build of the Six-Seven launcher. The Windows `Launcher/` directory is unchanged. The interface is based on the Windows launcher; Larp itself runs as a Windows executable through Steam Proton/umu.

## Build

The build script cross-compiles the Larp checkout at `~/Documents/larp` for Windows (the game runtime runs through Proton), then builds the native Linux GUI. The Larp checkout must contain `.larp-root` and `apps/larp/Cargo.toml`. Build dependencies are Rust and `cargo-xwin`, Clang (`clang-cl`), `lld-link`, and DXC (`dxc`); `cargo-xwin` also needs network access the first time it downloads the Windows SDK and CRT. The Larp source README documents its workspace build; this launcher invokes the equivalent cross-build from Linux. A ready-to-run release archive is built with `./Launcher-Linux/package-release.sh`.

```bash
./Launcher-Linux/build.sh
```

To rebuild only the launcher UI while keeping the included Larp runtime, use `./Launcher-Linux/build.sh --launcher-only`. To use a different Larp checkout for a full rebuild, set `LARP_SOURCE=/path/to/larp`. The script places the native launcher at `Launcher-Linux/Launcher-Linux` and the compiled Larp executable and generated replacement shaders under `Launcher-Linux/runtime/larp/bin/`.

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
