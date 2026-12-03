# Six-Seven Launcher by TyuTheSavage

## Overview
- A Windows Launcher, that runs from a XBuild copy.
- Combines two branches into one powerful launcher.

## Features
- Intuitive C# launcher.
- Pre game menu with performance selections: upscaling, framegen, resolution.

## NVIDIA Features
- DLSS Upscaling on NVIDIA GPUs with quality presets.
- DLSS Frame Generation on NVIDIA GPUs with 2x multiplier.
- Hardware RT.

## AMD Features
- FSR3/4 Upscaling with quality presets.
- FSR3/4 Frame Generation with 2x multiplier.
- NOTE: FSR files are downloaded upon start, at ```\GPU-Launcher\AMD\fidelityfx-sdk-v2.4.0```

## Usage
- Use the latest release, run, point to correct paths, game runs.
- You can also build it yourself, ALL the code is public in this repository.

## Saves
- Since this tool makes two launchers into one, it was normal that its cache was separate, for each, so I made the saves be separate.
- Release 3.10 changes how the saves are being processed once again (sorry).
- AMD: ```%localappdata%\Six-Seven Launcher\AMD\``` (here are cache, data, fidelity-fx)
- NVIDIA: same path as original launcher (cant name it), and the build files are at ```%localappdata%\Six-Seven Launcher\NVIDIA\```
- NVIDIA Jaxe: ```%localappdata%\Six-Seven Launcher\NVIDIA\``` (here are cache, data, dlss)

## Performance
### Jaxe-AMD
#### 7600X, 32GiB RAM, 7800XT 16 GiB
##### SeriesX, 4K, FSR Quality, FG3, RT off
- 20-40 FPS
##### SeriesS, 1080p, FSR Performance, FG3, RT off
- 60-70 FPS !!!
### Jaxe-NVIDIA
#### Not yet benchmarked
### Foxhound
#### 7600X, 16GiB RAM, 4060Ti 8GB
##### SeriesS, 1080p, DLSS Performance, FG On, RT off
- 20-30 FPS
- Not fully stable

## Known Issues
- Poor performance randomly.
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

## Copyright
- TyuTheSavage - Launcher and AMD Addon
- eikkapine - jaxe
- readmet3xt-lab - foxhound
- NVIDIA - DLSS and FG
- AMD - FSR
