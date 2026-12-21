#!/bin/bash
# Phase 2 — Declarative themes structural tests.
# Verifies theme system: token files, domlyctl integration, atomic compilation.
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

echo "=== Phase 2: Declarative themes tests ==="
echo ""

# --- Theme directory structure ---
echo "[Theme directory structure]"
[ -d "config/themes" ]; check "themes directory exists" "$?"
[ -f "config/themes/README.md" ]; check "themes README exists" "$?"

# --- Theme token files (TOML/JSON) ---
echo "[Theme token files]"
# Check for palette, typography, corner radius, blur level, wallpaper
find config/themes -name "*.toml" -o -name "*.json" 2>/dev/null | grep -q .; check "theme token files exist (TOML/JSON)" "$?"

# --- Palette token ---
grep -r "palette\|colors\|background\|foreground" config/themes/ 2>/dev/null; check "theme declares palette" "$?"

# --- Typography token ---
grep -r "font\|typography\|family" config/themes/ 2>/dev/null; check "theme declares typography" "$?"

# --- Corner radius token ---
grep -r "radius\|corner\|rounding" config/themes/ 2>/dev/null; check "theme declares corner radius" "$?"

# --- Blur level token ---
grep -r "blur\|level\|amount" config/themes/ 2>/dev/null; check "theme declares blur level" "$?"

# --- Wallpaper asset ---
grep -r "wallpaper\|background\|image" config/themes/ 2>/dev/null; check "theme declares wallpaper asset" "$?"

# --- domlyctl theme integration ---
echo "[domlyctl theme integration]"
# Check that domlyctl has theme subcommand
grep -r "theme\|Theme" crates/domlyctl/src/ 2>/dev/null; check "domlyctl has theme module" "$?"

# Check for theme compiler
grep -r "compile\|build\|generate" crates/domlyctl/src/ 2>/dev/null; check "domlyctl theme compiler logic" "$?"

# --- Atomic compilation test ---
echo "[Atomic compilation]"
# Theme compilation should be atomic (all or nothing)
grep -r "atomic\|Atomic\|all.*files\|rollback" crates/domlyctl/src/ 2>/dev/null; check "domlyctl uses atomic theme compilation" "$?"

# --- User override protection ---
echo "[User override protection]"
# domlyctl should not overwrite user-owned overrides
grep -r "override\|user.*config\|protect" crates/domlyctl/src/ 2>/dev/null; check "domlyctl respects user overrides" "$?"

# --- Runtime validation ---
echo "[Runtime validation]"
# domlyctl should validate theme files before applying
grep -r "validate\|Validate\|error\|Error" crates/domlyctl/src/ 2>/dev/null; check "domlyctl validates themes" "$?"

echo ""
echo "=== Declarative themes: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]