#!/bin/bash
# Phase 2 — Compute Pill structural tests.
# Verifies persistent top-bar Compute Pill displaying system metrics.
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

echo "=== Phase 2: Compute Pill tests ==="
echo ""

# Check that Compute Pill exists as a component
grep -r "ComputePill\|Compute.*Pill" config/quickshell/ 2>/dev/null; check "Compute Pill component exists" "$?"

# Check that it displays RAM pressure
grep -r "RAM\|memory\|mem.*pressure\|MemAvailable" config/quickshell/ 2>/dev/null; check "Compute Pill shows RAM pressure" "$?"

# Check that it displays GPU VRAM allocation
grep -r "GPU\|VRAM\|vram" config/quickshell/ 2>/dev/null; check "Compute Pill shows GPU VRAM" "$?"

# Check that it shows active GGUF model status
grep -r "GGUF\|model.*status\|ai.*model" config/quickshell/ 2>/dev/null; check "Compute Pill shows GGUF model status" "$?"

# Check for "Evict AI VRAM" button
grep -r "Evict\|evict\|unload.*model\|release.*vram" config/quickshell/ 2>/dev/null; check "Compute Pill has Evict button" "$?"

echo ""
echo "=== Compute Pill: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]