# Clipboard history with cliphist

foto does not record clipboard history itself. The recommended setup is
`cliphist` plus `wl-clipboard`:

```bash
# Arch
sudo pacman -S cliphist wl-clipboard

# Debian / Ubuntu
sudo apt install cliphist wl-clipboard

# Fedora
sudo dnf install cliphist wl-clipboard
```

## Start the watcher

`cliphist list` stays empty until a watcher is running. Start one per session:

### niri

```kdl
spawn-at-startup "wl-paste" "--watch" "cliphist" "store"
```

### Hyprland (Lua)

```lua
hl.on("hyprland.start", function()
    hl.exec_cmd("pgrep -f '[w]l-paste --watch cliphist store' >/dev/null || wl-paste --watch cliphist store")
end)
```

### sway

```sway
exec_always --no-startup-id wl-paste --watch cliphist store
```

### MangoWC

```ini
exec_once=wl-paste --watch cliphist store
```

### labwc

```sh
# ~/.config/labwc/autostart
wl-paste --watch cliphist store &
```

### Generic

Add `wl-paste --watch cliphist store` to your compositor's autostart.

## Verify

```bash
printf 'clipboard test' | wl-copy
sleep 0.3
cliphist list
```

You should see a line containing `clipboard test`. If it is empty, the watcher
is not running or cannot write to `~/.cache/cliphist/db`.

## foto bind

niri:

```kdl
Mod+D {
    spawn-sh "clip=$(cliphist list | foto --dmenu) && [ -n \"$clip\" ] && printf '%s' \"$clip\" | cliphist decode | wl-copy";
}
```

The selected value is the full `ID<TAB>preview` line. `cliphist decode` reads
that line from stdin, so keep the `printf '%s' "$clip" | cliphist decode` form.

## Troubleshooting

- **`cliphist list` is empty** — start the watcher. Check `pgrep -af 'wl-paste.*cliphist'`.
- **Watcher exits immediately** — run `wl-paste --watch cliphist store` in a
  terminal and read the error. The usual cause is a read-only or missing
  `~/.cache/cliphist` directory.
- **`cliphist decode` prints nothing** — pass the complete `cliphist list` line
  through stdin; do not strip the ID or pass only the preview text.
- **Duplicate watchers** — one watcher per session is enough; multiple copies
  can record the same selection repeatedly.
- **The guard never starts the watcher** — `pgrep -f 'wl-paste ...'` matches its
  own command line. Use the bracket form: `pgrep -f '[w]l-paste ...'`.
- **No clipboard at all** — install `wl-clipboard` and verify `wl-paste` works
  before debugging cliphist.
