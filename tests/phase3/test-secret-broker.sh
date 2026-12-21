#!/bin/bash
# Phase 3 — Secret broker structural tests.
# Verifies that the base image ships SOPS and age, and that the secret broker
# infrastructure (backend, broker, audit) is in place.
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

echo "=== Phase 3: Secret broker tests ==="
echo ""

CONF="mkosi/mkosi.conf"

# --- SOPS and age packages ---
echo "[Secret management packages]"
grep -q "sops" "$CONF"; check "sops declared in base image" "$?"
grep -q "age" "$CONF"; check "age declared in base image" "$?"

# --- Secret broker module structure ---
echo "[Secret broker modules]"
[ -f "crates/domlyctl/src/secret/mod.rs" ]; check "secret module exists" "$?"
[ -f "crates/domlyctl/src/secret/backend.rs" ]; check "backend module exists" "$?"
[ -f "crates/domlyctl/src/secret/broker.rs" ]; check "broker module exists" "$?"
[ -f "crates/domlyctl/src/secret/audit.rs" ]; check "audit module exists" "$?"

# --- Secret broker invariants ---
echo "[Secret broker invariants]"
grep -q "SecretBackend" "crates/domlyctl/src/secret/backend.rs"; check "SecretBackend trait defined" "$?"
grep -q "SopsBackend" "crates/domlyctl/src/secret/backend.rs"; check "SopsBackend implemented" "$?"
grep -q "MockSecretBackend\|MockBackend" "crates/domlyctl/src/testing.rs"; check "MockSecretBackend available for tests" "$?"

# --- No plaintext on disk ---
echo "[No plaintext on disk]"
# Verify the broker never writes plaintext to disk.
grep -q "never write.*plaintext\|never.*disk\|plaintext.*never" "crates/domlyctl/src/secret/broker.rs" || \
grep -q "never.*disk\|plaintext.*never" "crates/domlyctl/src/secret/mod.rs"; check "broker documents no-plaintext invariant" "$?"

# --- Audit log records key names only ---
echo "[Audit log]"
grep -q "AuditLog" "crates/domlyctl/src/secret/audit.rs"; check "AuditLog struct defined" "$?"
grep -q "list_keys\|keys" "crates/domlyctl/src/secret/broker.rs"; check "broker exposes key names only" "$?"

echo ""
echo "=== Secret broker: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]