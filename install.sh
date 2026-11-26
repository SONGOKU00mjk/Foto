#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Standalone foto installer for a copy-paste one-liner:
#   curl -fsSL https://github.com/SONGOKU00mjk/Foto/releases/latest/download/install.sh | bash
set -euo pipefail

user_install=0
with_deps=1
for arg in "$@"; do
    case "$arg" in
        --user) user_install=1 ;;
        --no-deps) with_deps=0 ;;
        -h|--help)
            echo "usage: install.sh [--user] [--no-deps]"
            echo "  --user     install to XDG_BIN_HOME or ~/.local/bin"
            echo "  --no-deps  skip libxkbcommon installation"
            exit 0
            ;;
        *) echo "unknown option: $arg" >&2; exit 2 ;;
    esac
done

if [ "$(uname -s)" != "Linux" ]; then
    echo "foto only supports Linux" >&2
    exit 1
fi
case "$(uname -m)" in
    x86_64|amd64) ;;
    *) echo "warning: release binaries are x86_64; this host is $(uname -m)" >&2 ;;
esac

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
    command -v pacman >/dev/null 2>&1 && pacman -Qq libxkbcommon >/dev/null 2>&1 && return 0
    command -v dpkg >/dev/null 2>&1 && dpkg -s libxkbcommon0 >/dev/null 2>&1 && return 0
    command -v rpm >/dev/null 2>&1 && rpm -q libxkbcommon >/dev/null 2>&1 && return 0
    [ -e /usr/lib/libxkbcommon.so.0 ] && return 0
    [ -e /usr/lib64/libxkbcommon.so.0 ] && return 0
    if command -v ldconfig >/dev/null 2>&1; then
        cache="${TMPDIR:-/tmp}/foto-ldconfig.$$"
        ldconfig -p >"$cache" 2>/dev/null || true
        grep -q 'libxkbcommon.so.0' "$cache" && { rm -f "$cache"; return 0; }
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

if [ "$with_deps" -eq 1 ] && ! have_libxkbcommon; then
    echo "installing libxkbcommon"
    case "$family" in
        arch) command -v pacman >/dev/null 2>&1 && as_root pacman -S --needed --noconfirm libxkbcommon || true ;;
        debian) if command -v apt-get >/dev/null 2>&1; then as_root apt-get update || true; as_root apt-get install -y libxkbcommon0 || true; fi ;;
        fedora) command -v dnf >/dev/null 2>&1 && as_root dnf install -y libxkbcommon || true ;;
        suse) command -v zypper >/dev/null 2>&1 && as_root zypper --non-interactive install libxkbcommon0 || true ;;
    esac
    have_libxkbcommon || echo "warning: libxkbcommon is still missing" >&2
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

source_bin=""
if [ -x "$PWD/dist/foto" ] && [ -f "$PWD/Cargo.toml" ]; then
    echo "using local dist/foto"
    source_bin="$PWD/dist/foto"
else
    command -v curl >/dev/null 2>&1 || { echo "curl is required" >&2; exit 1; }
    base="https://github.com/SONGOKU00mjk/Foto/releases/latest/download"
    echo "downloading the latest foto release"
    curl -fsSL "$base/foto" -o "$tmp/foto"
    curl -fsSL "$base/foto.sha256" -o "$tmp/foto.sha256"
    expected="$(awk 'NR==1 {print $1}' "$tmp/foto.sha256")"
    actual="$(sha256sum "$tmp/foto" | awk '{print $1}')"
    if [ -z "$expected" ] || [ "$expected" != "$actual" ]; then
        echo "checksum verification failed" >&2
        exit 1
    fi
    chmod +x "$tmp/foto"
    source_bin="$tmp/foto"
fi

bin=""
if [ "$user_install" -eq 0 ] && { [ "$(id -u)" -eq 0 ] || command -v sudo >/dev/null 2>&1; }; then
    if as_root install -Dm755 "$source_bin" /usr/local/bin/foto; then
        bin="/usr/local/bin/foto"
        for candidate in "${XDG_BIN_HOME:-$HOME/.local/bin}/foto" "$HOME/.local/bin/foto"; do
            if [ -x "$candidate" ] && [ "$candidate" != "$bin" ]; then
                install -Dm755 "$source_bin" "$candidate"
                echo "updated existing $candidate"
            fi
        done
    else
        echo "system install failed; falling back to user install" >&2
    fi
fi
if [ -z "$bin" ]; then
    bindir="${XDG_BIN_HOME:-$HOME/.local/bin}"
    mkdir -p "$bindir"
    install -Dm755 "$source_bin" "$bindir/foto"
    bin="$bindir/foto"
fi

configdir="${XDG_CONFIG_HOME:-$HOME/.config}/foto"
config="$configdir/config.kdl"
mkdir -p "$configdir"
if [ -f "$config" ] && ! grep -q '^config-version' "$config"; then
    backup="$config.bak.$(date +%Y-%m-%d-%H%M%S)"
    mv "$config" "$backup"
    echo "backed up old config to $backup"
fi
"$bin" --config "$config" config init --if-missing

echo
echo "foto installed: $bin"
echo "config: $config"
echo "run: foto doctor"
case ":$PATH:" in
    *":$(dirname "$bin"):"*) ;;
    *) echo "note: $(dirname "$bin") is not on PATH" ;;
esac
