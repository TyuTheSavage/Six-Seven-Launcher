# Six-Seven Launcher Linux

This is a separate Linux build of the Six-Seven launcher. The Windows `Launcher/` directory is unchanged. The interface is based on the Windows launcher; Larp itself runs as a Windows executable through Steam Proton/umu.

## Build

The build script compiles the Larp checkout at `~/Documents/larp` and then builds the native Linux GUI. It requires the Larp Linux build dependencies described in that checkout's `docs/linux.md`, plus Cargo dependencies for the GUI.

```bash
./Launcher-Linux/build.sh
```

To rebuild only the launcher UI while keeping the included Larp runtime, use `./Launcher-Linux/build.sh --launcher-only`. To use a different Larp checkout for a full rebuild, set `LARP_SOURCE=/path/to/larp`. The source must be at release commit `e6e2350ba34e094f3c546530d7d6636e2f81a9f0` (`v1.2.6-linux-rc.1`). The script places the native launcher at `Launcher-Linux/Launcher-Linux` and the compiled Larp executable at `Launcher-Linux/runtime/larp/bin/larp.exe`.

## Run

```bash
./Launcher-Linux/Launcher-Linux
```

Steam Proton and `umu-run` must be installed. The launcher runs the included Larp Linux setup script on launch to prepare the Proton prefix and native shader compiler.
To add its icon to your desktop environment's app menu, run `./Launcher-Linux/install-desktop.sh`. The script installs a desktop entry and 256×256 icon under your XDG data folder.

## Data locations

The app starts with `~/.local/share/Six-Seven Launcher Linux`. Use **Choose folder…** in the window to select another base folder; the app copies files that are not already present and stores the selection for future launches.

Inside that folder:

- `settings.json`, `config/`, and `logs/` store launcher settings, Linux runtime configuration, and logs.
- `Larp/` stores Larp saves, caches, Proton prefix, and play log.
- The AMD profile editor writes its runtime options to `Larp/options.ini`. Game settings and control bindings remain managed by Larp itself.

The selected folder is remembered in `${XDG_CONFIG_HOME:-~/.config}/six-seven-launcher-linux/storage-location.json`. The game executable is selected in the launcher with **Browse…**.
