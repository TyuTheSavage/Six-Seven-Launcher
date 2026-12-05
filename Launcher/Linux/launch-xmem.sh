#!/usr/bin/env bash
set -euo pipefail

here=$(cd -- "$(dirname -- "$(readlink -f -- "$0")")" && pwd)
xmem="$here/xmem"

if [[ ! -x "$xmem/run.sh" || ! -f "$xmem/target/x86_64-pc-windows-msvc/release/victory.exe" || ! -f "$xmem/deps/mesa-inst/share/vulkan/icd.d/radeon_icd.x86_64.json" ]]; then
  printf '\033[31mSIX-SEVEN\033[0m\n\nThe xmem source runtime is not built in this package.\nBuild it from source with Launcher/Linux/build-xmem.sh on Linux.\n'
  read -r -p 'Press Enter to close...'
  exit 1
fi

if [[ ! -f "$xmem/local/prefix/system.reg" ]]; then
  printf 'Preparing the Wine prefix once (this does not rebuild Rust)...\n'
  (cd "$xmem" && ./setup.sh prefix)
fi

printf '\033[31m  SIX-SEVEN LAUNCHER\033[0m\n  Linux · AMD · VIctory xmem\n\n'
printf '  1) Warm, then play\n  2) Warm only\n  3) Play\n  4) Translate shaders\n  5) Edit settings\n  6) Open logs\n  q) Quit\n\n'
read -r -p '  Select: ' choice

case "$choice" in
  1)
    (cd "$xmem" && ./run.sh warm)
    (cd "$xmem" && ./run.sh play)
    ;;
  2) (cd "$xmem" && ./run.sh warm) ;;
  3) (cd "$xmem" && ./run.sh play) ;;
  4) (cd "$xmem" && ./run.sh shaders) ;;
  5)
    if [[ -f "$xmem/run.conf" ]]; then
      "${EDITOR:-nano}" "$xmem/run.conf"
    else
      printf 'Settings are created on first play.\n'
    fi
    ;;
  6)
    mkdir -p "$xmem/local/run"
    if command -v xdg-open >/dev/null 2>&1; then xdg-open "$xmem/local/run" >/dev/null 2>&1 &
    else printf 'Logs: %s\n' "$xmem/local/run"; fi
    ;;
  q|Q) exit 0 ;;
  *) printf 'Unknown choice.\n'; exit 2 ;;
esac
