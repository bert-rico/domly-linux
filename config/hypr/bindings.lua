-- =============================================================================
-- DomlyOS — Hyprland keybindings (Lua)
-- =============================================================================
-- Omarchy-class keyboard velocity bindings for Hyprland 0.55.2+
--
-- References:
--   ADR-009 — Declarative monorepo layout
--   Phase 2 — Glassmorphic Desktop Shell
-- =============================================================================

local M = {}

-- =============================================================================
-- Keybinding configuration
-- =============================================================================

-- Load main config
local main = require("config.hypr.hyprland")

function M.load_bindings()
    -- Super keybinds
    hl.bind("SUPER B", hl.dsp.exec_cmd("browser"))
    hl.bind("SUPER RETURN", hl.dsp.exec_cmd("foot"))

    -- Toggle floating/tiling
    hl.bind("SUPER SHIFT F", hl.dsp.layout("toggle"))

    -- Window management
    hl.bind("SUPER Q", hl.dsp.exec_cmd("killactive"))
    hl.bind("SUPER V", hl.dsp.window("togglefloating"))
    hl.bind("SUPER F", hl.dsp.window("fakefullscreen"))
    hl.bind("SUPER SHIFT F", hl.dsp.window("fakefullscreen"))

    -- Layout and positioning
    hl.bind("SUPER SHIFT SPACE", hl.dsp.layout("toggle"))

    -- Move focus with Super + arrow keys
    hl.bind("SUPER left", hl.dsp.focus({ x = -1 }))
    hl.bind("SUPER right", hl.dsp.focus({ x = 1 }))
    hl.bind("SUPER up", hl.dsp.focus({ x = -1 }))
    hl.bind("SUPER down", hl.dsp.focus({ x = 1 }))

    -- Move windows with SHIFT + Super + arrow keys
    hl.bind("SUPER SHIFT left", hl.dsp.exec_cmd("movewindow -x 1"))
    hl.bind("SUPER SHIFT right", hl.dsp.exec_cmd("movewindow +x 1"))
    hl.bind("SUPER SHIFT up", hl.dsp.exec_cmd("movewindow -y 1"))
    hl.bind("SUPER SHIFT down", hl.dsp.exec_cmd("movewindow +y 1"))

    -- Window switching
    hl.bind("SUPER TAB", hl.dsp.focus({ last = true }))

    -- Workspace switching
    hl.bind("SUPER 1", hl.dsp.workspace(1))
    hl.bind("SUPER 2", hl.dsp.workspace(2))
    hl.bind("SUPER 3", hl.dsp.workspace(3))
    hl.bind("SUPER 4", hl.dsp.workspace(4))
    hl.bind("SUPER 5", hl.dsp.workspace(5))
    hl.bind("SUPER 6", hl.dsp.workspace(6))
    hl.bind("SUPER 7", hl.dsp.workspace(7))
    hl.bind("SUPER 8", hl.dsp.workspace(8))
    hl.bind("SUPER 9", hl.dsp.workspace(9))
    hl.bind("SUPER 0", hl.dsp.workspace(10))

    -- Move windows between workspaces
    hl.bind("SUPER SHIFT 1", hl.dsp.exec_cmd("movetoworkspace 1"))
    hl.bind("SUPER SHIFT 2", hl.dsp.exec_cmd("movetoworkspace 2"))
    hl.bind("SUPER SHIFT 3", hl.dsp.exec_cmd("movetoworkspace 3"))
    hl.bind("SUPER SHIFT 4", hl.dsp.exec_cmd("movetoworkspace 4"))
    hl.bind("SUPER SHIFT 5", hl.dsp.exec_cmd("movetoworkspace 5"))
    hl.bind("SUPER SHIFT 6", hl.dsp.exec_cmd("movetoworkspace 6"))
    hl.bind("SUPER SHIFT 7", hl.dsp.exec_cmd("movetoworkspace 7"))
    hl.bind("SUPER SHIFT 8", hl.dsp.exec_cmd("movetoworkspace 8"))
    hl.bind("SUPER SHIFT 9", hl.dsp.exec_cmd("movetoworkspace 9"))
    hl.bind("SUPER SHIFT 0", hl.dsp.exec_cmd("movetoworkspace 10"))

    -- Special workspace
    hl.bind("SUPER SHIFT S", hl.dsp.exec_cmd("movetoworkspace special"))
    hl.bind("SUPER S", hl.dsp.workspace("toggle", "special"))

    -- Volume controls
    hl.bind("XF86AudioRaiseVolume", hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%+"), { repeating = true })
    hl.bind("XF86AudioLowerVolume", hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-"), { repeating = true })
    hl.bind("XF86AudioMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"), { repeating = true })

    -- Media controls
    hl.bind("XF86AudioPlay", hl.dsp.exec_cmd("playerctl play-pause"))
    hl.bind("XF86AudioNext", hl.dsp.exec_cmd("playerctl next"))
    hl.bind("XF86AudioPrev", hl.dsp.exec_cmd("playerctl previous"))
    hl.bind("XF86AudioStop", hl.dsp.exec_cmd("playerctl stop"))

    -- Brightness controls
    hl.bind("XF86MonBrightnessUp", hl.dsp.exec_cmd("brightnessctl set +5%"))
    hl.bind("XF86MonBrightnessDown", hl.dsp.exec_cmd("brightnessctl set 5%-"))

    -- Screenshot
    hl.bind("SUPER SHIFT S", hl.dsp.exec_cmd("hyprshot -m output -o ~/Pictures"))
    hl.bind("SUPER SHIFT P", hl.dsp.exec_cmd("hyprshot -m screen -o ~/Pictures"))

    -- Quick launch
    hl.bind("SUPER SPACE", hl.dsp.exec_cmd("rofi -show drun"))

    -- Lock screen
    hl.bind("SUPER X", hl.dsp.exec_cmd("hyprlock"))

    -- Power menu
    hl.bind("SUPER SHIFT P", hl.dsp.exec_cmd("wlogout"))

    -- Toggle special workspace
    hl.bind("SUPER S", hl.dsp.workspace("toggle", "special"))

    -- Resize window
    hl.bind("ALT left", hl.dsp.layout("move 1 -1"))
    hl.bind("ALT right", hl.dsp.layout("move 1 1"))
    hl.bind("ALT up", hl.dsp.layout("move 1 -1"))
    hl.bind("ALT down", hl.dsp.layout("move 1 1"))
end

return M