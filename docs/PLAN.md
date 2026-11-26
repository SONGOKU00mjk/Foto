# foto project plan

The approved plan for replacing fuzzel with foto. Status is tracked in
[`STATUS.md`](STATUS.md); this file records the decisions and the intended shape
of the project so later phases do not drift.

## Goal

A single-binary Wayland launcher that (a) replaces fuzzel for applications and
dmenu workflows, (b) browses images as thumbnails and applies wallpapers, and
(c) is configured in KDL. No GTK or Qt at runtime.

Target: wlr-layer-shell compositors, niri first-class.

## Success criteria

1. Opens on the focused output in under 100 ms and lists installed applications with icons.
2. fzf-style search with highlighting and frecency; Enter launches with xdg-activation.
3. `cliphist list | foto --dmenu` prints exactly the selected line.
4. `foto wallpaper` shows the wallpaper directory as a thumbnail grid and applies the selection through wally.
5. `foto wallpaper next|random|current` works headlessly.
6. KDL configuration with `path:line:column` errors and `--check-config`.
7. Crisp at scale 1 and 2, rounded corners and border; compositor blur via a `foto` layer rule.
8. No GTK/Qt, binary under 15 MB, RSS under 80 MB with thumbnails.
9. Tests, README, man page, PKGBUILD and installer.

## Decisions

| Decision | Choice | Why |
|---|---|---|
| Rendering | Native Wayland (smithay-client-toolkit), tiny-skia, cosmic-text | No toolkit dependency, fuzzel-like visuals, CPU rendering is sufficient |
| Text | cosmic-text with font fallback | Shaping, Nerd Font glyphs, ellipsis |
| Wallpaper painting | Delegated to wally (default), swaybg, awww or a user command | wally already owns background surfaces and transitions; foto owns the picker |
| Config | KDL, hand-written typed parser over the kdl AST | Span-accurate diagnostics, strict unknown-key rejection |
| Search | Custom fuzzy matcher with field weights and frecency boost | Predictable scoring, no extra matcher dependency |
| Repository | Single binary crate with module boundaries | Small project; split only if a second binary appears |
| State | JSON in XDG state/cache, atomic writes | Simple, inspectable, crash-safe |
| License | MIT | Permissive, matches the lightweight-tool ethos |

## Architecture

```
config/     KDL parsing, validation, themes
catalog/    desktop entries, Exec field codes, icons, image scanning
search/     fuzzy matcher, frecency, ranking
render/     tiny-skia canvas, cosmic-text, list/grid layout
wallpaper/  backend argv construction, state, thumbnail workers
ui/         layer shell, shm buffers, input, activation, app state machine
```

Public contracts:

- CLI flags and exit codes (0 success, 1 cancel/runtime, 2 usage/config).
- KDL schema (see `docs/config-reference.md`).
- Backend contract: argv array with a `{}` placeholder, or `shell-command`
  receiving `FOTO_WALLPAPER` and `FOTO_OUTPUT` in the environment.
- State and cache JSON formats, versioned.
- dmenu stdout purity.

## Phases

| Phase | Content | Status |
|---|---|---|
| 0 | Layer-shell spike, text input, activation, latency | done |
| 1 | Crate, config parser, themes, CLI, doctor | done |
| 2 | Desktop catalog, icons, matcher, list UI, launching | done |
| 3 | Wallpaper catalog, thumbnails, grid, backend, state | done |
| 4 | dmenu, prompt mode, niri binds, migration notes | done |
| 5 | Polish: preview pane, animations, custom theme files, actions, per-output, fractional scaling, clipboard paste | partial |
| 6 | Docs, packaging, release tag | partial |

## Out of scope for v1

X11, IME, color emoji, online wallpaper providers, window switcher, plugin
system, root, telemetry. A native wallpaper daemon (`foto-wall`) is the main
additive follow-up behind the existing backend trait.

## Verification

Unit and CLI tests: `cargo test` (50 tests). Release startup measured at
29 ms for apps and 30 ms for the wallpaper picker. Peak RSS for the picker with
40 thumbnails: 60 MB. Screenshots were verified against expected pixel regions
(header prompt, cursor, counter, selection row, grid cells, current marker).
