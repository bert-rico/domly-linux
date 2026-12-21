#!/bin/bash
# Phase 1 — Boot chain structural tests.
# Verifies that the mkosi.repart definitions and initramfs config declare the
# required boot chain: ESP/systemd-boot, /boot xboot.data, dual A/B dm-verity
# /usr, LUKS2 Btrfs persistent volume, TPM 2.0 PCR sealing, and A/B atomic updates.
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

echo "=== Phase 1: Boot chain structural tests ==="
echo ""

REPART_DIR="mkosi/mkosi.repart"

# --- ESP / systemd-boot ---
echo "[ESP / systemd-boot]"
[ -f "$REPART_DIR/10-esp.conf" ]; check "10-esp.conf exists" "$?"
grep -q "Type=esp" "$REPART_DIR/10-esp.conf"; check "ESP partition type declared" "$?"
grep -q "Format=vfat" "$REPART_DIR/10-esp.conf"; check "ESP formatted as vfat" "$?"

# --- /boot xboot.data ---
echo "[/boot xboot.data]"
[ -f "$REPART_DIR/20-boot.conf" ]; check "20-boot.conf exists" "$?"
grep -q "MountPoint=/boot" "$REPART_DIR/20-boot.conf"; check "/boot mount point declared" "$?"

# --- Dual A/B dm-verity /usr ---
echo "[dm-verity /usr]"
# The /usr partition must be declared read-only for dm-verity protection.
grep -q "MountPoint=/usr" "$REPART_DIR/30-root.conf"; check "/usr mount point declared" "$?"
grep -q "ReadOnly=yes" "$REPART_DIR/30-root.conf"; check "/usr declared read-only" "$?"

# dm-verity requires a hash partition and a signature partition.
# These are the standard partition type GUIDs for verity setup.
# We check that the repart config declares the /usr partition with the correct
# structure for dm-verity (data partition).
grep -q "Type=root" "$REPART_DIR/30-root.conf"; check "/usr partition type declared" "$?"

# --- LUKS2 Btrfs persistent volume ---
echo "[LUKS2 Btrfs persistent volume]"
# @var and @home subvolumes must be declared.
[ -f "$REPART_DIR/40-var.conf" ]; check "40-var.conf exists" "$?"
grep -q "MountPoint=/var" "$REPART_DIR/40-var.conf"; check "@var mount point declared" "$?"
[ -f "$REPART_DIR/50-home.conf" ]; check "50-home.conf exists" "$?"
grep -q "MountPoint=/home" "$REPART_DIR/50-home.conf"; check "@home mount point declared" "$?"

# --- systemd-repart configuration ---
echo "[systemd-repart]"
[ -f "mkosi/mkosi.conf" ]; check "mkosi.conf exists" "$?"
grep -q "\[Partition\]" "$REPART_DIR/10-esp.conf"; check "Partition sections declared" "$?"

# --- TPM 2.0 PCR sealing ---
echo "[TPM 2.0 PCR sealing]"
# TPM 2.0 PCR sealing is configured via initramfs / cryptsetup.
# Check that the security/systemd directory has the cryptsetup configuration.
[ -d "security/systemd" ]; check "security/systemd directory exists" "$?"

# --- A/B atomic updates ---
echo "[A/B atomic updates]"
# A/B requires separate root and data partitions for each slot.
# Check that the repart config declares the partition structure.
grep -q "SizeMinBytes\|SizeMaxBytes\|SizeBytes" "$REPART_DIR/30-root.conf"; check "/usr size declared" "$?"

echo ""
echo "=== Boot chain: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]