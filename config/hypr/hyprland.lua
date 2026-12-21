-- =============================================================================
-- DomlyOS — Hyprland main configuration (Lua)
-- =============================================================================
-- Modular Lua configuration for Hyprland 0.55.2+
-- This file is the main entry point and loads all modules.
--
-- References:
--   ADR-009 — Declarative monorepo layout
--   Phase 2 — Glassmorphic Desktop Shell
-- =============================================================================

-- Detect Lua 5.4+ (Hyprland 0.55+ uses this)
local M = {}

-- =============================================================================
-- Module loading
-- =============================================================================

-- Load bindings module
local bindings_ok, bindings = pcall(require, "config.hypr.bindings")
if not bindings_ok then
    hyprland.log(err, "Failed to load bindings module")
end

-- Load monitors module
local monitors_ok, monitors = pcall(require, "config.hypr.monitors")
if not monitors_ok then
    hyprland.log(err, "Failed to load monitors module")
end

-- Load rules module
local rules_ok, rules = pcall(require, "config.hypr.rules")
if not rules_ok then
    hyprland.log(err, "Failed to load rules module")
end

-- =============================================================================
-- Main Hyprland configuration
-- =============================================================================

-- Load plugins
hl.plugin.load()

-- Define default wallpapers
hl.env("WALLPATH", "/home/domly/.config/wallpapers")
hl.env("WLAPSHOT", "wlupdatebg")
hl.env("HYPRCURSOR_THEME", "Bibata-Modern-Ice")
hl.env("HYPRCURSOR_SIZE", "24")

-- Exported variables
hl.env("GDK_SCALE", "1")
hl.env("QT_AUTO_SCREEN_SCALE_FACTOR", "1")
hl.env("QT_QPA_PLATFORM", "wayland;xcb")
hl.env("QT_WAYLAND_DISABLE_WINDOWDECORATION", "1")
hl.env("QT_QPA_PLATFORMTHEME", "qt5ct")
hl.env("XDG_CURRENT_DESKTOP", "Hyprland")
hl.env("XDG_SESSION_TYPE", "wayland")
hl.env("XDG_SESSION_DESKTOP", "Hyprland")
hl.env("XKB_DEFAULT_LAYOUT", "us")
hl.env("XKB_DEFAULT_VARIANT", "")
hl.env("XKB_DEFAULT_OPTIONS", "")

-- Default value for submap = reset
hl.submap("reset")

-- Main keybinds
hl.bind("SUPER Z", hl.dsp.exec_cmd("killall -SIGCONT rofi"))

-- Keep 1px border around window (for visual impact of over/undersized containers)
hl.config({
    general = {
        gaps_in = 2,
        gaps_out = 4,
        border_size = 2,
        col = {
            active_border = {
                colors = {
                    {0x33ccffee}, -- Active border color (glassmorphic)
                    {0x00aa55ee}
                },
                angle = 45,
            },
            inactive_border = {
                colors = {
                    {0x33ccffee}, -- Inactive border color
                    {0x00aa55ee}
                },
                angle = 45,
            },
        },
        layout = "dwindle",
        resize_border = true,
        resize_corner = 2,
    },
    decoration = {
        rounding = 8, -- Glassmorphic rounded corners
        rounding_power = 2.0,
        active_opacity = 0.95,
        inactive_opacity = 0.85,
        fullscreen_opacity = 1.0,

        -- Adaptive blur with static backdrop caching
        blur = {
            enabled = true,
            size = 6,
            passes = 2, -- Dual-Kawase blur
            new_optimizations = true, -- Static backdrop caching
            ignore_opacity = true, -- Ignore window opacity for blur
            xray = false,
            noise = 0.0112,
            contrast = 0.8916,
            brightness = 0.8172,
            xray = false,

            -- Kawase blur optimizations
            kawase = {
                enabled = true,
                size = 6,
            },
        },

        drop_shadow = true,
        shadow_range = 4,
        shadow_render_power = 3,
        col = {
            shadow = "0x22000000",
            shadow_inactive = "0x22000000",
        },
    },
    animations = {
        enabled = true,

        -- Curves and behavior
        bezier = "linear, 0, 0, 1, 1",

        -- Direction
        animation = {
            windows = true,
            workspaces = true,
            layout = true,
        },

        -- Layers
        animation = {
            fade = true,
            layers = true,
            fadeLayers = true,
        },
    },
    gestures = {
        workspace = {
            swipe = {
                enabled = true,
                fingers = 3, -- 3-finger swipe
                threshold = 50,
            },
        },
    },
    master = {
        new_status = "master",
    },
    misc = {
        disable_hyprland_logo = true,
        disable_splash_rendering = true,
        background_color = 0x111111,
    },
})

-- Load window rules
if rules then
    rules.apply_rules()
end

-- Load keybindings
if bindings then
    bindings.load_bindings()
end

-- Load monitor configuration
if monitors then
    monitors.apply_config()
end

return M