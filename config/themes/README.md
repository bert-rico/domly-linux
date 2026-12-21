# DomlyOS — Declarative Theme System

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

## Overview

The DomlyOS theme system provides a completely declarative approach to desktop
customization. All visual elements—colors, typography, layout, effects—are
defined in data files and compiled into system-wide configurations at build
time.

## Architecture

```
config/themes/
├── README.md          # This documentation
├── themes/            # Available themes
│   ├── default/       # Default "DomlyOS Default" theme
│   ├── catppuccin/    # Catppuccin theme options
│   ├── gruvbox/       # Gruvbox theme options
│   └── ...           # Additional themes
└── tokens/            # Design tokens (colors, typography, spacing)
    ├── typography.json
    ├── colors.json
    ├── spacing.json
    └── effects.json
```

## Token Types

### 1. Color Tokens

Colors defined in OKLCH format with standardized hue/chroma/luminance ranges.

```json
{
  "accent": {
    "value": "oklch(0.55 0.18 255)",
    "description": "Primary accent color"
  }
}
```

### 2. Typography Tokens

Font family, size, weight, and line height definitions.

```json
{
  "font": {
    "family": "Inter",
    "weights": [400, 500, 600, 700]
  }
}
```

### 3. Spacing Tokens

Base unit system for consistent margins and padding.

```json
{
  "spacing": {
    "unit": 4,
    "scale": [1, 2, 4, 8, 16]
  }
}
```

### 4. Effect Tokens

Blur levels, animation timings, shadow definitions.

```json
{
  "effects": {
    "blur": {
      "level": 6,
      "passes": 2
    }
  }
}
```

## Theme Structure

Each theme imports tokens from the base token system and overrides them:

```toml
# config/themes/defaults.toml
[palette]
accent = "oklch(0.55 0.18 255)"
background = "oklch(0.13 0.02 255)"

[typography]
font_family = "Inter"

[layout]
corner_radius = 8
blur_level = 6
```

## Compilation

Themes are compiled into system-specific formats for different applications:

- **Hyprland** — Lua scripts with `hyprland` namespace
- **Waybar** — SCSS and JSON
- **Foot/Ghostty** — Terminal configuration
- **Neovim** — Lua plugin configuration
- **Harlequin** — SQL IDE configuration
- **btop** — System monitor configuration
- **Chromium** — Browser theme (via CSS injection)

## User Overrides

Users can override default tokens by creating override files:

```
~/.config/domly/themes/custom.toml
```

These overrides are merged with the base tokens to create the final theme.

## Examples

### Basic theme structure

```json
{
  "palette": {
    "primary": "#33ccff",
    "background": "#111111",
    "text": "#ffffff"
  },
  "layout": {
    "radius": 8,
    "blur": 6
  }
}
```

### Color palettes

Each palette provides accent, background, and text colors optimized for
different modes (light, dark, high contrast).

## References

- [Material Design Color System](https://material.io/design/color/the-color-system.html)
- [Catppuccin Theme System](https://github.com/catppuccin/catppuccin)
- [Gruvbox Color Scheme](https://github.com/morhetz/gruvbox)