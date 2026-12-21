#!/bin/bash
# Phase 2 — Quickshell configuration structural tests.
# Verifies single-process QML shell with all required components.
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

echo "=== Phase 2: Quickshell configuration tests ==="
echo ""

CONFIG_DIR="config/quickshell"

# --- Main entry point ---
echo "[Main entry point]"
[ -d "$CONFIG_DIR" ]; check "quickshell config directory exists" "$?"
[ -f "$CONFIG_DIR/shell.qml" ] || [ -f "$CONFIG_DIR/main.qml" ]; check "main QML file exists" "$?"

# --- Top bar component ---
echo "[Top bar]"
grep -qi "topbar\|workspaces.*clock" "$CONFIG_DIR"/*.qml 2>/dev/null; check "top bar component declared" "$?"
grep -qi "workspaces" "$CONFIG_DIR"/*.qml 2>/dev/null; check "workspaces in top bar" "$?"
grep -qi "clock" "$CONFIG_DIR"/*.qml 2>/dev/null; check "clock in top bar" "$?"
grep -qi "compute.*pill" "$CONFIG_DIR"/*.qml 2>/dev/null; check "Compute Pill in top bar" "$?"

# --- Floating dock component ---
echo "[Floating dock]"
grep -qi "dock" "$CONFIG_DIR"/*.qml 2>/dev/null; check "dock component declared" "$?"
grep -qi "app.*launcher\|launcher.*dock" "$CONFIG_DIR"/*.qml 2>/dev/null; check "dock has app launcher" "$?"

# --- Spotlight-style launcher ---
echo "[Spotlight launcher]"
grep -q "launcher\|Launcher" "$CONFIG_DIR"/*.qml 2>/dev/null; check "launcher component exists" "$?"
grep -q "Super\+Space\|super\+space" "$CONFIG_DIR"/*.qml 2>/dev/null; check "launcher declares keybind" "$?"

# --- Notification center ---
echo "[Notification center]"
grep -q "Notification\|notification" "$CONFIG_DIR"/*.qml 2>/dev/null; check "notification center component exists" "$?"

# --- OSDs (volume, brightness) ---
echo "[OSDs]"
grep -q "OSD\|osd\|Volume\|Brightness" "$CONFIG_DIR"/*.qml 2>/dev/null; check "OSD components declared" "$?"

# --- Lock screen ---
echo "[Lock screen]"
grep -q "Lock\|lock" "$CONFIG_DIR"/*.qml 2>/dev/null; check "lock screen component exists" "$?"

# --- polkit authentication dialog ---
echo "[polkit dialog]"
grep -q "polkit\|Polkit\|auth.*dialog\|authentication" "$CONFIG_DIR"/*.qml 2>/dev/null; check "polkit dialog component exists" "$?"

# --- Quickshell 0.3.0+ compatibility ---
echo "[Quickshell 0.3.0+ compatibility]"
# Check that the QML uses Quickshell imports
grep -q "import Quickshell" "$CONFIG_DIR"/*.qml 2>/dev/null; check "QML files import Quickshell" "$?"
grep -q "Quickshell 0.3\|quickshell 0.3\|version 0.3" "$CONFIG_DIR"/*.qml 2>/dev/null || true

echo ""
echo "=== Quickshell configuration: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]