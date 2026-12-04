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
- NVIDIA Jaxe: ```%localappdata%\jaxe\``` (here are cache, data)

## Performance Benchmarks

### 🔴 Jaxe-AMD
**System:** Ryzen 5 7600X · 32 GiB RAM · RX 7800 XT 16 GiB VRAM

| Configuration | Performance |
|---|---:|
| Series X · 4K · FSR Quality · FG3 · RT Off | **20–40 FPS** |
| Series S · 1080p · FSR Performance · FG3 · RT Off | **60–70 FPS** |

**System:** Ryzen 7 9800X3D · 64 GiB RAM · RX 7900 XTX 24 GiB VRAM
| Configuration | Performance |
|---|---:|
| Series X · 4K · FSR Quality · FG3 · RT Off | **40-56 FPS** |
| Series S · 1080p · FSR Performance · FG3 · RT Off | **60-86 FPS** |


### 🟢 Jaxe-NVIDIA
**System:** Ryzen 5 7600X · 16 GiB RAM · RTX 4060 Ti 8 GiB VRAM

| Configuration | Performance |
|---|---:|
| Series S · 1080p · DLSS Performance · FG On · RT Off | **RUNS BAD** |


**System:** Ryzen 5 3600XT · 16 GiB RAM · RTX 2060 6GiB VRAM

| Configuration | Performance |
|---|---:|
| Series S · 1080p · DLSS Performance · FG On · RT Off | **10-20 FPS** |

### 🔵 Foxhound
**System:** Ryzen 5 7600X · 16 GiB RAM · RTX 4060 Ti 8 GiB VRAM

| Configuration | Performance |
|---|---:|
| Series S · 1080p · DLSS Performance · FG On · RT Off | **20–30 FPS** |


**System:** Ryzen 5 3600XT · 16 GiB RAM · RTX 2060 6GiB VRAM
| Configuration | Performance |
|---|---:|
| Series S · 1080p · DLSS Performance · FG N/A · RT Off | **Crash boot** |

⚠️ Performance is not fully stable.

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
