## VIctory Launcher by TyuTheSavage

# Overview
- A Windows Launcher, that runs from a Xbox Build copy (not included).
- Modified version of `https://github.com/trustno1-coder/VIctory-NVIDIA`, with AMD features (basically a full launcher).

# Features
- Intuitive RustC launcher with path selection of game executable, DLSS and FSR paths.
- In game menu for selection of Upscaling, Frame Generation, Console type, Resolution and more.

# NVIDIA Features
- DLSS Upscaling on NVIDIA GPUs with quality presets.
- DLSS Frame Generation on NVIDIA GPUs with 2x (4000s) and 3x, 4x, 5x and 6x (5000s) multipliers.

# AMD Features
- FSR4 Upscaling with quality presets.
- FSR3 Frame Generation with 2x multiplier.

# Usage
- Use the latest release, run, point to correct paths, game runs.
- You can also build it yourself, ALL the code is public in this repository.

# Performance
- AMD Ryzen 5 7600X 5.5GHz 6C/12T
- Radeon RX 7800XT 16GB 2700MHz
- 2x16GiB (32GiB) DDR5 6000MT/s RAM
- Crucial T700 PCIe Gen. 5

- CPU: medium usage
- RAM: 32/32GiB + 1-3 GiB of SWAP
- GPU: 100%, not full power draw, but full boost clock. Has headroom for FG.
- FPS: native 15-25, framegen 30-50.

# Known Issues
- Some foliage is cursed, appearing and disappearing, less than in the previous commit.
- Sun is too bright, shadows too dark.
- Actor is too bright in some shadows.
- Actor's shadow is a box.
- Audio pipeline STILL NOT FIXED, game randomly stutters and enters unplayable state until restart.

# Fixed Issues
- Indoor lighting is better.
- Map loads in way faster.

# Copyright
- TyuTheSavage - Launcher and AMD Addon
- trustno1-coder - NVIDIA code used
- Marvisak - VIctory
- NVIDIA - DLSS and FG
- AMD - FSR
