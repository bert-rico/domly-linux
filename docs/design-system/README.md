# Domly

Domly (Domly Linux) is a local-first Debian 13 workstation for data engineering, data science and agentic development. The name joins **Dom**inik and **Ly**lah, and the brand does too: the cool cyan and blue side of the mark is Dom, the warm orange and coral side is Lylah. Every screen should feel like both of them are in it: precise and calm on one side, warm and alive on the other.

This system covers the desktop shell (Hyprland plus one Quickshell process: top bar, Compute Pill, dock, Super+Space launcher, notifications, OSDs, lock screen, polkit dialog), the Space-bar Quick Look for columnar data, first boot, and the declarative theme files that `osctl theme apply` compiles for Quickshell, Hyprland, Foot or Ghostty, Neovim, Harlequin, btop and Chromium (REQ-UI-04).

Tagline: **Data and on-device models, locally yours.**

## Principles

1. **Local and yours.** Nothing in the UI implies a cloud. Models, data and secrets live on this machine, and the interface says so plainly: "Loaded locally", never "Connected".
2. **Glass that earns its keep.** Frosted glass is the signature, but it is a power budget, not decoration. Glass runs on AC with static backdrop caching; on battery, power-saver or a software-rendered VM, the shell switches to the Matte theme automatically (REQ-UI-03). Design every surface so it reads in Matte first.
3. **Keyboard first, mouse welcome.** Omarchy speed with macOS familiarity. Every action has a shortcut shown as a keycap chip; nothing requires a trackpad gesture.
4. **Show the data.** Data files are first-class objects. Schema, row counts and nulls are one keypress away, set in mono, aligned, never truncated without a tooltip.
5. **Ask before you change anything.** Any system mutation or PII sampling goes through the polkit dialog with a readable diff. The UI never hides what it is about to do.

## Themes

Three color themes ship in `tokens.json`. Glass is first and the default.

| Theme | When | Surfaces |
| --- | --- | --- |
| Glass | AC power, hardware GPU | `surface-1` is 82% navy over a blurred backdrop (`blur-panel`, `blur-overlay`), with a `specular` top edge |
| Matte | Battery, power-saver, llvmpipe or virtio without virgl. Also a user choice | Opaque `surface-1`, no blur, flat `specular` line, higher-contrast `border` |
| Light | User choice for daytime | 90% white glass on a light ground |

Switching is a token swap only. Components never branch on the theme; they read the same variables.

**Wallpaper rule.** Glass panel contrast is verified against a backdrop of mid-gray (`#808080`) or darker for Glass, and mid-gray or lighter for Light. `osctl theme apply` should reject a wallpaper whose average luminance under the bar, dock and launcher regions falls outside that range, or force Matte.

## Color

**Brand** colors are sampled from the lockup and do not change between themes.

- `dom-300` `#20c7ea`, `dom-400` `#54a4d2`, `dom-500` `#4e82cb`: Dominik's side.
- `lylah-300` `#fa904e`, `lylah-400` `#fa6653`, `lylah-500` `#fa4d52`: Lylah's side.

**Roles** are what components use. Reach for a role before a brand color.

- Ground and surfaces: `ground`, `surface-1` (panels), `surface-2` (rows inside panels), `surface-3` (hover, meter tracks), `surface-sunken` (search wells, code), `scrim`.
- Edges: `border` (hairline), `border-strong` (controls, 3:1), `specular` (glass top highlight).
- Text: `ink`, `ink-muted`, `ink-subtle`. All three hold 4.5:1 on `surface-1` and its hover state in every theme under the wallpaper rule.
- Interaction: `accent` with `on-accent`, `accent-hover`, `accent-ink` for text, `focus-ring`.
- AI: `warm` marks anything about the local model: the loaded model badge, inference activity, Evict AI VRAM. Cyan means "you", orange means "the model". Never swap them.
- Status: `status-ok`, `status-warn`, `status-danger`. Always pair with an icon or word; never color alone.
- Meters: `meter-ram` (cyan) and `meter-vram` (orange) differ in lightness as well as hue, so they read apart without color vision.
- Data types for Quick Look: `dtype-int`, `dtype-float`, `dtype-string`, `dtype-time`, `dtype-bool`, `dtype-nested`, always shown with the type name in text.

**The brand gradient** runs `dom-300` to `lylah-400` left to right, as in the "OS" of the wordmark. Use it in exactly three places: the wordmark, the lock screen clock underline, and the first-boot progress bar. Never on buttons, panels or backgrounds.

## Typography

Inter for everything, JetBrains Mono for code, data and numbers that align. Both ship as variable woff2 files in `fonts/` and should be installed system-wide in the image so terminals and Qt pick them up.

- `display` 56/60 800 for the lock screen clock and first-boot hero.
- `title-lg`, `title` for wizard steps, dialogs and Quick Look file names.
- `body` 14/20 is the default; `body-sm` 13/18 is the top bar.
- `label` 12/16 for meters and chips.
- `mono`, `mono-sm` for terminals, Harlequin, schema types, byte sizes and model names.

Use sentence case everywhere. No tracked uppercase labels, no eyebrows above headings, no decorative rules under headings. The uppercase tracked tagline in the lockup is part of the logo artwork only. Use tabular figures (`font-variant-numeric: tabular-nums`) for any number that updates live.

## Space, radius, elevation

A 4px grid: `space-1` 4 through `space-8` 64. The bar and dock float `space-4` (16px) from the screen edge. Panels pad `space-4`; dialogs and the launcher pad `space-5`.

Radius grows with the size of the surface: `radius-xs` chips, `radius-sm` buttons and rows, `radius-md` cards and Hyprland windows (`rounding = 14`), `radius-lg` floating panels, `radius-xl` the dock, `radius-pill` the bar, Compute Pill and toggles.

Two shadows: `shadow-panel` for docked chrome, `shadow-overlay` for anything floating over windows. Blur radii are `blur-chip` 12, `blur-panel` 24, `blur-overlay` 40, and all read as 0 in Matte.

## Motion

Durations: 120ms for hover and press, 200ms for panels opening, 280ms for workspace and launcher transitions. Easing: `cubic-bezier(0.2, 0.8, 0.2, 1)` to enter, `cubic-bezier(0.4, 0, 1, 1)` to leave. Panels scale from 0.98 and fade; nothing bounces. When reduced motion is on, every transition becomes an instant cross-fade. On battery, also drop the launcher scale.

## Voice and content

Domly talks like a calm senior engineer sitting next to you.

- Plain, exact, short. "Evict AI VRAM", not "Free up some memory".
- Name the thing: file names, model names and byte sizes in mono, exactly as they are on disk.
- Say what happened and what to do next: "Query used 14.2 GB and was stopped to keep the desktop responsive. Raise the limit in Settings, Data."
- Never blame, never cheer. No exclamation marks in system text.
- No em dashes or en dashes. Use periods, colons, commas or semicolons.
- Security prompts state the action, the target and the exact change, then ask.

Examples:

| Do | Don't |
| --- | --- |
| Qwen3 8B loaded locally, 5.1 GB VRAM | Your AI is ready! |
| Theme applied to 7 apps. Neovim reloads on next start. | Success! |
| os-mcp-server wants to change /etc/hypr/rules.lua | An app needs your permission |

## Iconography

Line icons at 16px and 20px on a 24 grid, 1.5px stroke, round caps and joins, drawn in `ink` or `ink-muted`. The stroke weight and node dots echo the wireframe mark. Domly does not ship an icon set yet; Lucide (ISC license) matches this spec and is the suggested source. App tiles in the dock use the app's own icon on a `surface-2` tile at `radius-sm`.

## Logo

Two assets live in Logos: the mark on white and the full lockup on the dark ground. Rules:

- Prefer the dark lockup on `ground`. The mark alone sits on white or `ground`.
- Clear space around the mark equals the radius of one corner node times four.
- Minimum size: mark 24px (top bar, boot), lockup 160px wide.
- Do not recolor, outline, rotate or place the mark on a busy wallpaper. Do not rebuild it in code; use the files.
- Vector (SVG) masters are not in the system yet. Add them to Logos when they exist.

## Compiling to the OS

Themes are data only (REQ-UI-04). A Domly theme file maps one to one onto these tokens:

```toml
# /usr/share/domly/themes/glass.toml
name = "Glass"
base = "domly"

[palette]
ground = "#0b0f1a"
surface-1 = "rgba(14, 20, 33, 0.82)"
ink = "#fdfdfd"
accent = "#20c7ea"
warm = "#fa904e"

[type]
sans = "Inter"
mono = "JetBrains Mono"

[shape]
radius-window = 14
blur-panel = 24
```

`osctl theme apply glass` writes include files only: Hyprland `rounding`, `blur:size` and border colors; Quickshell a `Theme.qml` singleton of properties named like the tokens; terminal and Neovim palettes from `ink`, `ground`, brand and status colors; btop and Harlequin from the same. User overrides are never overwritten.

## Components

Previews here are reference HTML for the Quickshell QML components, built from the same tokens and classes in `components/bundle.css` (`dm-` prefix). They show anatomy, states and spacing; the QML is the source of truth for behavior.

- Primitives: Button, Chip
- Shell: TopBar, ComputePill, Dock, Launcher, Notification
- Data: QuickLook
- Security: PolkitDialog

## Open questions

- Is the Dom cool, Lylah warm split the intended reading of the mark?
- Should Light ship in v1, or Glass and Matte only?
- Vector logo masters and an app icon (squircle mark on `ground`) are still to come.
