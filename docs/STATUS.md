# Implementation status

## Implemented and verified

- Layer-shell overlay (namespace `foto`), keyboard-exclusive, shm double buffer,
  rounded background, gradient, border and top highlight; scale-aware buffers.
- Client-side key repeat (smithay-client-toolkit timer): holding arrow keys,
  Page Up/Down, Backspace and Delete repeats continuously.
- Content-sized window (`auto-height`): the surface shrinks to the number of
  results, capped by the configured height. Dmenu with three lines measures
  640x160 instead of 640x440.
- XDG desktop entries from user/system/Flatpak directories, localized names,
  Hidden/NoDisplay/TryExec handling, dedupe by desktop ID.
- Desktop Exec parsing and field codes without a shell; Terminal entries use the
  configured terminal command.
- Icon theme lookup (PNG and SVG) with hicolor/pixmaps fallback and monogram
  fallback; lazy per-icon lookup keeps startup fast. SVG rendering is verified
  against the system hicolor theme with resvg text/raster features disabled.
- Fuzzy and substring matching, smart case, per-field weights, highlight ranges,
  frecency cache.
- List UI with accent selection bar, glow, icon tiles, scrolling, mouse click and
  wheel, keyboard editing, Ctrl+W/U/A/E, Home/End, Page Up/Down.
- Fade-in animation with smoothstep opacity and a 16 ms timer; configurable or
  disabled (`effects.fade`, `effects.fade-ms`).
- xdg-activation token request with a 200 ms fallback.
- dmenu mode with clean stdout, index mode, prompt-only text dialog, `--search`
  and `--select`.
- Wallpaper catalog (recursive scan, extension filter), background thumbnail
  workers with disk cache, grid layout, configurable labels/gap, large preview
  panel (image, resolution, format, size, folder, CURRENT pill), current
  wallpaper dot and preselect, Enter to apply, Alt+R random, Ctrl+R rescan.
- Pressing Tab in the launcher loads the image catalog on demand; the empty-grid
  bug where images were only scanned when starting with `foto wallpaper` is fixed.
- Custom colors-only themes from `<config-dir>/themes/<name>.kdl`.
- Desktop actions are parsed and listed as "App — Action" entries when
  `apps.show-actions #true`.
- Double-click launches an app or applies a wallpaper.
- Fade-out on close in addition to fade-in.
- Fully configurable key bindings (multi-chord per action), including paste,
  clear, word deletion and cursor movement.
- Wayland clipboard paste (Ctrl+V), password masking (`--password`) and
  `--select-index`.
- Desktop actions, custom themes, preview panel and prebuilt installer.
- Lazy wallpaper dimensions and memory-bounded thumbnail decoding.
- Fractional-scale support through `wp_fractional_scale_v1` (verified at 1.5×
  on niri; renders at the next integer buffer scale).
- Backends: wally (daemon-aware `set` vs `--replace`), swaybg, awww, the native
  `foto wall-daemon` (per-output background surfaces, fill/fit/stretch/center/tile,
  restore on start), argv command with `{}`, shell command with environment variables.
- IME through `zwp_text_input_v3` (preedit, commit, delete surrounding text);
  compose/dead keys continue to come from the compositor keymap.
- Per-output picker: Alt+O cycles all outputs and each monitor; the apply path
  passes `-o` to wally/swaybg and the output to the native daemon.
- Selection slide animation between list rows (90 ms smoothstep, disabled with
  `window.animations #false`).
- KDL config: full schema, defaults, strict validation, span errors, five themes,
  `config print` round-trip, and `config init` writing a complete commented
  template (with backup/force/if-missing).
- `doctor` (text and JSON), `--check-config`, `config path|print|init`,
  `wallpaper set|next|random|current`.

Tests: 51 unit + 7 CLI integration (58 total), all passing; release build
locked, formatted and clippy-clean (`-D warnings`).

GitHub readiness: CI (`.github/workflows/ci.yml`), tagged release workflow,
`CHANGELOG.md`, repository metadata in `Cargo.toml`, and `scripts/publish.sh`
(not run yet).

Measured on this machine (niri 26.04, 1920x1080 scale 1, release build, warm
fontconfig after the first launch):

| Metric | Value |
|---|---|
| First frame, apps | ~32 ms |
| First frame, wallpaper grid | ~40–48 ms |
| First frame at 1.5× fractional scale | ~71 ms |
| Binary | 5.2 MB, stripped, no GTK/Qt/Pango/Cairo |
| Peak RSS, picker, warm thumbnail cache | ~40 MB |
| Peak RSS, cold cache with 8K PNGs | 550–650 MB transient (bounded serial decode) |

## Known limitations

- The native daemon paints static images (first frame for animated files) without
  cross-fade; wally remains the richest backend for animated wallpapers.
- The IME wiring is compiled and negotiated but could not be exercised with an
  installed IME on this machine.
- Grid selection snaps; the list selection slides.
- No per-output preview thumbnails; Alt+O selects the target output.

## Distribution

`dist/foto` is a prebuilt x86_64 release binary used by `contrib/install.sh`
by default. `./contrib/install.sh --build` compiles from source instead.
`scripts/build-release.sh` refreshes the staged binary and its SHA-256.
The PKGBUILD source URL points at the v0.2.1 tag; a man page is included in the packages.

## Environment notes

The development sandbox has a read-only `$HOME`, so the built binary and the new
config were not installed into `~/.local/bin` or `~/.config/foto`. Run
`contrib/install.sh` (it backs up the old prototype config and calls
`foto config init`) or run `foto config init` yourself. Verification screenshots
were written to `~/Pictures/Screenshots` by niri during the smoke tests.
