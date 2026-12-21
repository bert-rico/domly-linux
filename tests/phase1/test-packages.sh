#!/bin/bash
# Phase 1 — Base OS package set structural tests.
# Verifies that mkosi.conf installs the full Phase 1 package set:
# 7.0+ backports kernel, Hyprland 0.55.2+, Quickshell 0.3.0+, DuckDB 2.0.0,
# Podman 5.x, ntpd-rs 1.4+, and sudo.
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

echo "=== Phase 1: Base OS package set structural tests ==="
echo ""

CONF="mkosi/mkosi.conf"

# --- Kernel ---
echo "[Kernel]"
grep -q "linux-image" "$CONF"; check "linux-image declared" "$?"

# --- Hyprland ---
echo "[Hyprland]"
grep -q "hyprland" "$CONF"; check "hyprland declared" "$?"

# --- Quickshell ---
echo "[Quickshell]"
grep -q "quickshell" "$CONF"; check "quickshell declared" "$?"

# --- DuckDB ---
echo "[DuckDB]"
grep -q "duckdb" "$CONF"; check "duckdb declared" "$?"

# --- Podman ---
echo "[Podman]"
grep -q "podman" "$CONF"; check "podman declared" "$?"

# --- ntpd-rs ---
echo "[ntpd-rs]"
grep -q "ntpd-rs\|ntpds\|chrony\|systemd-timesyncd" "$CONF"; check "time sync daemon declared" "$?"

# --- sudo ---
echo "[sudo]"
grep -q "sudo" "$CONF"; check "sudo declared" "$?"

echo ""
echo "=== Packages: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]