# Six-Seven Launcher Linux 4.0.1

## Start

1. Extract this archive to a folder you can write to.
2. Run `./Launcher-Linux` from the extracted folder.
3. Choose your game's `.exe` with **Browse…**, then launch it.

The launcher includes the compiled Larp executable, replacement shaders, FSR files, D3D12 runtime, and Linux setup scripts. It runs setup automatically when you launch a game. No source checkout or compilation is needed.

To add an app-menu entry and icon, run `./install-desktop.sh` from the extracted folder. You can also launch the binary directly without installing the desktop entry.

## Required on the system

- 64-bit Linux with working Vulkan GPU drivers
- Steam with Proton Experimental or a compatible newer Proton installed
- `umu-run` and `winetricks`
- Your own supported game files; they are not included

The Larp executable runs under Proton. The launcher asks you to select the game executable on first use. NVIDIA DLSS upscaling requires a user-supplied `nvngx_dlss.dll`; AMD FSR files are included.

## Data

The default data folder is `~/.local/share/Six-Seven Launcher Linux`. Use **Choose folder…** in the launcher to move launcher and Larp data to another location. Saves, caches, Proton prefix, and logs go into that folder.

## Larp source

The bundled Larp executable was built from GPL-3.0-or-later source commit `e6e2350ba34e094f3c546530d7d6636e2f81a9f0`. See `LARP-SOURCE.txt` for the source link.
