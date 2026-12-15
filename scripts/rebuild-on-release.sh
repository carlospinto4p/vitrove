#!/usr/bin/env bash
# Keep the menu's Vitrove at the latest release: install-desktop-entry.sh
# links this script as the repository's git post-commit hook.
#
# After each commit it compares the version in src-tauri/Cargo.toml with the
# version the release binary was built from (target/release/vitrove.version).
# When they differ, it starts the build as a background user service and
# returns at once, so the commit is not held up. The build waits while the
# machine is busy, then runs at low priority, with a CPU quota that leaves 3
# cores free (2 below 12 cores) and a 16G memory limit. When it ends, a desktop notification says which
# version is ready, or that the build failed and where its log is.
#
#   rebuild-on-release.sh           start the build in the background if needed
#   rebuild-on-release.sh --build   build now, in the foreground (the service
#                                   runs this)
#
# Log of the last background build: journalctl --user -u vitrove-rebuild
set -euo pipefail

repo="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
bin="$repo/src-tauri/target/release/vitrove"
stamp="$bin.version"
unit=vitrove-rebuild

source_version() {
  sed -n 's/^version = "\(.*\)"$/\1/p' "$repo/src-tauri/Cargo.toml" | head -n1
}

built_version() {
  cat "$stamp" 2>/dev/null || true
}

# Counted before the service starts: inside it, nproc counts its CPU quota
# as the number of cores (13 on a 16-core machine), not the machine's.
if [[ -n "${VITROVE_USABLE_CORES:-}" ]]; then
  usable="$VITROVE_USABLE_CORES"
else
  cores="$(nproc)"
  if ((cores >= 12)); then usable=$((cores - 3)); else usable=$((cores - 2)); fi
  ((usable >= 1)) || usable=1
fi

if [[ "${1:-}" == "--build" ]]; then
  # Build again if a release was committed while the previous build ran.
  while [[ "$(source_version)" != "$(built_version)" ]]; do
    # Wait while the 1-minute load average is at or over the usable cores.
    while (($(cut -d. -f1 /proc/loadavg) >= usable)); do
      echo "vitrove: load $(cut -d' ' -f1 /proc/loadavg), waiting for under $usable"
      sleep 60
    done
    version="$(source_version)"
    if (cd "$repo" && corepack pnpm tauri build --no-bundle); then
      echo "$version" >"$stamp"
      notify-send -a Vitrove "Vitrove $version is built" \
        "Quit Vitrove from the tray and open it again to use it." || true
    else
      notify-send -a Vitrove -u critical "Vitrove $version did not build" \
        "See journalctl --user -u $unit" || true
      exit 1
    fi
  done
  exit 0
fi

# The menu runs the main checkout's binary, so a commit in a linked
# worktree has nothing to rebuild.
[[ "$(git -C "$repo" rev-parse --git-dir)" == "$(git -C "$repo" rev-parse --git-common-dir)" ]] || exit 0
[[ "$(source_version)" != "$(built_version)" ]] || exit 0
# A build already running checks the version again when it ends.
systemctl --user is-active --quiet "$unit" && exit 0

# Clear the record of a failed earlier run, so the unit name is free.
systemctl --user reset-failed "$unit" 2>/dev/null || true
systemd-run --user --quiet --collect --unit="$unit" \
  --working-directory="$repo" --setenv=PATH="$PATH" \
  --setenv=VITROVE_USABLE_CORES="$usable" \
  -p Nice=10 -p CPUQuota="$((usable * 100))%" \
  -p MemoryMax=16G -p MemorySwapMax=0 \
  "$repo/scripts/rebuild-on-release.sh" --build ||
  echo "vitrove: could not start the background build" >&2
