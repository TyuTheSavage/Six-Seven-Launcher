# Six-Seven Launcher

Windows launcher with three source-built choices:

- **NVIDIA · LARP** (`b.larp@*`)
- **AMD · ReVIc** (`b.revic3@*`)
- **Low-end PCs · MiniVI** (`b.minivi@*`)

The Windows app extracts its embedded runtimes and required LARP SDK files to
`%LOCALAPPDATA%\Six-Seven Launcher\` on first use. LARP asks for the game
folder and a Series S or Series X profile. MiniVI and ReVIc open their own
launch interfaces. Their settings, saves, logs, and caches remain in separate
folders under the same Six-Seven Launcher app-data root.

## Build on Windows

Run this from the project root in PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\Launcher\build.ps1
```

The script locates `b.larp@*`, `b.minivi@*`, and `b.revic3@*`, compiles those
Windows runtimes from source, and creates `Launcher\Six-Seven Launcher.exe`.
It writes all build outputs under
`Launcher\build`. It does not edit files inside the nested source repositories.
Change `$LauncherVersion` near the top of `Launcher\build.ps1` for the next
Windows launcher version. To package already-built Windows targets, use
`-UsePrebuiltSources`.

## Linux

The Linux option is a separate native package built from `b.xmemlinuz@*` on a
Linux x86_64 host. It runs the repository's `setup.sh` during packaging; the
installed launcher then provides **Warm, then play**, **Warm only**, and
**Play** without rebuilding Rust at game launch. See
`Launcher/Linux/README.md` for packaging and installation details.
