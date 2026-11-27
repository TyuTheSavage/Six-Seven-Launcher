# VIctory single-file launcher

`VIctoryLauncher.exe` embeds the repository's exact `target\diag\victory.exe` and `scripts\play.ps1`. At launch it stages those files with the folder structure `play.ps1` expects, writes a per-user `victory.toml`, and invokes the embedded script with the GUI selections. This uses the same PowerShell launcher and environment setup as a working `scripts\play.ps1` run.

The GUI asks for the title executable, Series X or Series S, optional FSR 4K quality/balanced/performance for Series X, and ray tracing. The FSR SDK folder is selected by browsing to its upscaler DLL. Runtime output is written to `%LOCALAPPDATA%\VIctory\launcher.log`; config and extracted files are kept under `%LOCALAPPDATA%\VIctory`.

Each user supplies their own title files. FSR requires an AMD FidelityFX folder containing `amd_fidelityfx_upscaler_dx12.dll`.

## Build

From this folder, run:

```powershell
.\build-release.ps1
```

The build requires `target\diag\victory.exe` and `scripts\play.ps1` in the repository. It outputs the distributable single-file launcher as `VIctoryLauncher.exe`.
