-- foto on Hyprland (Lua configuration)
-- ~/.config/hypr/hyprland.lua
--
-- Remove the native daemon block when using wally/swaybg/awww instead.

hl.on("hyprland.start", function()
    hl.exec_cmd("foto wall-daemon")
    hl.exec_cmd("pgrep -f '[w]l-paste --watch cliphist store' >/dev/null || wl-paste --watch cliphist store")
end)

hl.bind("SUPER + D", hl.dsp.exec_cmd("foto"))
hl.bind("SUPER + SHIFT + W", hl.dsp.exec_cmd("foto wallpaper"))
hl.bind("SUPER + CTRL + W", hl.dsp.exec_cmd("foto wallpaper next"))
hl.bind("SUPER + CTRL + R", hl.dsp.exec_cmd("foto wallpaper random"))

-- Optional blur for the launcher. The foto-wall rule is only needed for the
-- native wallpaper daemon.
hl.layer_rule({
    name = "foto-blur",
    match = { namespace = "^foto$" },
    blur = true,
})

hl.layer_rule({
    name = "foto-wall",
    match = { namespace = "^foto-wall$" },
    blur = false,
})
