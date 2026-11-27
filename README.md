# VIctory-Launcher-TyuTheSavage

# This repo currently has no nvidia compatibility YET
# Source code and compilation already made including FSR4

**basically this is the latest version that is compiled so you won't need MSVC or RustC**

- The whole code used is in the repo and commit, the release is what you need for the game to actually run
- This includes FSR4K

Note that series-x is enabled by default. Fsr4K and RayTracing only work on series-x. RayTracing disabled by default.

# Performance
On a system with AMD Ryzen 5 7600X, 32GiB RAM 6000MT/s, RX 7800XT, Crucial T700 PCIe 5.0:

- **CPU**: usage is low
- **RAM**: 32/32GiB + 3-5 GiB of SWAP
- **GPU**: 100%, not full power draw, but full boost clock
- **FPS**: 3 to 21

# Issues
- Foliage is cursed, appearing and disappearing rapidly.
- After ~15 minutes of gameplay, the video and audio pipeline break, running at <5 FPS, requiring a game restart.
- Keyboard input works, mouse doesn't; you need an Xbox One Controller or emulator.
- Indoor lighting is broken.
- Map loads in very slow, even on a 12GiB/s drive, so expect low-poly textures until they all load in.

# Copyright
- 2026- TyuTheSavage (Launcher)
- 2026- Belobug & its branch sub-copyrights & credits (Translation)
- 2026 - GPUOpen-LibrariesAndSDKs & its branch sub-copyrights & credits (FSR SDK)
