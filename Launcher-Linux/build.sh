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
  if [[ ! -f "$LARP_SOURCE/linux/build.sh" || ! -f "$LARP_SOURCE/.larp-root" ]]; then
    printf 'Larp source not found at %s. Set LARP_SOURCE or pass --launcher-only.\n' "$LARP_SOURCE" >&2
    exit 1
  fi

  expected_commit="7531692b4a9f5af73311c6f89a891a54cb6a4164"
  actual_commit="$(git -C "$LARP_SOURCE" rev-parse HEAD)"
  if [[ "$actual_commit" != "$expected_commit" ]]; then
    printf 'Expected Larp source commit %s (release v1.2.6-linux-rc.1), found %s.\n' "$expected_commit" "$actual_commit" >&2
    exit 1
  fi

  printf 'Compiling Larp source at %s (%s)\n' "$LARP_SOURCE" "$actual_commit"
  "$LARP_SOURCE/linux/build.sh" "${LARP_BUILD_ARGS[@]}"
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
