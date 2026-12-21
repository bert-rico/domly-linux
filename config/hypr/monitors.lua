-- =============================================================================
-- DomlyOS — Hyprland monitors configuration (Lua)
-- =============================================================================
-- Monitor configuration for Hyprland 0.55.2+
--
-- References:
--   ADR-009 — Declarative monorepo layout
--   Phase 2 — Glassmorphic Desktop Shell
-- =============================================================================

local M = {}

-- =============================================================================
-- Monitor configuration
-- =============================================================================

-- Default monitor configuration
-- This will be overridden by the user's configuration
local default_config = {
    -- Main monitor (primary display)
    main = {
        enabled = true,
        output = "DP-1",
        mode = "preferred",
        position = "auto",
        scale = "auto",
        transform = "normal",

        -- 3-finger trackpad gesture support
        gestures = {
            workspace = {
                enabled = true,
                fingers = 3,
            },
        },
    },

    -- Secondary monitor
    secondary = {
        enabled = true,
        output = "HDMI-A-1",
        mode = "preferred",
        position = "auto",
        scale = "auto",
        transform = "normal",

        gestures = {
            workspace = {
                enabled = true,
                fingers = 3,
            },
        },
    },
}

-- =============================================================================
-- Monitor configuration application
-- =============================================================================

function M.apply_config()
    -- Apply monitor configuration
    -- This is a placeholder for the actual implementation
    -- The real implementation would use the Hyprland API
end

return M