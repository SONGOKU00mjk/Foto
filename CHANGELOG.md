# Changelog

## 0.2.5

### Fixed

- Hyprland configuration is Lua, not hyprlang. Replaced
  `contrib/hyprland.conf` with `contrib/hyprland.lua` using `hl.on`,
  `hl.bind`, `hl.exec_cmd` and `hl.layer_rule`; updated the compositor guide.
- `--theme NAME` now reports parse errors in a custom theme file instead of
  falling through to "unknown theme".

### Changed

- Version 0.2.5.

## 0.2.4

### Added

- `foto theme list|path|show NAME` and `foto theme new NAME --base THEME`.
- Theme inheritance: a custom theme can use `base "kanagawa"` and override only
  the colors it needs.
- Five new built-in palettes: kanagawa, rose-pine, everforest, solarized-dark and
  one-dark (ten total).
- `docs/themes.md`: authoring guide, color-key table, alpha rules, testing and
  contribution instructions.
- `--theme NAME` now accepts custom themes, not only built-ins.

### Changed

- Version 0.2.4.

## 0.2.3

### Added

- One-line installer:
  `curl -fsSL https://github.com/SONGOKU00mjk/Foto/releases/latest/download/install.sh | bash`
- Ready-to-copy compositor files for Hyprland, sway and MangoWC:
  `contrib/hyprland.conf`, `contrib/sway.conf`, `contrib/mango.conf`.
- MangoWC section in the compositor guide, including `exec_once`, `spawn`
  bindings and config validation.

### Changed

- The standalone installer verifies the release SHA-256, installs
  `libxkbcommon`, refreshes a shadowing `~/.local/bin/foto`, and writes the
  commented config.
- Release asset `install.sh` is now the standalone one-liner.
- Version 0.2.3.

## 0.2.2

### Added

- dmenu field support: `--dmenu0` (NUL input), `--with-nth`, `--accept-nth`,
  `--match-nth`, `--nth-delimiter` and `--only-match`.
- fuzzel-style custom dmenu entries; `--only-match` disables them.
- Multi-compositor tutorial for niri, sway, Hyprland, river, labwc and Wayfire.
- Screenshots for the launcher, wallpaper picker and dmenu mode.
- A fuzzel comparison and a dependency-footprint explanation in the README.

### Changed

- Thumbnail cache keys use a small FNV-1a hash instead of blake3, removing a
  dependency and trimming the release binary.
- Removed the unused tracing `env-filter` feature.
- Version 0.2.2.

## 0.2.1

### Fixed

- **wally backend**: daemon detection now probes wally's Unix socket
  (`$XDG_RUNTIME_DIR/wally-$WAYLAND_DISPLAY.sock`). `wally --query` returns
  success even without a daemon, which made foto call `wally set` and fail with
  “no wally daemon answered”. Without a daemon foto now uses `wally --replace`.
- **installer**: Arch packages are passed to `pacman -U` by absolute path, so
  installing from a checkout no longer fails with “could not find or read package”.
- **installer**: `libxkbcommon` detection uses the distro package database and a
  temporary file instead of piping `ldconfig` into `grep` under `pipefail`, which
  produced a false “missing” warning.
- **installer**: after a system package install, an existing `~/.local/bin/foto`
  is refreshed so it no longer shadows the new version.
- Version bumped to 0.2.1 for the rebuilt packages.

## 0.2.0

### Added

- Large wallpaper preview panel (image, resolution, format, size, folder, CURRENT badge) with configurable width.
- Custom colors-only themes in `<config-dir>/themes/<name>.kdl`.
- Desktop actions as launchable entries (`apps.show-actions`).
- Configurable key bindings for every action, with multi-chord support.
- Wayland clipboard paste (Ctrl+V) for the query.
- Password masking (`--password`) and `--select-index`.
- Fade-out on close, double-click activate, selection glow/accent bar, icon tiles.
- Fractional-scale rendering through `wp_fractional_scale_v1` (verified at 1.5×).
- Native wallpaper daemon `foto wall-daemon`: per-output background surfaces,
  fill/fit/stretch/center/tile, restore on start and a JSON Unix-socket protocol.
- IME through `zwp_text_input_v3` (preedit, commit, delete surrounding text).
- Per-output picker with Alt+O and output flags for all backends.
- Selection slide animation between list rows.
- Prebuilt `dist/foto` and an installer that uses it without a Rust toolchain.
- CI and release workflows, `scripts/build-release.sh`, `scripts/publish.sh`.

### Changed

- The surface is content-sized and resizes while filtering; no bottom dead space.
- Tab now loads the wallpaper catalog on demand (previously only `foto wallpaper` did).
- Wallpaper dimensions are read lazily; startup no longer opens every image.
- Thumbnail decoding is memory-bounded and serialized for large wallpapers.
- Release profile: fat LTO, stripped, `opt-level = "s"` (5.0 MB binary).
- Wallpaper picker prioritizes the preview decode.

### Fixed

- Holding arrow keys did not repeat; client-side repeat is now wired through
  smithay-client-toolkit.
- The old empty-grid behaviour when switching modes with Tab.
- Fade-out and resize loops on compositors that clamp layer sizes.

## 0.1.0

Initial implementation: layer-shell launcher, desktop entries, fuzzy search,
dmenu mode, wallpaper picker/backends, KDL configuration.
