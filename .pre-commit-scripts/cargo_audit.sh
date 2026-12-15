#!/usr/bin/env bash
# Runs `cargo audit` on src-tauri/Cargo.lock (settings in .cargo/audit.toml).
#
# git exports GIT_INDEX_FILE and other GIT_* variables to its hooks. cargo-audit
# updates its advisory database (a git checkout under ~/.cargo) with a built-in
# git library that honours them, so it wrote that checkout's index over this
# repository's .git/index and broke the commit (2026-11-20). Remove them first.
set -euo pipefail

while IFS= read -r var; do
  unset "$var"
done < <(compgen -e | grep '^GIT_' || true)

exec cargo audit --file src-tauri/Cargo.lock
