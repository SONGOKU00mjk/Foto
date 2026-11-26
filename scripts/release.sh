#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Build packages and publish the GitHub release for the current version.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
tag="v$version"

if ! git rev-parse "$tag" >/dev/null 2>&1; then
    echo "missing git tag $tag" >&2
    exit 1
fi
if ! command -v gh >/dev/null 2>&1; then
    echo "gh is required to publish the release" >&2
    exit 1
fi

./scripts/build-release.sh
./packaging/build-packages.sh

gh release create "$tag" \
    --title "foto $version" \
    --generate-notes \
    --verify-tag \
    dist/foto \
    dist/foto.sha256 \
    "dist/foto_${version}_amd64.deb" \
    "dist/foto-${version}-1.x86_64.rpm" \
    "dist/foto-${version}-1-x86_64.pkg.tar.zst" \
    assets/config.example.kdl \
    contrib/install.sh
