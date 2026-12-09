#!/usr/bin/env bash
set -euo pipefail

LAUNCHER_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
LARP_SOURCE="${LARP_SOURCE:-$HOME/Documents/larp}"
LAUNCHER_ONLY=0
LARP_BUILD_ARGS=()
while (($#)); do
  case "$1" in
    --launcher-only)
      LAUNCHER_ONLY=1
      shift
      ;;
    *)
      LARP_BUILD_ARGS+=("$1")
      shift
      ;;
  esac
done

LARP_RUNTIME="$LAUNCHER_DIR/runtime/larp"
if [[ "$LAUNCHER_ONLY" -eq 0 ]]; then
  if [[ ! -f "$LARP_SOURCE/.larp-root" || ! -f "$LARP_SOURCE/apps/larp/Cargo.toml" ]]; then
    printf 'Larp source not found at %s. Set LARP_SOURCE or pass --launcher-only.\n' "$LARP_SOURCE" >&2
    exit 1
  fi

  actual_commit="$(git -C "$LARP_SOURCE" rev-parse HEAD 2>/dev/null || printf 'source tree')"
  if ! command -v cargo-xwin >/dev/null 2>&1 && ! cargo xwin --version >/dev/null 2>&1; then
    printf 'cargo-xwin is required to cross-compile Larp for Windows. Install it with: cargo install cargo-xwin\n' >&2
    exit 1
  fi
  for cmd in clang-cl lld-link dxc; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
      printf 'Required build tool not found: %s\n' "$cmd" >&2
      exit 1
    fi
  done

  printf 'Compiling Larp source at %s (%s)\n' "$LARP_SOURCE" "$actual_commit"
  (
    cd "$LARP_SOURCE"
    cargo xwin build --release -p larp --target x86_64-pc-windows-msvc --xwin-arch x86_64 "${LARP_BUILD_ARGS[@]}"
  )
  mkdir -p "$LARP_RUNTIME/bin/shader-replace"
  cp "$LARP_SOURCE/target/x86_64-pc-windows-msvc/release/larp.exe" "$LARP_RUNTIME/bin/larp.exe"
  cp -a "$LARP_SOURCE/target/shader-replace/." "$LARP_RUNTIME/bin/shader-replace/"
else
  if [[ ! -f "$LARP_RUNTIME/bin/larp.exe" || ! -d "$LARP_RUNTIME/bin/shader-replace" ]]; then
    printf 'Bundled Larp executable or shader replacements are missing under %s.\n' "$LARP_RUNTIME/bin" >&2
    exit 1
  fi
  printf 'Using the bundled Larp executable and shader replacements.\n'
fi

chmod +x "$LARP_RUNTIME/linux/run.sh" "$LARP_RUNTIME/linux/setup.sh"
printf 'Building Linux launcher UI.\n'
cargo build --release --manifest-path "$LAUNCHER_DIR/Cargo.toml"
cp "$LAUNCHER_DIR/target/release/six-seven-launcher-linux" "$LAUNCHER_DIR/Launcher-Linux.pending"
chmod +x "$LAUNCHER_DIR/Launcher-Linux.pending"
mv -f "$LAUNCHER_DIR/Launcher-Linux.pending" "$LAUNCHER_DIR/Launcher-Linux"
printf 'Built launcher: %s\nLarp executable: %s\n' \
  "$LAUNCHER_DIR/Launcher-Linux" \
  "$LARP_RUNTIME/bin/larp.exe"
