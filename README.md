## Six-Seven Launcher by TyuTheSavage

# Overview
- A Windows Launcher, that runs from a XBuild copy.
- Combines two branches into one powerful launcher.

# Features
- Intuitive C# launcher.
- Pre game menu with performance selections: upscaling, framegen, resolution.

# NVIDIA Features
- DLSS Upscaling on NVIDIA GPUs with quality presets.
- DLSS Frame Generation on NVIDIA GPUs with 2x multiplier.

# AMD Features
- FSR3/4 Upscaling with quality presets.
- FSR3/4 Frame Generation with 2x multiplier.
- NOTE: FSR files are downloaded upon start, at ```\GPU-Launcher\AMD\fidelityfx-sdk-v2.4.0```

# Usage
- Use the latest release, run, point to correct paths, game runs.
- You can also build it yourself, ALL the code is public in this repository.

# Saves
- Since this tool makes two launchers into one, it was normal that its cache was separate, for each, so I made the saves be separate.
- Pre 3.00 releases save under: ```\data```. This is now the path for NVIDIA - foxhound.
- For AMD, run the AMD launcher one and you can either zip the ```7952987A``` folder and import in the GUI, or copy paste it under ```GPU-Launcher\AMD\data```.

# Performance
- AMD Ryzen 5 7600X 5.5GHz 6C/12T
- Radeon RX 7800XT 16GB 2700MHz
- 2x16GiB (32GiB) DDR5 6000MT/s RAM
- Crucial T700 PCIe Gen. 5

- CPU: medium usage
- RAM: 28/32GiB
- GPU: 100%, not full power draw, but full boost clock. Has headroom for FG.
- FPS: native 15-25, framegen 30-50.

# Known Issues
- Poor performance randomly.
- Sometimes switching Ray Tracing on and off fixes stuttering (?).

# Fixed Issues
- Indoor lighting is better.
- Map loads in way faster.
- Some foliage is cursed, appearing and disappearing, less than in the previous commit.
- Audio pipeline STILL NOT FIXED, game randomly stutters and enters unplayable state until restart.
- Sun is too bright, shadows too dark.
- Actor is too bright in some shadows.
- Actor's shadow is a box.
- Phone calls no sound.
- Windows 10 compatibility.

# Copyright
- TyuTheSavage - Launcher and AMD Addon
- eikkapine - jaxe
- readmet3xt-lab - foxhound
- NVIDIA - DLSS and FG
- AMD - FSR
