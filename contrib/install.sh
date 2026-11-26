#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Install foto from a prebuilt package/binary, or build it from source.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

usage() {
    cat <<'EOF'
usage: ./contrib/install.sh [--build] [--user] [--no-deps]

  (default)  detect the OS, install runtime dependencies, then install the
             distro package when available (deb/rpm/Arch) or fall back to
             ~/.local/bin/foto. Writes the commented config with "foto config init".
  --build    compile from source instead of using dist/foto
  --user     install the binary into ${XDG_BIN_HOME:-~/.local/bin} even if a
             system package is available
  --no-deps  do not call the system package manager
EOF
}

build=0
user_install=0
with_deps=1
for arg in "$@"; do
    case "$arg" in
        --build) build=1 ;;
        --user) user_install=1 ;;
        --no-deps) with_deps=0 ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown option: $arg" >&2; usage >&2; exit 2 ;;
    esac
done

if [ "$(uname -s)" != "Linux" ]; then
    echo "foto only supports Linux" >&2
    exit 1
fi
if [ "$(uname -m)" != "x86_64" ]; then
    echo "warning: the prebuilt packages are x86_64; this host is $(uname -m)" >&2
fi

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
version="${version:-0.2.2}"

family="unknown"
if [ -r /etc/os-release ]; then
    . /etc/os-release
    case "${ID:-} ${ID_LIKE:-}" in
        *arch*) family="arch" ;;
        *fedora*|*rhel*|*centos*) family="fedora" ;;
        *debian*|*ubuntu*) family="debian" ;;
        *suse*) family="suse" ;;
    esac
fi

have_libxkbcommon() {
    if command -v pacman >/dev/null 2>&1 && pacman -Qq libxkbcommon >/dev/null 2>&1; then
        return 0
    fi
    if command -v dpkg >/dev/null 2>&1 && dpkg -s libxkbcommon0 >/dev/null 2>&1; then
        return 0
    fi
    if command -v rpm >/dev/null 2>&1 && rpm -q libxkbcommon >/dev/null 2>&1; then
        return 0
    fi
    [ -e /usr/lib/libxkbcommon.so.0 ] && return 0
    [ -e /usr/lib64/libxkbcommon.so.0 ] && return 0
    if command -v ldconfig >/dev/null 2>&1; then
        cache="${TMPDIR:-/tmp}/foto-ldconfig.$$"
        ldconfig -p >"$cache" 2>/dev/null || true
        if grep -q 'libxkbcommon.so.0' "$cache"; then
            rm -f "$cache"
            return 0
        fi
        rm -f "$cache"
    fi
    return 1
}

as_root() {
    if [ "$(id -u)" -eq 0 ]; then
        "$@"
    elif command -v sudo >/dev/null 2>&1; then
        sudo "$@"
    else
        return 1
    fi
}

install_deps() {
    [ "$with_deps" -eq 1 ] || return 0
    have_libxkbcommon && return 0
    echo "installing runtime dependency libxkbcommon"
    case "$family" in
        arch)
            command -v pacman >/dev/null 2>&1 && as_root pacman -S --needed --noconfirm libxkbcommon || true
            ;;
        debian)
            if command -v apt-get >/dev/null 2>&1; then
                as_root apt-get update || true
                as_root apt-get install -y libxkbcommon0 || true
            fi
            ;;
        fedora)
            command -v dnf >/dev/null 2>&1 && as_root dnf install -y libxkbcommon || true
            ;;
        suse)
            command -v zypper >/dev/null 2>&1 && as_root zypper --non-interactive install libxkbcommon0 || true
            ;;
    esac
    if ! have_libxkbcommon; then
        echo "warning: libxkbcommon is missing; foto will not start until it is installed" >&2
    fi
}

install_deps

binary=""
system_installed=0
if [ "$build" -eq 0 ] && [ "$user_install" -eq 0 ]; then
    case "$family" in
        arch)
            shopt -s nullglob
            packages=(dist/foto-"$version"-1-x86_64.pkg.tar.zst)
            shopt -u nullglob
            if [ "${#packages[@]}" -gt 0 ] && command -v pacman >/dev/null 2>&1; then
                echo "installing Arch package ${packages[0]}"
                as_root pacman -U --noconfirm "$root/${packages[0]}" && system_installed=1 || true
            fi
            ;;
        debian)
            shopt -s nullglob
            packages=(dist/foto_"$version"_amd64.deb)
            shopt -u nullglob
            if [ "${#packages[@]}" -gt 0 ] && command -v apt-get >/dev/null 2>&1; then
                echo "installing Debian package ${packages[0]}"
                as_root apt-get install -y "$root/${packages[0]}" && system_installed=1 || true
            fi
            ;;
        fedora)
            shopt -s nullglob
            packages=(dist/foto-"$version"-1.x86_64.rpm)
            shopt -u nullglob
            if [ "${#packages[@]}" -gt 0 ] && command -v dnf >/dev/null 2>&1; then
                echo "installing Fedora package ${packages[0]}"
                as_root dnf install -y "$root/${packages[0]}" && system_installed=1 || true
            fi
            ;;
    esac
fi

if [ "$system_installed" -eq 1 ]; then
    binary="/usr/bin/foto"
    # A stale ~/.local/bin/foto shadows /usr/bin in most PATHs.
    for candidate in "${XDG_BIN_HOME:-$HOME/.local/bin}/foto" "$HOME/.local/bin/foto"; do
        if [ -x "$candidate" ] && [ "$candidate" != "/usr/bin/foto" ]; then
            install -Dm755 "$binary" "$candidate"
            echo "updated existing $candidate to $version"
        fi
    done
else
    if [ "$build" -eq 0 ] && [ -x dist/foto ]; then
        echo "using prebuilt binary: dist/foto"
        binary="$root/dist/foto"
    elif [ "$build" -eq 0 ] && command -v curl >/dev/null 2>&1; then
        echo "dist/foto is missing; downloading foto $version"
        mkdir -p dist
        if curl -fsSL "https://github.com/SONGOKU00mjk/Foto/releases/download/v$version/foto" -o dist/foto; then
            chmod +x dist/foto
            if curl -fsSL "https://github.com/SONGOKU00mjk/Foto/releases/download/v$version/foto.sha256" -o dist/foto.sha256 2>/dev/null; then
                (cd "$root" && sha256sum -c dist/foto.sha256) || {
                    echo "checksum mismatch; removing download" >&2
                    rm -f dist/foto
                }
            fi
            [ -x dist/foto ] && binary="$root/dist/foto"
        fi
    fi
    if [ -z "$binary" ]; then
        if ! command -v cargo >/dev/null 2>&1; then
            echo "no prebuilt binary, no download and no cargo; cannot install" >&2
            exit 1
        fi
        echo "building foto from source"
        cargo build --release --locked
        binary="$root/target/release/foto"
    fi
    bindir="${XDG_BIN_HOME:-$HOME/.local/bin}"
    mkdir -p "$bindir"
    install -Dm755 "$binary" "$bindir/foto"
    binary="$bindir/foto"
    echo "installed $binary"
fi

configdir="${XDG_CONFIG_HOME:-$HOME/.config}/foto"
config="$configdir/config.kdl"
mkdir -p "$configdir"
if [ -f "$config" ] && ! grep -q '^config-version' "$config"; then
    backup="$config.bak.$(date +%Y-%m-%d-%H%M%S)"
    echo "backing up the old prototype config to $backup"
    mv "$config" "$backup"
fi
"$binary" --config "$config" config init --if-missing

echo
echo "foto $version installed: $binary"
echo "config: $config"
echo "Add the layer rule and binds from contrib/niri-binds.kdl, then run:"
echo "  foto doctor"
if [ -z "${WAYLAND_DISPLAY:-}" ]; then
    echo "note: WAYLAND_DISPLAY is not set in this shell; run foto inside your Wayland session"
fi
