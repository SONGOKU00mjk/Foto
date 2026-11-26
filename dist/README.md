# Prebuilt binary

`dist/foto` is a stripped x86_64 Linux release build of foto. It is used by
`contrib/install.sh` by default so installing does not require a Rust
toolchain or a compile step:

```bash
./contrib/install.sh           # installs dist/foto
./contrib/install.sh --build   # rebuilds from source, then installs
```

Regenerate it after source changes:

```bash
./scripts/build-release.sh
```

The binary requires Wayland, libxkbcommon and fontconfig at runtime; wallpaper
application additionally needs wally, swaybg or awww (all optional).
