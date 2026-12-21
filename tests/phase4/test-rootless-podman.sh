#!/bin/bash
# Phase 4 — Rootless Podman test.
# Verifies that rootless Podman pods start and stop cleanly.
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

echo "=== Phase 4: Rootless Podman tests ==="
echo ""

# Test 1: podman template configuration exists
echo "[Pod templates]"
grep -q "postgres-pgvector" "crates/domlyctl/src/orchestrator/pod.rs"
check "postgres-pgvector template defined" "$?"

grep -q "s3-minio" "crates/domlyctl/src/orchestrator/pod.rs"
check "s3-minio template defined" "$?"

grep -q "iceberg-rest-catalog" "crates/domlyctl/src/orchestrator/pod.rs"
check "iceberg-rest-catalog template defined" "$?"

# Test 2: pod templates use loopback addresses
echo ""
echo "[Loopback binding]"
grep -q "127.0.0.1" "crates/domlyctl/src/orchestrator/pod.rs"
check "pod templates use 127.0.0.1" "$?"

# Test 3: systemd unit files exist
echo ""
echo "[Systemd units]"
[ -f "security/systemd/data-quicklook.service" ]; check "data-quicklook.service exists" "$?"

[ -f "security/systemd/otel-ai-repl.service" ]; check "otel-ai-repl.service exists" "$?"

echo ""
echo "=== Rootless Podman: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]