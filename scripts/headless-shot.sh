#!/usr/bin/env bash
# Screenshot the REAL Vitrove window (Tauri's WebKitGTK webview), fully
# off-screen: the app runs inside a headless cage compositor with its own
# Wayland socket and its own D-Bus session, and grim captures it. No window
# appears on the desktop, focus is never touched, and a Vitrove already in
# the tray is not reached (single-instance looks for it on the session bus).
# The window shows this machine's real readings. SHOT_WAIT (seconds,
# default 3) waits longer before the shot, so the charts have more history.
#
# Needs: cage, grim, ImageMagick, dbus-run-session, and a debug build:
#   corepack pnpm tauri build --debug --no-bundle
#
# Usage: scripts/headless-shot.sh <output.png>
set -u

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
bin="$here/src-tauri/target/debug/vitrove"
out="$(realpath -m "${1:?output.png}")"

if [[ -z "${_VITROVE_SHOT_INNER:-}" ]]; then
  for tool in cage grim magick dbus-run-session; do
    command -v "$tool" >/dev/null || { echo "error: $tool not found" >&2; exit 1; }
  done
  [[ -x "$bin" ]] || { echo "error: build first: corepack pnpm tauri build --debug --no-bundle" >&2; exit 1; }
  # Its own runtime folder: a private session must not take over the
  # desktop's. A core limit of one byte: a crash leaves no crash record.
  runtime="$(mktemp -d)"
  # The document portal of the private session can still be unmounting
  # its folder in here when the session ends: retry for a few seconds.
  trap 'for _ in 1 2 3 4 5; do rm -rf "$runtime" 2>/dev/null && break; sleep 1; done' EXIT
  env XDG_RUNTIME_DIR="$runtime" _VITROVE_SHOT_INNER=1 WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
    prlimit --core=1:1 -- dbus-run-session -- cage -- "${BASH_SOURCE[0]}" "$out" 2>/dev/null
  exit $?
fi

# Inside cage. A throwaway data folder keeps the webview's storage out of
# the user's real one.
data="$(mktemp -d)"
env -u DISPLAY GDK_BACKEND=wayland XDG_DATA_HOME="$data" "$bin" >/dev/null 2>&1 &
app=$!
trap 'kill "$app" 2>/dev/null; wait "$app" 2>/dev/null; rm -rf "$data"' EXIT

# The webview paints after the window maps: retry until the frame has real
# content (a blank frame has one colour), then let the reads finish.
rc=1
for _ in $(seq 1 30); do
  sleep 1
  grim "$out" 2>/dev/null || continue
  if [[ "$(magick identify -format '%k' "$out" 2>/dev/null || echo 1)" -gt 100 ]]; then
    rc=0
    break
  fi
done
if [[ "$rc" -eq 0 ]]; then
  sleep "${SHOT_WAIT:-3}"
  grim "$out"
fi
exit "$rc"
