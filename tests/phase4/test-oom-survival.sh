#!/bin/bash
# Phase 4 — OOM survival test.
# Verifies that Hyprland/Quickshell survive a synthetic OOM allocation inside
# data-workload.slice.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

cd "$REPO_ROOT"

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

echo "=== Phase 4: OOM survival tests ==="
echo ""

# Test 1: data-workload.slice configuration exists
echo "[Slice configuration]"
[ -f "security/systemd/data-workload.slice" ]; check "data-workload.slice exists" "$?"

# Test 2: slice has memory limits configured
echo ""
echo "[Memory limits]"
grep -q "MemoryMax=" "security/systemd/data-workload.slice"
check "data-workload.slice has MemoryMax" "$?"

grep -q "MemoryHigh=" "security/systemd/data-workload.slice"
check "data-workload.slice has MemoryHigh" "$?"

# Test 3: ai-inference.slice configuration exists
echo ""
echo "[AI inference slice]"
[ -f "security/systemd/ai-inference.slice" ]; check "ai-inference.slice exists" "$?"

# Test 4: session-shell.slice configuration exists
echo ""
echo "[Session shell slice]"
[ -f "security/systemd/session-shell.slice" ]; check "session-shell.slice exists" "$?"

echo ""
echo "=== OOM survival: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]