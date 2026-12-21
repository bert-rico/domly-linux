#!/bin/bash
# Phase 1 — Backports user-unit hygiene structural tests.
# Verifies that mkosi.postinst masks the hypr* user units that would collide
# with the DomlyOS session shell, and enables the required slices.
set -uo pipefail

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

echo "=== Phase 1: User-unit hygiene structural tests ==="
echo ""

POSTINST="mkosi/mkosi.postinst"

# --- postinst exists and is executable ---
echo "[postinst script]"
[ -f "$POSTINST" ]; check "mkosi.postinst exists" "$?"
[ -x "$POSTINST" ]; check "mkosi.postinst is executable" "$?"

# --- masks hypr* units ---
echo "[hypr* unit masking]"
grep -q "hyprpaper" "$POSTINST"; check "hyprpaper masking declared" "$?"
grep -q "hypridle" "$POSTINST"; check "hypridle masking declared" "$?"
grep -q "hyprpolkitagent" "$POSTINST"; check "hyprpolkitagent masking declared" "$?"
grep -q "hyprsunset" "$POSTINST"; check "hyprsunset masking declared" "$?"

# --- enables slices ---
echo "[slice enabling]"
grep -q "systemctl enable" "$POSTINST"; check "systemctl enable called" "$?"

echo ""
echo "=== Unit hygiene: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]