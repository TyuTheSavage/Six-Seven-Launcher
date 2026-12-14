## As of 14.12.2026
- this project is fully functional for all platforms, with Spotify support and Discord Rich Presence integration.
- it uses Larp and MiniXS to maximize compatibility on all devices.
- this project will not receive more updates, besides current sources, the main reason in-cause being the development of new launchers for different types of builds that already have their source opened and have non-standard integrations, difficult to document and implement.
- this project can be updated from source, to a new build of Larp or MiniXS, with limited support for new features unless documented.
- _thanks for the support and I am grateful I was a part of this phase of PC gaming_

# Six-Seven Launcher by TyuTheSavage

## Overview
- A Windows/Linux Launcher, that runs from a XBuild copy.
- Windows support via LARP, LARP-AMD, LARP-Intel, and MiniXS, plus Linux support via LARP.

## Features
- Intuitive RustC launcher.
- Path saving and critical fixed applied automatically.
- Easy profile and settings swapping in-launcher.
- Has [Spotify Radio](https://github.com/TyuTheSavage/GTA-VI-Spotify-Radio-Linux) integration.
- [Example of usage on Linux](https://youtu.be/JVInpiJv1-I).

## NVIDIA Features
- DLSS Upscaling on NVIDIA GPUs with quality presets.
- DLSS Frame Generation on NVIDIA GPUs with 2x multiplier.
- NVIDIA HEAP fix is done with launcher and doesn't need Profile Inspector.
- More Upscalers and Frame Generators.

## AMD Features
- FSR3/4 Upscaling with quality presets.
- FSR3/4 Frame Generation with 2x multiplier.
- More Upscalers and Frame Generators (Linux only for now).

## Intel Features
- Uses the Intel-specific LARP build and its Intel shader replacements.

## Usage
- Use the latest release, run, point to correct paths, game runs.
- You can also build it yourself, ALL the code is public in this repository.
- The Windows build uses the local `larp`, `larp-amd`, `larp-intel`, and sibling `MiniXS` folders, Cargo's cached dependencies, Rust 1.98.1 plus the installed stable Rust toolchain, and the Windows SDK's DXC. It does not need network access.
- Keep `Launcher\offline-runtime\` beside `Six-Seven Launcher.exe` when distributing or running it. The launcher installs runtime files from that bundle and does not download GitHub or SDL releases. SDL3 is optional; without a local `SDL3.dll`, SDL-only controller support is unavailable.

## Windows
- Since this tool makes two launchers into one, it was normal that its cache was separate, for each, so I made the saves be separate.
- Release 3.10 changes how the saves are being processed once again (sorry).
- AMD: ```%localappdata%\Six-Seven Launcher\Larp - AMD\```
- NVIDIA: ```%localappdata%\Six-Seven Launcher\LARP\```
- MiniXS: ```%localappdata%\Six-Seven Launcher\MiniXS\```
- Intel: ```%localappdata%\Six-Seven Launcher\Larp-Intel\```
- Spotify Radio: Enabling the global checkmark causes the Launcher to copy existing files of the mod to appdata, enabling the radio and metadata via Windows API. Not tested below Windows 11.

## Linux
- This was tested in CachyOS x64 EAC.
- You need Steam and Steam ```Proton Experimental installed```.
- You also need ```umu-run``` and ```winetricks```.
- Spotify Radio: Enabling the global checkmark causes the Launcher to read existing files of the mod from runtime. You need to have ```Python3```, ```playerctl```, ```pactl```, ```parec``` and ```pillow``` installed for this to work. Starting the game with the check enabled causes the launcher to start the Python script in background, intercepting and re-routing the Spotify (Launcher) pipeline. Exiting the game *should* stop the script and have the audio return to normal pipeline. Only tested on CachyOS.

## Known Issues
- Poor performance randomly until restarting the game.
- Worse performance on S than X.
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
