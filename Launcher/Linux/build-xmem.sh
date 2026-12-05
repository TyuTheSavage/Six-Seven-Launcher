#!/usr/bin/env bash
set -Eeuo pipefail

die() {
  printf 'build-xmem: %s\n' "$*" >&2
  exit 1
}

# Resolve paths from this script so it works from any current directory.
launcher_dir=$(cd -- "$(dirname -- "$(readlink -f -- "${BASH_SOURCE[0]}")")" && pwd)
project_root=$(cd -- "$launcher_dir/../.." && pwd)
build_root="$launcher_dir/../build/linux"
source_work="$build_root/xmem-source"
package="$build_root/Six-Seven-Xmem"
archive="$build_root/Six-Seven-Xmem-linux.tar.gz"

[[ $EUID -ne 0 ]] || die 'Run this build as a regular Linux user, not root.'
command -v tar >/dev/null 2>&1 || die 'tar is required.'
command -v find >/dev/null 2>&1 || die 'find is required.'

mapfile -t sources < <(find "$project_root" -maxdepth 1 -mindepth 1 -type d -name 'b.xmemlinuz@*' -print | sort)
if (( ${#sources[@]} != 1 )); then
  die "Expected exactly one b.xmemlinuz@* folder beside Launcher; found ${#sources[@]}."
fi
source_dir=${sources[0]}
source_name=$(basename -- "$source_dir")
for required in setup.sh build.sh run.sh env.sh; do
  [[ -f "$source_dir/$required" ]] || die "Source repo is missing $required: $source_dir"
done

# Keep the build copy in a dedicated subfolder. Creating source_work first is
# important: without it, cp creates source_work as the repo itself, one level
# above the path the old script expected.
mkdir -p -- "$source_work"
xmem="$source_work/$source_name"
if [[ -d "$xmem" ]]; then
  # Refresh checked-in files while preserving downloaded dependencies and the
  # compiled target tree, so rerunning after a failed build can resume.
  cp -a -- "$source_dir/." "$xmem/"
elif [[ -f "$source_work/setup.sh" ]]; then
  # Recover the layout created by the previous broken script, which copied
  # the repo directly to source_work instead of source_work/<repo-name>.
  xmem="$source_work"
  cp -a -- "$source_dir/." "$xmem/"
else
  cp -a -- "$source_dir" "$source_work/"
fi

[[ -f "$xmem/setup.sh" ]] || die "Could not stage setup.sh under $xmem"
find "$xmem" -type f -name '*.sh' -exec chmod u+x {} +

printf 'Source repo: %s\n' "$source_dir"
printf 'Build copy:  %s\n' "$xmem"
printf 'Running setup.sh; this builds the Linux runtime and dependencies from source.\n'
(cd -- "$xmem" && ./setup.sh)

runtime="$xmem/target/x86_64-pc-windows-msvc/release/victory.exe"
driver="$xmem/deps/mesa-inst/share/vulkan/icd.d/radeon_icd.x86_64.json"
[[ -s "$runtime" ]] || die "setup.sh did not produce the runtime: $runtime"
[[ -s "$driver" ]] || die "setup.sh did not produce the RADV driver file: $driver"

# Assemble the runnable package only after setup succeeds, preserving any
# previously built package if compilation fails.
package_new="$build_root/Six-Seven-Xmem.new"
package_old="$build_root/Six-Seven-Xmem.old"
rm -rf -- "$package_new" "$package_old"
mkdir -p -- "$package_new"
mv -- "$xmem" "$package_new/xmem"
rm -rf -- "$package_new/xmem/.git" "$package_new/xmem/local"
rm -f -- "$package_new/xmem/run.conf"
install -m 755 "$launcher_dir/launch-xmem.sh" "$package_new/launch-xmem.sh"
install -m 755 "$launcher_dir/install-xmem.sh" "$package_new/install-xmem.sh"

cat > "$package_new/README.txt" <<'EOF'
Six-Seven Launcher - Linux AMD edition

Built from the b.xmemlinuz source with setup.sh. The installed launcher does
not compile Rust. Choose Warm, then play, Warm only, or Play; these call the
included xmem/run.sh commands. The first play asks for the game folder.

Install with ./install-xmem.sh or run ./launch-xmem.sh from a terminal.
After installation, settings, saves, logs, Wine prefix, and caches are stored
under ~/.local/share/Six-Seven Launcher/Linux-xmem.

Requires Linux x86_64, an AMD GPU using RADV, and the host packages documented
in xmem/docs/BUILD.md. Wine or Proton is needed to run the Windows game.
EOF

if [[ -e "$package" ]]; then mv -- "$package" "$package_old"; fi
mv -- "$package_new" "$package"
rm -rf -- "$package_old"
rm -f -- "$archive"
tar -C "$build_root" -czf "$archive" 'Six-Seven-Xmem'

printf '\nBuilt package: %s\n' "$archive"
printf 'Copy that archive to the target Linux PC, extract it, then run ./install-xmem.sh or ./launch-xmem.sh.\n'
printf 'The target PC does not need Rust or a compiler.\n'
