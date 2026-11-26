# Themes

foto ships with ten palettes and accepts colors-only theme files. A theme can
extend a built-in or another custom theme.

## Built-in themes

| Name | Character |
|---|---|
| `tokyo-night` | blue/purple, the default |
| `catppuccin-mocha` | soft mauve and lavender |
| `gruvbox-dark` | warm retro amber |
| `nord` | cool arctic blue |
| `dracula` | high-contrast violet |
| `kanagawa` | ink, wave blue and gold |
| `rose-pine` | muted rose and iris |
| `everforest` | forest green and cream |
| `solarized-dark` | classic teal and solar gold |
| `one-dark` | Atom One Dark |

| Kanagawa | Rose Pine |
|---|---|
| ![Kanagawa](screenshots/theme-kanagawa.png) | ![Rose Pine](screenshots/theme-rose-pine.png) |

See all palettes and the effective colors:

```bash
foto theme list
foto theme show kanagawa
foto --theme rose-pine --select-index 0
```

## Where themes live

Custom themes are read from:

```text
~/.config/foto/themes/<name>.kdl
```

The path follows `XDG_CONFIG_HOME`. Print it with:

```bash
foto theme path
```

## Create a theme

Generate a fully populated scaffold from a built-in base:

```bash
foto theme new ocean --base kanagawa
$EDITOR ~/.config/foto/themes/ocean.kdl
```

Use it in `config.kdl`:

```kdl
theme "ocean"
```

or preview it without editing the config:

```bash
foto --theme ocean
```

`foto theme new` refuses to overwrite an existing file unless you pass
`--force`.

## Theme file format

A theme file contains an optional `base` and a `colors` block:

```kdl
// ~/.config/foto/themes/ocean.kdl
base "kanagawa"

colors {
    background "101820ee"
    background-2 "16222eee"
    text "d8e6f2ff"
    accent "66d9efff"
    selection "1d3b4aff"
    selection-text "d8e6f2ff"
    selection-match "a6e3a1ff"
    border "66d9efff"
    prompt "66d9efff"
    input "d8e6f2ff"
    placeholder "5c7180ff"
    match "f5c2e7ff"
    counter "5c7180ff"
    message "d8e6f2ff"
    icon-tile "1a2a35cc"
}
```

Unspecified colors inherit from `base`; without `base`, they inherit from
`tokyo-night`. `base` may name a built-in or another custom theme.

## Color keys

| Key | Used for |
|---|---|
| `background` | surface start color |
| `background-2` | gradient end color |
| `text` | normal entries |
| `prompt` | prompt and caret |
| `input` | typed query |
| `placeholder` | empty-state text |
| `match` | matched characters |
| `selection` | selected row/cell background |
| `selection-text` | selected row text |
| `selection-match` | matched characters on the selected row |
| `border` | window border |
| `counter` | match counter |
| `message` | status/error message |
| `accent` | selection bar, glow, current-wallpaper dot |
| `icon-tile` | icon background tile |

Colors accept 6 hex digits (`rrggbb`) or 8 (`rrggbbaa`), with or without `#`.
The alpha channel controls transparency; `ee` is a good starting point for
backgrounds.

## Testing a theme

```bash
foto --check-config
foto --theme ocean
foto --theme ocean --check-config
foto theme show ocean
```

`foto --check-config` validates the theme file with line/column errors. The
`colors {}` block in the main config overrides the theme, so remove or empty it
while authoring.

## Common mistakes

- Unknown keys are errors: use only the keys in the table above.
- A theme with neither `colors` nor `base` is invalid.
- A `base` cycle is rejected after eight levels.
- Theme names may not contain `/`, `\`, or be empty.
- The main config's `colors {}` block wins over the selected theme.

## Share a theme

1. Create it with `foto theme new`.
2. Test it with `foto --theme <name>`.
3. Add it under `themes/<name>.kdl` in a pull request, or open an issue with the
theme file and a screenshot.

Built-in palettes are expanded through pull requests; custom themes need no
push to use locally. Pushing a theme upstream makes it available to every foto
user.
