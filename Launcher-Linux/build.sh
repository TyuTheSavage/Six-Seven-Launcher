#!/usr/bin/env bash
set -euo pipefail

LAUNCHER_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
LARP_SOURCE="${LARP_SOURCE:-$HOME/Documents/larp}"
# Update these two values together for each Larp release.
EXPECTED_LARP_COMMIT="9583b790ebb20a7156f4e5c223cc51347438efcb"
LARP_RELEASE_TAG="linux-v1.3.0"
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
if [[ ! "$EXPECTED_LARP_COMMIT" =~ ^[0-9a-f]{40}$ ]]; then
  printf 'EXPECTED_LARP_COMMIT must be a full 40-character lowercase Git commit hash.\n' >&2
  exit 1
fi
if [[ ! "$LARP_RELEASE_TAG" =~ ^[A-Za-z0-9._/-]+$ ]]; then
  printf 'LARP_RELEASE_TAG contains unsupported characters.\n' >&2
  exit 1
fi

export LARP_BUILD_RELEASE_TAG="$LARP_RELEASE_TAG"
export LARP_BUILD_SOURCE_COMMIT="$EXPECTED_LARP_COMMIT"

if [[ "$LAUNCHER_ONLY" -eq 0 ]]; then
  if [[ ! -f "$LARP_SOURCE/.larp-root" || ! -f "$LARP_SOURCE/linux/build.sh" ]]; then
    printf 'Larp source not found at %s. Set LARP_SOURCE or pass --launcher-only.\n' "$LARP_SOURCE" >&2
    exit 1
  fi

  if ! actual_commit="$(git -C "$LARP_SOURCE" rev-parse --verify HEAD 2>/dev/null)"; then
    printf 'Larp source at %s is not a Git checkout; cannot verify its commit.\n' "$LARP_SOURCE" >&2
    exit 1
  fi
  if [[ "$actual_commit" != "$EXPECTED_LARP_COMMIT" ]]; then
    printf 'Larp source commit mismatch.\n  Build script expects: %s (%s)\n  Source folder has:    %s\n' \
      "$EXPECTED_LARP_COMMIT" "$LARP_RELEASE_TAG" "$actual_commit" >&2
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
  if [[ ! -f "$LARP_RUNTIME/LARP-SOURCE.txt" ]] \
    || ! grep -Fxq "Bundled Larp release: $LARP_RELEASE_TAG" "$LARP_RUNTIME/LARP-SOURCE.txt" \
    || ! grep -Fxq "Source commit: $EXPECTED_LARP_COMMIT" "$LARP_RUNTIME/LARP-SOURCE.txt"; then
    printf 'Bundled Larp build metadata does not match %s (%s); run a full build.\n' \
      "$LARP_RELEASE_TAG" "$EXPECTED_LARP_COMMIT" >&2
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
if [[ "$LAUNCHER_ONLY" -eq 0 ]]; then
  cat > "$LARP_RUNTIME/LARP-SOURCE.txt" <<INFO
Bundled Larp release: $LARP_RELEASE_TAG
Source commit: $actual_commit
Source: https://github.com/larpcity/larp/tree/$actual_commit
INFO
fi
printf 'Built launcher: %s\nLarp executable: %s\n' \
  "$LAUNCHER_DIR/Launcher-Linux" \
  "$LARP_RUNTIME/bin/larp.exe"
