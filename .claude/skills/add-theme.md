---
name: add-theme
description: Add a declarative theme (TOML/JSON token files) and compile it atomically across apps.
---

# /add-theme — Declarative Theme System

> Workflow skill: adds a declarative theme (palette, typography, corner radius,
> blur level, wallpaper asset) and compiles it atomically across apps.

## Usage

```
/add-theme <name> [--from <existing>] [--dry-run]
```

## Steps

1. **Create the theme token file** (`config/themes/<name>.toml` or `.json`):
   - Palette (background, foreground, primary, secondary, accent).
   - Typography (font family, weight, size, line height).
   - Corner radius, blur level, border size.
   - Wallpaper asset path.

2. **Validate the theme** (strictly validated TOML/JSON token files):
   - Schema validation against the theme token schema.
   - No user-owned configuration overrides are overwritten.

3. **Compile the theme atomically** with `domlyctl theme apply`:
   - Compiles into include-files for Quickshell, Hyprland, Foot/Ghostty,
     Neovim, Harlequin, btop, and Chromium.
   - Atomic: all changes are approved and reviewed before merge.

4. **Verify the theme**:
   - Clean QEMU screendump renders without QML errors.
   - `qmllint` passes on all QML files (CI gate).

## Exit criteria

- Theme compiles atomically across all apps.
- No user-owned configuration overrides are overwritten.
- Clean QEMU screendump renders without QML errors.