#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Commit and push foto to GitHub. Run this only when the owner asks for it.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

remote="https://github.com/songoku00mjk/foto.git"

cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release --locked
./scripts/build-release.sh

if [ ! -d .git ]; then
    git init -b main
fi
if ! git remote get-url origin >/dev/null 2>&1; then
    git remote add origin "$remote"
fi

git add -A
if git diff --cached --quiet; then
    echo "nothing to commit"
else
    git commit -m "${1:-foto: release 0.2.0}"
fi
git push -u origin main --follow-tags
