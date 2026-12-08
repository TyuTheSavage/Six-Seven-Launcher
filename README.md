# Six-Seven Launcher by TyuTheSavage

## Overview
- A Windows/Linux Launcher, that runs from a XBuild copy.
- Combines 3/1 branches into two powerful launchers.

## Features
- Intuitive C# launcher.
- Pre game menu with performance selections: upscaling, framegen, resolution.

## NVIDIA Features
- DLSS Upscaling on NVIDIA GPUs with quality presets.
- DLSS Frame Generation on NVIDIA GPUs with 2x multiplier.

## AMD Features
- FSR3/4 Upscaling with quality presets.
- FSR3/4 Frame Generation with 2x multiplier.
- Neural DLSS.

## Usage
- Use the latest release, run, point to correct paths, game runs.
- You can also build it yourself, ALL the code is public in this repository.

## Saves
- Since this tool makes two launchers into one, it was normal that its cache was separate, for each, so I made the saves be separate.
- Release 3.10 changes how the saves are being processed once again (sorry).
- AMD: ```%localappdata%\Six-Seven Launcher\Larp - AMD\``` (here are cache, data, fidelity-fx)
- NVIDIA: ```%localappdata%\Six-Seven Launcher\LARP\```

## Known Issues
- Poor performance randomly until restarting the game.
- Sometimes switching Ray Tracing on and off fixes stuttering (?).
- Audio crackling.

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

## Copyright
- TyuTheSavage (Launcher)
- larpcity (larp)
- iceboerg00 (larp-amd)
- NVIDIA (DLSS and FG)
- AMD (FSR)
