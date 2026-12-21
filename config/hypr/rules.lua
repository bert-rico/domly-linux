-- =============================================================================
-- DomlyOS — Hyprland window rules (Lua)
-- =============================================================================
-- Window rules for Hyprland 0.55.2+
--
-- References:
--   ADR-009 — Declarative monorepo layout
--   Phase 2 — Glassmorphic Desktop Shell
-- =============================================================================

local M = {}

-- =============================================================================
-- Window rules
-- =============================================================================

-- Default window rules
-- This will be overridden by the user's configuration
local default_rules = {
    -- Floating windows (dialogs, popups, etc.)
    floating = {
        -- All dialogs
        class = "^xdg-desktop-menu$",
        title = "^File Upload|Save As|Open File$",

        -- Special cases
        class = "^Pavucontrol$",
        class = "^blueman-manager$",

        -- Modals
        title = "^Authentication|Authorization|Permission$",

        -- Utility windows
        class = "^pavucontrol$",
        class = "^nmtui$",
        class = "^rsync$",
    },

    -- Fullscreen windows (video, games, etc.)
    fullscreen = {
        -- Video players
        class = "^mpv$",
        class = "^vlc$",
        class = "^firefox$|Moz.*",

        -- Games
        title = "^.*: LoL$",
        title = "^.*: Dota 2$",
        title = "^.*: CS:GO$",
    },

    -- Picture-in-picture
    pip = {
        title = "^.*: Firefox.*Picture-in-Picture$",
        title = "^.*: Chrome.*Picture-in-Picture$",
        title = "^.*: Edge.*Picture-in-Picture$",
        title = "^.*: Safari.*Picture-in-Picture$",
        title = "^.*: Zoom.*meeting$",
        title = "^.*: Teams.*call$",
        title = "^.*: Webex.*call$",
        title = "^.*: Google.*Meet",
    },

    -- Input method editor
    ime = {
        title = "^.*: fcitx$",
        title = "^.*: ibus$",
        title = "^.*: m17n$",
        title = "^.*: uim$",
        title = "^.*: Rime$",
        title = "^.*: Sogou$",
        title = "^.*: Baidu$",
        title = "^.*: Tencent$",
    },

    -- Terminal windows
    terminal = {
        class = "^foot$|^Alacritty$|^kitty$",
        title = "^.*: Bash$",
        title = "^.*: Zsh$",
        title = "^.*: Fish$",
        title = "^.*: sh$",
        title = "^.*: zsh$",
        title = "^.*: vim$",
        title = "^.*: nano$",
        title = "^.*: emacs$",
        title = "^.*: vi$",
        title = "^.*: awk$",
        title = "^.*: sed$",
        title = "^.*: grep$",
        title = "^.*: tail$",
        title = "^.*: head$",
        title = "^.*: less$",
        title = "^.*: more$",
        title = "^.*: cd$",
        title = "^.*: ls$",
        title = "^.*: pwd$",
        title = "^.*: mkdir$",
        title = "^.*: rmdir$",
        title = "^.*: touch$",
        title = "^.*: rm$",
        title = "^.*: cp$",
        title = "^.*: mv$",
        title = "^.*: find$",
        title = "^.*: locate$",
        title = "^.*: grep$",
        title = "^.*: egrep$",
        title = "^.*: fgrep$",
        title = "^.*: sh$",
        title = "^.*: zsh$",
        title = "^.*: fish$",
        title = "^.*: bash$",
        title = "^.*: dash$",
        title = "^.*: ksh$",
        title = "^.*: csh$",
        title = "^.*: tcsh$",
        title = "^.*: ssh$",
        title = "^.*: telnet$",
        title = "^.*: nc$",
        title = "^.*: ncat$",
        title = "^.*: netcat$",
        title = "^.*: socat$",
        title = "^.*: screen$",
        title = "^.*: tmux$",
        title = "^.*: zellij$",
    },

    -- Browser windows
    browser = {
        class = "^firefox$|^Navigator$|^google-chrome$|^chromium$|^brave$|^opera$|^vivaldi$|^midori$|^konqueror$|^dwb$|^luakit$|^qutebrowser$",
        title = "^.*: Mozilla Firefox$",
        title = "^.*: Google Chrome$",
        title = "^.*: Chromium$",
        title = "^.*: Brave$",
        title = "^.*: Opera$",
        title = "^.*: Vivaldi$",
        title = "^.*: Midori$",
        title = "^.*: Konqueror$",
        title = "^.*: DWB$",
        title = "^.*: Luakit$",
        title = "^.*: qutebrowser$",
        title = "^.*: Firefox [Direct]$",
        title = "^.*: Librefox$",
        title = "^.*: LibreWolf$",
        title = "^.*: Webex$|Meet$",
        title = "^.*: Zoom$|Teams$",
    },

    -- File explorer windows
    file_explorer = {
        class = "^nautilus$|^thunar$|^dolphin$|^nemo$|^pcmanfm$|^spacefm$|^ Caja$",
        title = "^.*: Files$",
        title = "^.*: File Manager$",
        title = "^.*: File Browser$",
        title = "^.*: Visual Studio Code$",
        title = "^.*: vlc$",
        title = "^.*: Cursor$",
        title = "^.*: Sublime Text$",
        title = "^.*: Gedit$",
        title = "^.*: KDE file dialogs$",
    },

    -- Image viewer windows
    image_viewer = {
        class = "^eog$|^gimp$|^feh$|^view$|^xsel$|^xdotool$",
        title = "^.*: ImageView$",
        title = "^.*: XeeSee$",
        title = "^.*: Geeqie$",
        title = "^.*: gThumb$",
        title = "^.*: XnView$",
        title = "^.*: Gimp$",
        title = "^.*: ImageMagick$",
        title = "^.*: Inkscape$",
    },

    -- Messaging windows
    messaging = {
        class = "^thunderbird$|^mail$|^evolution$|^geary$|^kmail$|^knode$|^slrn$|^tin$|^neomuttrc$",
        title = "^.*: Mozilla Thunderbird$",
        title = "^.*: Mozilla Firefox — Mail$",
        title = "^.*: Mail$",
        title = "^.*: Evolution$",
        title = "^.*: Geary$",
        title = "^.*: KMail$",
        title = "^.*: KNode$",
        title = "^.*: slrn$",
        title = "^.*: tin$",
        title = "^.*: neomuttrc$",
        title = "^.*: NeoMutt$",
        title = "^.*: muttrc$",
        title = "^.*: Roco$",
        title = "^.*: Camelot$",
        title = "^.*: lotr$",
        title = "^.*: n00b$",
        title = "^.*: Mutt$",
        title = "^.*: Heft$",
        title = "^.*: Hann$",
        title = "^.*: Neomutt$",
        title = "^.*: Nylacs$",
        title = "^.*: Roco$",
        title = "^.*: Alpine$",
        title = "^.*: Icedove$",
        title = "^.*: Balsa$",
        title = "^.*: Sylpheed$",
        title = "^.*: KNode$",
        title = "^.*: Mozilla Thunderbird$",
        title = "^.*: Geary$",
        title = "^.*: KMail$",
    },

    -- Web apps
    web_apps = {
        class = "^notion$",
        class = "^slack$",
        class = "^discord$",
        class = "^telegram$",
        class = "^whatsapp$",
        class = "^signal$",
        class = "^mastodon$",
    },
}

-- =============================================================================
-- Rules configuration application
-- =============================================================================

function M.apply_rules()
    -- Apply window rules
    -- This is a placeholder for the actual implementation
    -- The real implementation would use the Hyprland API
end

return M