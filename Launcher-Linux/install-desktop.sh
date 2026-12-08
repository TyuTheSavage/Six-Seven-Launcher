#!/usr/bin/env bash
set -euo pipefail

LAUNCHER_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
ICON_DIR="$DATA_HOME/icons/hicolor/256x256/apps"
APP_DIR="$DATA_HOME/applications"
mkdir -p "$ICON_DIR" "$APP_DIR"
install -m 644 "$LAUNCHER_DIR/icon.png" "$ICON_DIR/six-seven-launcher-linux.png"
sed 's|^Icon=.*|Icon=six-seven-launcher-linux|' "$LAUNCHER_DIR/six-seven-launcher-linux.desktop" > "$APP_DIR/six-seven-launcher-linux.desktop"
chmod 644 "$APP_DIR/six-seven-launcher-linux.desktop"
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi
printf 'Installed app entry: %s\nInstalled icon: %s\n' \
  "$APP_DIR/six-seven-launcher-linux.desktop" \
  "$ICON_DIR/six-seven-launcher-linux.png"
