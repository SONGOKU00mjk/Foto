# Changelog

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
