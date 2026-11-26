# Packaging

Packages are built from the staged binary in `dist/foto` (no compilation):

```bash
./scripts/build-release.sh
./packaging/build-packages.sh
```

The script produces:

- `dist/foto_<version>_amd64.deb` (Debian/Ubuntu, depends on `libxkbcommon0`)
- `dist/foto-<version>-1.x86_64.rpm` (Fedora/RHEL, depends on `libxkbcommon`)
- `dist/foto-<version>-1-x86_64.pkg.tar.zst` (Arch Linux, depends on `libxkbcommon`)

`nfpm` is downloaded into `.tools/` when it is not installed. The Arch package
is built with `makepkg`.

All packages install the binary, desktop entry, icon, man page, example config
and GPL-3.0 license.
