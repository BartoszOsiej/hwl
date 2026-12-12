-- HWL OS — Hyprland 0.57+ (konfiguracja w Lua; hyprland.conf nie jest juz czytany)
-- Paleta: tlo #0c0e12, powierzchnia #14171d, akcent #00aaff

local mainMod  = "SUPER"
local terminal = "foot"
local menu     = "wofi --show drun --prompt Szukaj"
local files    = "foot -e yazi"
local settings = "hwl-settings"
local keys     = "foot -a hwl-keys -e hwl-keys"

hl.monitor({ output = "", mode = "preferred", position = "auto", scale = "auto" })

hl.env("XCURSOR_THEME", "breeze_cursors")
hl.env("XCURSOR_SIZE", "24")
hl.env("HYPRCURSOR_SIZE", "24")
hl.env("QT_QPA_PLATFORMTHEME", "qt6ct")
hl.env("QT_QPA_PLATFORM", "wayland;xcb")
hl.env("QT_WAYLAND_DISABLE_WINDOWDECORATION", "1")
hl.env("GDK_BACKEND", "wayland,x11")
hl.env("GTK_THEME", "Adwaita:dark")
hl.env("MOZ_ENABLE_WAYLAND", "1")
hl.env("ELECTRON_OZONE_PLATFORM_HINT", "auto")

hl.on("hyprland.start", function()
  -- kazda komenda z guardem: zdarzenie start potrafi przyjsc dwa razy i wtedy
  -- waybar/hyprpaper startowaly po dwa razy (dwa paski na zrzucie z VM)
  local once = function(process, command)
    return "pgrep -x " .. process .. " >/dev/null 2>&1 || " .. command
  end
  hl.exec_cmd("dbus-update-activation-environment --systemd --all")
  hl.exec_cmd("systemctl --user import-environment WAYLAND_DISPLAY XDG_CURRENT_DESKTOP")
  -- waybar/hyprpaper/hypridle/mako maja wlasne user service'y z pakietow
  -- (waybar.service, hyprpaper.service, hypridle.service, mako.service), ktore
  -- startuja razem z sesja. Dodatkowy start z Lua dawal dwie instancje kazdego
  -- (w VM: dwa paski waybar, pid 393/437) — guard pgrep tego nie lapie, bo
  -- obie pary startuja w tym samym momencie. Tutaj startujemy tylko to,
  -- czego nie ma jako usluga systemd.
  hl.exec_cmd(once("wl-clip-persist", "wl-clip-persist --clipboard both"))
  hl.exec_cmd("pgrep -f 'wl-paste --type text' >/dev/null 2>&1 || wl-paste --type text --watch cliphist store")
  hl.exec_cmd("pgrep -f 'wl-paste --type image' >/dev/null 2>&1 || wl-paste --type image --watch cliphist store")
  hl.exec_cmd("pgrep -f polkit-gnome-authentication-agent-1 >/dev/null 2>&1 || /usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1")
end)

hl.config({
  general = {
    gaps_in = 6, gaps_out = 14, border_size = 2,
    -- jedna ramka, jeden akcent; nieaktywne okna prawie znikaja (blueprint)
    col = { active_border = "rgba(00aaffee)", inactive_border = "rgba(2a2f3a88)" },
    resize_on_border = true, allow_tearing = false, layout = "dwindle",
  },
  decoration = {
    rounding = 6, active_opacity = 1.0, inactive_opacity = 0.97, fullscreen_opacity = 1.0,
    blur = { enabled = true, size = 6, passes = 3, new_optimizations = true, xray = true,
             noise = 0.03, contrast = 0.95, brightness = 0.85, vibrancy = 0.15 },
    shadow = { enabled = true, range = 20, render_power = 3, color = "rgba(00000066)" },
  },
  animations = { enabled = true },
  dwindle = { preserve_split = true, smart_split = false },
  master = { new_status = "master", mfact = 0.55 },
  input = {
    kb_layout = "pl", kb_options = "compose:ralt", follow_mouse = 1, sensitivity = 0,
    repeat_rate = 40, repeat_delay = 300,
    touchpad = { natural_scroll = true, tap_to_click = true, disable_while_typing = true, scroll_factor = 0.9 },
  },
  misc = { force_default_wallpaper = 0, disable_hyprland_logo = true, disable_splash_rendering = true,
           vrr = 0, mouse_move_enables_dpms = true, key_press_enables_dpms = true },
  xwayland = { force_zero_scaling = true },
})

hl.curve("hwl",    { type = "bezier", points = { {0.05, 0.9}, {0.1, 1.0} } })
hl.curve("hwlOut", { type = "bezier", points = { {0.16, 1.0}, {0.3, 1.0} } })

hl.animation({ leaf = "windows",    enabled = true, speed = 5, bezier = "hwlOut" })
hl.animation({ leaf = "windowsIn",  enabled = true, speed = 5, bezier = "hwlOut" })
hl.animation({ leaf = "windowsOut", enabled = true, speed = 4, bezier = "hwl", style = "popin 85%" })
hl.animation({ leaf = "windowsMove",enabled = true, speed = 4, bezier = "hwlOut" })
hl.animation({ leaf = "fade",       enabled = true, speed = 5, bezier = "hwl" })
hl.animation({ leaf = "fadeIn",     enabled = true, speed = 4, bezier = "hwl" })
hl.animation({ leaf = "fadeOut",    enabled = true, speed = 4, bezier = "hwl" })
hl.animation({ leaf = "workspaces", enabled = true, speed = 5, bezier = "hwlOut", style = "slide" })
hl.animation({ leaf = "layers",     enabled = true, speed = 3, bezier = "hwl" })
hl.animation({ leaf = "border",     enabled = true, speed = 10, bezier = "hwl" })

hl.layer_rule({ name = "waybar-blur", match = { namespace = "waybar" }, blur = true, ignore_alpha = 0.5 })
hl.layer_rule({ name = "wofi-blur",   match = { namespace = "wofi" },   blur = true, ignore_alpha = 0.4 })

hl.bind(mainMod .. " + Return", hl.dsp.exec_cmd(terminal))
hl.bind(mainMod .. " + Q", hl.dsp.window.close())
hl.bind(mainMod .. " + SHIFT + M", hl.dsp.exit())
hl.bind(mainMod .. " + D", hl.dsp.exec_cmd(menu))
hl.bind(mainMod .. " + comma", hl.dsp.exec_cmd(settings))
hl.bind(mainMod .. " + slash", hl.dsp.exec_cmd(keys))
hl.bind(mainMod .. " + E", hl.dsp.exec_cmd(files))
hl.bind(mainMod .. " + F", hl.dsp.window.fullscreen({ mode = "fullscreen" }))
hl.bind(mainMod .. " + SHIFT + F", hl.dsp.window.fullscreen({ mode = "maximized" }))
hl.bind(mainMod .. " + V", hl.dsp.window.float({ action = "toggle" }))
hl.bind(mainMod .. " + L", hl.dsp.exec_cmd("hyprlock"))
hl.bind(mainMod .. " + P", hl.dsp.window.pseudo())
hl.bind(mainMod .. " + J", hl.dsp.layout("togglesplit"))

hl.bind(mainMod .. " + left",  hl.dsp.focus({ direction = "left" }))
hl.bind(mainMod .. " + right", hl.dsp.focus({ direction = "right" }))
hl.bind(mainMod .. " + up",    hl.dsp.focus({ direction = "up" }))
hl.bind(mainMod .. " + down",  hl.dsp.focus({ direction = "down" }))
hl.bind(mainMod .. " + SHIFT + left",  hl.dsp.window.move({ direction = "left" }))
hl.bind(mainMod .. " + SHIFT + right", hl.dsp.window.move({ direction = "right" }))
hl.bind(mainMod .. " + SHIFT + up",    hl.dsp.window.move({ direction = "up" }))
hl.bind(mainMod .. " + SHIFT + down",  hl.dsp.window.move({ direction = "down" }))

for i = 1, 5 do
  hl.bind(mainMod .. " + " .. i, hl.dsp.focus({ workspace = i }))
  hl.bind(mainMod .. " + SHIFT + " .. i, hl.dsp.window.move({ workspace = i }))
end
hl.bind(mainMod .. " + Tab", hl.dsp.focus({ workspace = "e+1" }))
hl.bind(mainMod .. " + SHIFT + Tab", hl.dsp.focus({ workspace = "e-1" }))
hl.bind(mainMod .. " + mouse_down", hl.dsp.focus({ workspace = "e+1" }))
hl.bind(mainMod .. " + mouse_up", hl.dsp.focus({ workspace = "e-1" }))

hl.bind("XF86AudioRaiseVolume", hl.dsp.exec_cmd("wpctl set-volume -l 1.0 @DEFAULT_AUDIO_SINK@ 5%+"), { locked = true, repeating = true })
hl.bind("XF86AudioLowerVolume", hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-"), { locked = true, repeating = true })
hl.bind("XF86AudioMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"), { locked = true })
hl.bind("XF86AudioMicMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle"), { locked = true })
hl.bind("XF86AudioPlay", hl.dsp.exec_cmd("playerctl play-pause"), { locked = true })
hl.bind("XF86AudioNext", hl.dsp.exec_cmd("playerctl next"), { locked = true })
hl.bind("XF86AudioPrev", hl.dsp.exec_cmd("playerctl previous"), { locked = true })
hl.bind("XF86MonBrightnessUp", hl.dsp.exec_cmd("brightnessctl set 5%+"), { locked = true, repeating = true })
hl.bind("XF86MonBrightnessDown", hl.dsp.exec_cmd("brightnessctl set 5%-"), { locked = true, repeating = true })
hl.bind("XF86AudioMedia", hl.dsp.exec_cmd(menu), { locked = true })

hl.bind(mainMod .. " + S", hl.dsp.exec_cmd('grim -g "$(slurp -d)" - | wl-copy'))
hl.bind(mainMod .. " + SHIFT + S", hl.dsp.exec_cmd("grim - | wl-copy"))
hl.bind(mainMod .. " + C", hl.dsp.exec_cmd("cliphist list | wofi --dmenu --prompt Schowek | cliphist decode | wl-copy"))

hl.bind(mainMod .. " + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind(mainMod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })

hl.window_rule({ name = "float-pavucontrol", match = { float = true, class = "^(pavucontrol)$" }, size = "900 620", center = true })
