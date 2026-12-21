#!/bin/bash
# Phase 7 test suite runner.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

cd "$REPO_ROOT"

TOTAL_PASS=0
TOTAL_FAIL=0

for test in "$SCRIPT_DIR"/test-*.sh; do
    echo "========================================"
    echo "Running: $(basename "$test")"
    echo "========================================"
    if bash "$test"; then
        TOTAL_PASS=$((TOTAL_PASS + 1))
    else
        TOTAL_FAIL=$((TOTAL_FAIL + 1))
    fi
    echo ""
done

echo "========================================"
echo "Phase 7 test suite: $TOTAL_PASS passed, $TOTAL_FAIL failed"
echo "========================================"

[ "$TOTAL_FAIL" -eq 0 ]
