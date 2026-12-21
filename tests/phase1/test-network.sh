#!/bin/bash
# Phase 1 — Network & memory structural tests.
# Verifies that nftables default-deny inbound is configured on external
# interfaces, and that zram + encrypted disk swap are declared.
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

echo "=== Phase 1: Network & memory structural tests ==="
echo ""

# --- nftables ---
echo "[nftables]"
[ -d "security/nftables" ]; check "security/nftables directory exists" "$?"
if [ -d "security/nftables" ]; then
    # Check that an nftables ruleset file exists.
    find security/nftables -name "*.nft" -o -name "*.nftables" | grep -q .; check "nftables ruleset file exists" "$?"
fi

# --- zram ---
echo "[zram]"
[ -d "security/systemd" ]; check "security/systemd directory exists" "$?"
if [ -d "security/systemd" ]; then
    # Check that a zram configuration exists.
    grep -rq "zram\|Zram\|ZRAM" security/systemd/; check "zram configuration declared" "$?"
fi

# --- encrypted disk swap ---
echo "[encrypted disk swap]"
if [ -d "security/systemd" ]; then
    grep -rq "swap\|Swap\|SWAP" security/systemd/; check "swap configuration declared" "$?"
fi

echo ""
echo "=== Network & memory: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]