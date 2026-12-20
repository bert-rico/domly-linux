# Hyprland 0.55 Lua Rules

> Path-scoped rule: applies to `config/hypr/**/*.lua`.

## Version target

- **Hyprland 0.55.2+** — modular Lua configuration.
- Lua config is compiled by Hyprland at session start; no runtime Lua interpreter.

## Structure

- Modular Lua scripts: `hyprland.lua` (main config), `bindings.lua` (keybinds),
  `monitors.lua` (displays), `rules.lua` (window rules).
- No duplicate session daemons: exactly one Hyprland instance per session.
  Verify with `pgrep -x Hyprland | wc -l` ≤ 1.

## Window management

- Instant workspace toggling (Super+Shift+F or top-bar mode switch) between
  Omarchy keyboard-driven tiling and macOS-familiar floating window management
  with 3-finger trackpad workspace swipes.
- Floating/tiling toggle (Super+Shift+F).
- Consistent window controls across modes.

## Verification

- Clean QEMU screendump renders without QML errors
  (`tests/screendump/` visual regression).
- Hyprland/Quickshell survive a synthetic OOM allocation inside
  `data-workload.slice` (verified by `tests/oom-test/`).
- Idle iGPU utilization on battery power < 2% on static desktop (No-Blur
  profile active), verified by `intel_gpu_top` / `amdgpu_top` sampled across a
  60-second idle window.