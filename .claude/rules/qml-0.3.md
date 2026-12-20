# QML 0.3 (Quickshell) Rules

> Path-scoped rule: applies to `config/quickshell/**/*.qml` and
> `config/quickshell/**/*.qmltypes`.

## Version target

- **Quickshell 0.3.0+** — single-process QML. No multi-process QML.
- Use `import Quickshell` and `import QtQuick` (Qt 6.7+ from trixie).

## Structure

- One `Quickshell` process renders the entire shell: top bar, dock, launcher,
  notification center, OSDs, lock screen, and polkit dialog.
- No duplicate session daemons: exactly one Quickshell instance per session.
  Verify with `pgrep -x quickshell | wc -l` ≤ 1.

## Styling

- Glassmorphic: frosted-glass ergonomics, macOS-inspired.
- Adaptive blur: dual-Kawase blur with static backdrop caching
  (`new_optimizations = true` on AC power).
- Automatic "Translucent Matte (No-Blur)" profile on battery, thermal/power-saver,
  or software-rendered VM graphics (llvmpipe/virtio without virgl).

## Data binding

- Declarative theme tokens: strictly validated TOML/JSON token files
  (palette, typography, corner radius, blur level, wallpaper asset).
- `domlyctl theme apply` compiles themes atomically into include-files for
  Quickshell, Hyprland, Foot/Ghostty, Neovim, Harlequin, btop, and Chromium
  without overwriting user-owned configuration overrides.

## Verification

- Clean QEMU screendump renders without QML errors
  (`tests/screendump/` visual regression).
- `qmllint` passes on all QML files (CI gate).
- Idle iGPU utilization on battery power < 2% on static desktop (No-Blur
  profile active), verified by `intel_gpu_top` / `amdgpu_top` sampled across a
  60-second idle window.