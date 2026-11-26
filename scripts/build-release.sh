#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Build a release binary and stage it in dist/ for contrib/install.sh.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

# In the development sandbox HOME/cargo are read-only; use the local cargo home
# when it exists. On a normal machine the default CARGO_HOME is used.
if [ -z "${CARGO_HOME:-}" ] && [ -d "$root/.cargo-home" ]; then
    export CARGO_HOME="$root/.cargo-home"
fi

cargo build --release --locked
mkdir -p dist
install -Dm755 target/release/foto dist/foto
sha256sum dist/foto > dist/foto.sha256
ls -lh dist/foto
cat dist/foto.sha256
