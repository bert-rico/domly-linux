#!/bin/bash
# Phase 2 — Hyprland configuration structural tests.
# Verifies modular Lua configuration: main config, bindings, monitors, rules.
set -euo pipefail

PASS=0
FAIL=0

check() {
    local desc="$1"
    local result="$2"
    if [ "$result" = "0" ]; then
        echo "  PASS: $desc"
        PASS=$((PASS + 1))
    else
        echo "  FAIL: $desc"
        FAIL=$((FAIL + 1))
    fi
}

echo "=== Phase 2: Hyprland configuration tests ==="
echo ""

CONFIG_DIR="config/hypr"

# --- Main config file ---
echo "[Main config]"
[ -f "$CONFIG_DIR/hyprland.lua" ]; check "hyprland.lua exists" "$?"
grep -q "require" "$CONFIG_DIR/hyprland.lua" 2>/dev/null; check "hyprland.lua uses require" "$?"

# --- Bindings module ---
echo "[Bindings module]"
[ -f "$CONFIG_DIR/bindings.lua" ]; check "bindings.lua exists" "$?"
grep -q "keybind" "$CONFIG_DIR/bindings.lua" 2>/dev/null; check "bindings.lua declares keybinds" "$?"

# --- Monitors module ---
echo "[Monitors module]"
[ -f "$CONFIG_DIR/monitors.lua" ]; check "monitors.lua exists" "$?"
grep -q "monitor" "$CONFIG_DIR/monitors.lua" 2>/dev/null; check "monitors.lua declares monitors" "$?"

# --- Rules module ---
echo "[Rules module]"
[ -f "$CONFIG_DIR/rules.lua" ]; check "rules.lua exists" "$?"
grep -q "window\|rule" "$CONFIG_DIR/rules.lua" 2>/dev/null; check "rules.lua declares window rules" "$?"

# --- Hyprland 0.55.2+ compatibility ---
echo "[Hyprland 0.55.2+ compatibility]"
# Check that the config uses Lua modules (not old-style hyprland.conf)
grep -q "^\s*local" "$CONFIG_DIR/hyprland.lua" 2>/dev/null; check "hyprland.lua uses Lua syntax" "$?"
grep -q "require\|dofile" "$CONFIG_DIR/hyprland.lua" 2>/dev/null; check "hyprland.lua loads modules" "$?"

# --- Blur configuration ---
echo "[Blur configuration]"
# Phase 2 requires dual-Kawase blur with static backdrop caching
grep -q "blur\| Blur" "$CONFIG_DIR/hyprland.lua" 2>/dev/null; check "hyprland.lua declares blur" "$?"
grep -q "new_optimizations\|newOptimizations" "$CONFIG_DIR/hyprland.lua" 2>/dev/null; check "hyprland.lua declares blur optimizations" "$?"

# --- Workspace toggling (floating/tiling) ---
echo "[Workspace toggling]"
# Super+Shift+F for floating/tiling toggle
grep -q "toggle.*float\|floating.*toggle\|tile.*float" "$CONFIG_DIR/bindings.lua" 2>/dev/null; check "bindings.lua declares toggle window mode" "$?"

# --- 3-finger trackpad support ---
echo "[3-finger trackpad support]"
# Trackpad gestures for workspace switching
grep -q "gesture\|swipe" "$CONFIG_DIR/monitors.lua" 2>/dev/null; check "monitors.lua handles gestures" "$?"

echo ""
echo "=== Hyprland configuration: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]