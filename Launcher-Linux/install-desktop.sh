#!/usr/bin/env bash
set -euo pipefail

LAUNCHER_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
ICON_DIR="$DATA_HOME/icons/hicolor/256x256/apps"
APP_DIR="$DATA_HOME/applications"
mkdir -p "$ICON_DIR" "$APP_DIR"
install -m 644 "$LAUNCHER_DIR/icon.png" "$ICON_DIR/six-seven-launcher-linux.png"
cat > "$APP_DIR/six-seven-launcher-linux.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Six-Seven Launcher Linux
Comment=Launch Larp through Steam Proton
Exec="$LAUNCHER_DIR/Launcher-Linux"
Icon=six-seven-launcher-linux
Terminal=false
Categories=Game;
StartupWMClass=six-seven-launcher-linux
DESKTOP
chmod 644 "$APP_DIR/six-seven-launcher-linux.desktop"
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi
printf 'Installed app entry: %s\nInstalled icon: %s\n' \
  "$APP_DIR/six-seven-launcher-linux.desktop" \
  "$ICON_DIR/six-seven-launcher-linux.png"
