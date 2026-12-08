#!/usr/bin/env bash
set -euo pipefail

LAUNCHER_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
PROJECT_ROOT="$(cd "$LAUNCHER_DIR/.." && pwd -P)"
PACKAGE_NAME="Six-Seven-Launcher-Linux-${VERSION:-4.0.1}-x86_64"
DIST_DIR="$LAUNCHER_DIR/dist"
STAGING="$(mktemp -d)"
trap 'rm -rf "$STAGING"' EXIT
PACKAGE_ROOT="$STAGING/$PACKAGE_NAME"
RUNTIME="$PACKAGE_ROOT/runtime/larp"
BIN="$RUNTIME/bin"

for required in \
  "$LAUNCHER_DIR/Launcher-Linux" \
  "$LAUNCHER_DIR/runtime/larp/.larp-root" \
  "$LAUNCHER_DIR/runtime/larp/bin/larp.exe" \
  "$LAUNCHER_DIR/runtime/larp/bin/shader-replace" \
  "$LAUNCHER_DIR/runtime/larp/bin/fsr" \
  "$LAUNCHER_DIR/runtime/larp/bin/D3D12/D3D12Core.dll" \
  "$LAUNCHER_DIR/runtime/larp/linux/common.sh" \
  "$LAUNCHER_DIR/runtime/larp/linux/run.sh" \
  "$LAUNCHER_DIR/runtime/larp/linux/setup.sh" \
  "$LAUNCHER_DIR/icon.png" \
  "$LAUNCHER_DIR/install-desktop.sh" \
  "$LAUNCHER_DIR/RELEASE-README.md" \
  "$PROJECT_ROOT/LICENSE"; do
  if [[ ! -e "$required" ]]; then
    printf 'Required release file is missing: %s\n' "$required" >&2
    exit 1
  fi
done

mkdir -p "$BIN"
install -m 755 "$LAUNCHER_DIR/Launcher-Linux" "$PACKAGE_ROOT/Launcher-Linux"
install -m 755 "$LAUNCHER_DIR/install-desktop.sh" "$PACKAGE_ROOT/install-desktop.sh"
install -m 644 "$LAUNCHER_DIR/icon.png" "$PACKAGE_ROOT/icon.png"
install -m 644 "$LAUNCHER_DIR/RELEASE-README.md" "$PACKAGE_ROOT/README.md"
install -m 644 "$PROJECT_ROOT/LICENSE" "$PACKAGE_ROOT/LICENSE"
install -m 644 "$LAUNCHER_DIR/runtime/larp/.larp-root" "$RUNTIME/.larp-root"
cp -a "$LAUNCHER_DIR/runtime/larp/linux" "$RUNTIME/linux"
cp -a "$LAUNCHER_DIR/runtime/larp/bin/larp.exe" "$BIN/larp.exe"
cp -a "$LAUNCHER_DIR/runtime/larp/bin/shader-replace" "$BIN/shader-replace"
cp -a "$LAUNCHER_DIR/runtime/larp/bin/fsr" "$BIN/fsr"
cp -a "$LAUNCHER_DIR/runtime/larp/bin/D3D12" "$BIN/D3D12"
chmod +x "$RUNTIME/linux/run.sh" "$RUNTIME/linux/setup.sh" "$PACKAGE_ROOT/install-desktop.sh"

cat > "$PACKAGE_ROOT/LARP-SOURCE.txt" <<'INFO'
Bundled Larp executable was built from GPL-3.0-or-later source commit:
e6e2350ba34e094f3c546530d7d6636e2f81a9f0
Source: https://github.com/larpcity/larp/tree/e6e2350ba34e094f3c546530d7d6636e2f81a9f0
INFO

mkdir -p "$DIST_DIR"
ARCHIVE="$DIST_DIR/$PACKAGE_NAME.tar.gz"
tar -C "$STAGING" -czf "$ARCHIVE" "$PACKAGE_NAME"
sha256sum "$ARCHIVE" > "$ARCHIVE.sha256"
printf 'Release package: %s\nChecksum: %s\n' "$ARCHIVE" "$ARCHIVE.sha256"
