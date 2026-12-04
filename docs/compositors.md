# Using foto on other Wayland compositors

foto needs a compositor that implements `zwlr_layer_shell_v1`. It was developed
and tested on niri; the examples below cover the common compositors. The launcher
itself is compositor-independent: the only differences are the autostart file,
the key-binding syntax and optional blur rules.

## Common requirements

- A Wayland session with `wlr-layer-shell` (niri, sway, Hyprland, river, labwc,
  Wayfire and most wlroots-based compositors).
- `libxkbcommon` installed.
- `foto` on `PATH` (`foto doctor` should pass).
- For wallpapers, either `wally`/`swaybg`/`awww` or `backend "native"` with
  `foto wall-daemon` at login.

Install and verify:

```bash
./contrib/install.sh
foto doctor
foto --version
```

## niri

`~/.config/niri/config.kdl`:

```kdl
spawn-at-startup "wl-paste" "--watch" "cliphist" "store"
spawn-at-startup "foto" "wall-daemon"   // only for the native backend

binds {
    Mod+A { spawn "foto"; }
    Mod+Alt+W { spawn "foto" "wallpaper"; }
    Mod+Shift+W { spawn "foto" "wallpaper" "next"; }
    Mod+Alt+R { spawn "foto" "wallpaper" "random"; }
}

layer-rule {
    match namespace="foto"
    background-effect { blur true }
    geometry-corner-radius 12
}

layer-rule {
    match namespace="foto-wall"
    place-within-backdrop true
}
```

The native wallpaper daemon is optional. If you use wally, do not start it and
keep `backend "wally"` in the config.

## sway

A ready-to-copy file is [`contrib/sway.conf`](../contrib/sway.conf).

`~/.config/sway/config`:

```sway
exec_always --no-startup-id wl-paste --watch cliphist store
exec_always --no-startup-id foto wall-daemon   // only for the native backend

bindsym $mod+d exec --no-startup-id foto
bindsym $mod+Shift+w exec --no-startup-id foto wallpaper
bindsym $mod+Control+w exec --no-startup-id foto wallpaper next
bindsym $mod+Control+r exec --no-startup-id foto wallpaper random
```

sway does not blur layer-shell surfaces on its own; skip the niri `layer-rule`
blocks. If you use wally, start it with your normal wallpaper autostart instead
of the native daemon.

## Hyprland

Hyprland's current configuration API is Lua. A ready-to-copy file is
[`contrib/hyprland.lua`](../contrib/hyprland.lua).

`~/.config/hypr/hyprland.lua`:

```lua
hl.on("hyprland.start", function()
    hl.exec_cmd("wl-paste --watch cliphist store")
    hl.exec_cmd("foto wall-daemon")   -- only for the native backend
end)

hl.bind("SUPER + D", hl.dsp.exec_cmd("foto"))
hl.bind("SUPER + SHIFT + W", hl.dsp.exec_cmd("foto wallpaper"))
hl.bind("SUPER + CTRL + W", hl.dsp.exec_cmd("foto wallpaper next"))

hl.layer_rule({
    name = "foto-blur",
    match = { namespace = "^foto$" },
    blur = true,
})
```

Hyprland uses `hl.layer_rule` for layer-shell effects. The `foto-wall` layer
rule is only needed for the native wallpaper daemon; set `blur = false` for it
or omit it.

## river

`~/.config/river/init`:

```sh
riverctl spawn foto
riverctl map normal Super D spawn foto
riverctl map normal Super+Shift W spawn 'foto wallpaper'
```

For the native daemon, add:

```sh
riverctl spawn foto wall-daemon
```

## labwc

`~/.config/labwc/autostart`:

```sh
wl-paste --watch cliphist store &
foto wall-daemon &
```

`~/.config/labwc/rc.xml` (inside `<keyboard>`):

```xml
<keybind key="W-d">
  <action name="Execute"><command>foto</command></action>
</keybind>
<keybind key="W-S-w">
  <action name="Execute"><command>foto wallpaper</command></action>
</keybind>
```

labwc supports layer-shell; no extra rule is needed.

## MangoWC

MangoWC reads `~/.config/mango/config.conf` and supports `exec_once` plus
`spawn` bindings. A ready-to-copy file is [`contrib/mango.conf`](../contrib/mango.conf).

```ini
exec_once=wl-paste --watch cliphist store
exec_once=foto wall-daemon

bind=SUPER,d,spawn,foto
bind=SUPER+SHIFT,w,spawn,foto wallpaper
bind=SUPER+CTRL,w,spawn,foto wallpaper next
```

Validate the configuration without restarting:

```bash
mango -c ~/.config/mango/config.conf -p
```

MangoWC supports layer-shell surfaces; the launcher and native wallpaper
daemon do not need extra layer rules.

## Wayfire

`~/.config/wayfire.ini`:

```ini
[autostart]
foto = foto

[command]
binding = <super> KEY_D
command = foto
```

For wallpapers, use the same wally/native setup. Check your Wayfire version's
binding syntax if the above key does not fire.

## Other compositors

Any compositor implementing `zwlr_layer_shell_v1` should work. Add `foto` to the
compositor's autostart/launcher binding and run `foto doctor`. GNOME/Mutter does
not implement wlr-layer-shell, so foto will refuse to start there; use a
compatible session.

## dmenu recipes

The launcher and dmenu mode do not depend on the compositor:

```bash
# clipboard history (requires cliphist + wl-clipboard)
# start this once per session, or cliphist list stays empty:
#   wl-paste --watch cliphist store
clip=$(cliphist list | foto --dmenu) && [ -n "$clip" ] && printf '%s' "$clip" | cliphist decode | wl-copy

# tab-separated fields
printf 'firefox\tFirefox\n' | foto --dmenu0 --with-nth 2 --accept-nth 1
```

## Troubleshooting

- `foto: no wlr-layer-shell` — the compositor/session does not implement the
  protocol; log into a supported Wayland session.
- Window is invisible — run `foto doctor`; check `WAYLAND_DISPLAY`.
- Launcher is not on the expected monitor — use `--output NAME` or press
  `Alt+O` in the wallpaper picker.
- Wallpaper apply fails — run `foto doctor`; install wally or switch to
  `backend "native"`.
- Blur/rounded corners do not apply — those are compositor-specific rules; see
  the niri/Hyprland snippets above.
