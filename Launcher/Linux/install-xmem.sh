#!/usr/bin/env bash
set -euo pipefail

source_dir=$(cd -- "$(dirname -- "$(readlink -f -- "$0")")" && pwd)
data_home=${XDG_DATA_HOME:-"$HOME/.local/share"}
install_dir="$data_home/Six-Seven Launcher/Linux-xmem"
apps="$data_home/applications"
mkdir -p "$install_dir" "$apps"
cp -a -- "$source_dir/." "$install_dir/"
chmod 755 "$install_dir/launch-xmem.sh"

escaped=${install_dir//\\/\\\\}
escaped=${escaped//\"/\\\"}
cat > "$apps/six-seven-xmem.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Six-Seven Launcher (Linux AMD)
Comment=VIctory xmem for AMD graphics
Exec="$escaped/launch-xmem.sh"
Path="$escaped"
Terminal=true
Categories=Game;
EOF

printf 'Installed launcher: %s\n' "$install_dir"
printf 'Application menu entry: %s\n' "$apps/six-seven-xmem.desktop"
