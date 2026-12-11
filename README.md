# Six-Seven Launcher by TyuTheSavage

## Overview
- A Windows/Linux Launcher, that runs from a XBuild copy.
- Brings NVIDIA LARP, AMD LARP-AMD, and the unified MiniXS runtime together.

## Features
- Intuitive RustC launcher.
- Path saving and critical fixed applied automatically.

## NVIDIA Features
- DLSS Upscaling on NVIDIA GPUs with quality presets.
- DLSS Frame Generation on NVIDIA GPUs with 2x multiplier.
- NVIDIA HEAP fix is done with launcher and doesn't need Profile Inspector.
- More Upscalers and Frame Generators.

## MiniXS
- Uses the source-built MiniXS runtime with the launcher-managed Agility SDK, DLSS/Streamline, FSR, and shader replacements.
- The optional MFG Unlocker is bundled with the offline MiniXS runtime and copied into the MiniXS AppData profile; enabling it needs no download.
- The NVIDIA 1024 MiB shader-heap fix can be applied from the MiniXS card.

## AMD Features
- FSR3/4 Upscaling with quality presets.
- FSR3/4 Frame Generation with 2x multiplier.
- More Upscalers and Frame Generators (Linux only for now).

## Usage
- Use the latest release, run, point to correct paths, game runs.
- You can also build it yourself, ALL the code is public in this repository.
- The Windows build uses the local `larp`, `larp-amd`, and sibling `MiniXS` folders, Cargo's cached dependencies, Rust 1.98.1 plus the installed stable Rust toolchain, and the Windows SDK's DXC. It does not need network access.
- Keep `Launcher\offline-runtime\` beside `Six-Seven Launcher.exe` when distributing or running it. The launcher installs runtime files from that bundle and does not download GitHub or SDL releases. SDL3 is optional; without a local `SDL3.dll`, SDL-only controller support is unavailable.

## Windows
- Since this tool makes two launchers into one, it was normal that its cache was separate, for each, so I made the saves be separate.
- Release 3.10 changes how the saves are being processed once again (sorry).
- AMD: ```%localappdata%\Six-Seven Launcher\Larp - AMD\```
- NVIDIA: ```%localappdata%\Six-Seven Launcher\LARP\```
- MiniXS: ```%localappdata%\Six-Seven Launcher\MiniXS\``` (MiniXS save data is stored directly under this profile.)

## Linux
- This was tested in CachyOS x64 EAC.
- You need Steam and Steam ```Proton Experimental installed```.
- You also need ```umu-run``` and ```winetricks```.

## Known Issues
- Poor performance randomly until restarting the game.
- Sometimes switching Ray Tracing on and off fixes stuttering (?).

## Fixed Issues
- Indoor lighting is better.
- Map loads in way faster.
- Some foliage is cursed, appearing and disappearing, less than in the previous commit.
- Audio pipeline STILL NOT FIXED, game randomly stutters and enters unplayable state until restart.
- Sun is too bright, shadows too dark.
- Actor is too bright in some shadows.
- Actor's shadow is a box.
- Phone calls no sound.
- Windows 10 compatibility.
- No more stutters on higher resolution.
- Phone pictures work.
- Phone resolution bugged.
- Foliage flashing.
- Settings overwriting the desired F10 ones.
- Audio crackling.
- Framegen black flashing.

## Copyright
- TyuTheSavage (Launcher)
- larpcity (larp)
- iceboerg00 (larp-amd)
- NVIDIA (DLSS and FG)
- AMD (FSR)
