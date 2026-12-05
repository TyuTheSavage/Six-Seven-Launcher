# Six-Seven Launcher for Linux · xmemlinuz

Linux is a separate native launcher for the source in `b.xmemlinuz@*`. The
package is created on Linux x86_64 from the checked-in source and its
`setup.sh`; it does not use a released project executable or script. Package
creation compiles the Rust runtime and prepares its dependencies once. Players
do not need Rust or a compiler: the installed menu offers **Warm, then play**,
**Warm only**, and **Play**, which call the included `run.sh` commands.

Build on the Linux x86_64 host:

```bash
chmod +x Launcher/Linux/*.sh
./Launcher/Linux/build-xmem.sh
```

The source copy and build products live under `Launcher/build/linux`; nested
source repositories are left unchanged. The resulting archive is
`Launcher/build/linux/Six-Seven-Xmem-linux.tar.gz`. It excludes the user's
game data and settings. Extract the archive, then run `./install-xmem.sh` for
a desktop-menu entry or `./launch-xmem.sh` from a terminal. The first play
prompts for the game folder and initializes the Wine prefix. User files are
kept in `~/.local/share/Six-Seven Launcher/Linux-xmem` after installation.

The host still needs the Linux runtime packages listed in
`xmem/docs/BUILD.md`, plus Wine or Proton and an AMD GPU with RADV.

## Windows launcher

From the project root on Windows, run:

```powershell
powershell -ExecutionPolicy Bypass -File .\Launcher\build.ps1
```

This compiles LARP (`b.larp@*`), MiniVI (`b.minivi@*`), and ReVIc
(`b.revic3@*`) and embeds them in `Launcher\Six-Seven Launcher.exe`. The
Linux runtime uses `b.xmemlinuz@*` and is packaged separately on Linux.
