#!/usr/bin/env bash
# Build the vitrove app, add it to the Linux application menu, and start it
# at login.
#
# Builds the release binary (no installers), then installs, for the current
# user only:
#   - the icon, in each size, under ~/.local/share/icons/hicolor/
#   - ~/.local/share/applications/vitrove.desktop, which opens the window
#   - ~/.config/autostart/vitrove.desktop, which starts the app at login with
#     --hidden: tray icon only, window closed
#
# Both entries point at this checkout's build. The script also links
# scripts/rebuild-on-release.sh as the git post-commit hook, which rebuilds
# that binary in the background after each commit that changes the version.
# After a pull, which makes no commit, run this script again to rebuild.
# --no-build skips the build and only reinstalls the icon, the entries and
# the hook.
#
# The files are named vitrove.desktop because the window reports `vitrove` as
# its app id (Tauri leaves the GTK app id unset unless `enableGTKAppId` is on),
# and the desktop matches the window to its launcher icon by that name.
set -euo pipefail

repo="$(cd "$(dirname "$0")/.." && pwd)"
tauri="$repo/src-tauri"
bin="$tauri/target/release/vitrove"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
config="${XDG_CONFIG_HOME:-$HOME/.config}"

if [[ "${1:-}" != "--no-build" ]]; then
  version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$tauri/Cargo.toml" | head -n1)"
  (cd "$repo" && corepack pnpm tauri build --no-bundle)
  # What rebuild-on-release.sh compares against.
  echo "$version" >"$bin.version"
fi

[[ -x "$bin" ]] || { echo "No binary at $bin. Run without --no-build first." >&2; exit 1; }

icons="$tauri/icons"
install_icon() { install -Dm644 "$1" "$data/icons/hicolor/$2/apps/vitrove.${1##*.}"; }
install_icon "$icons/32x32.png" 32x32
install_icon "$icons/64x64.png" 64x64
install_icon "$icons/128x128.png" 128x128
install_icon "$icons/128x128@2x.png" 256x256
install_icon "$icons/icon.png" 512x512
install_icon "$icons/app-icon.svg" scalable

# $1: path of the entry, $2: Exec line, $3: extra lines.
write_entry() {
  mkdir -p "$(dirname "$1")"
  cat >"$1" <<EOF
# Installed by $repo/scripts/install-desktop-entry.sh
[Desktop Entry]
Type=Application
Name=Vitrove
GenericName=System Monitor
Comment=CPU, memory, disk and GPU use, and which programs use them
Exec=$2
Icon=vitrove
Terminal=false
Categories=System;Monitor;
Keywords=cpu;memory;disk;gpu;monitor;usage;
StartupWMClass=vitrove
$3
EOF
}

menu_entry="$data/applications/vitrove.desktop"
autostart_entry="$config/autostart/vitrove.desktop"
write_entry "$menu_entry" "$bin" "StartupNotify=true"
write_entry "$autostart_entry" "$bin --hidden" "X-GNOME-Autostart-enabled=true"

command -v update-desktop-database >/dev/null && update-desktop-database "$data/applications" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$data/icons/hicolor" || true
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true

hook="$(git -C "$repo" rev-parse --path-format=absolute --git-path hooks)/post-commit"
if [[ -e "$hook" && "$(readlink -f "$hook")" != "$repo/scripts/rebuild-on-release.sh" ]]; then
  echo "Left $hook alone: it is another hook. Rebuilds after a release are off." >&2
else
  ln -sfn "$repo/scripts/rebuild-on-release.sh" "$hook"
  echo "Installed $hook"
fi

echo "Installed $menu_entry"
echo "Installed $autostart_entry"
