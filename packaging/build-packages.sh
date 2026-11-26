#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Build .deb, .rpm and Arch packages from the staged dist/foto binary.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
if [ -z "$version" ]; then
    echo "cannot read version from Cargo.toml" >&2
    exit 1
fi

if [ ! -x dist/foto ]; then
    echo "dist/foto is missing; building it first"
    ./scripts/build-release.sh
fi

nfpm="${NFPM:-}"
if [ -z "$nfpm" ] || [ ! -x "$nfpm" ]; then
    if command -v nfpm >/dev/null 2>&1; then
        nfpm="$(command -v nfpm)"
    elif [ -x .tools/nfpm ]; then
        nfpm="$root/.tools/nfpm"
    else
        echo "downloading nfpm into .tools/"
        mkdir -p .tools
        url="$(curl -fsSL https://api.github.com/repos/goreleaser/nfpm/releases/latest \
            | jq -r '.assets[] | select(.name | test("Linux_x86_64.tar.gz$")) | .browser_download_url' \
            | head -1)"
        if [ -z "$url" ] || [ "$url" = "null" ]; then
            echo "cannot find an nfpm release asset" >&2
            exit 1
        fi
        curl -fsSL "$url" | tar xz -C .tools nfpm
        nfpm="$root/.tools/nfpm"
    fi
fi

config="$(mktemp)"
trap 'rm -f "$config"' EXIT
sed "s/__VERSION__/$version/g" packaging/nfpm.yaml > "$config"

"$nfpm" package --config "$config" --packager deb \
    --target "dist/foto_${version}_amd64.deb"
"$nfpm" package --config "$config" --packager rpm \
    --target "dist/foto-${version}-1.x86_64.rpm"

# Arch package. The PKGBUILD expects the binary and assets next to it.
archdir="$root/target/archpkg"
rm -rf "$archdir"
mkdir -p "$archdir"
cp packaging/arch/PKGBUILD "$archdir/PKGBUILD"
cp dist/foto "$archdir/foto"
cp assets/foto.desktop "$archdir/foto.desktop"
cp assets/foto.svg "$archdir/foto.svg"
cp docs/foto.1 "$archdir/foto.1"
cp assets/config.example.kdl "$archdir/config.example.kdl"
cp README.md "$archdir/README.md"
cp CHANGELOG.md "$archdir/CHANGELOG.md"
cp LICENSE "$archdir/LICENSE"
(
    cd "$archdir"
    makepkg -f --nodeps --noconfirm >/dev/null
)
cp "$archdir"/foto-"$version"-1-x86_64.pkg.tar.zst dist/

ls -lh dist/foto_*.deb dist/foto-*.rpm dist/foto-*.pkg.tar.zst
