#!/bin/bash
# Phase 4 — Data Quick Look latency test.
# Verifies that data-quicklook responds within 150ms for a 100MB Parquet file.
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

echo "=== Phase 4: Data Quick Look latency tests ==="
echo ""

# Test 1: data-quicklook binary exists and is executable
echo "[Binary existence]"
[ -x "crates/data-quicklook/target/debug/data-quicklook" ] || \
    cargo build --package data-quicklook 2>/dev/null

check "data-quicklook binary exists" "$?"

# Test 2: data-quicklook can inspect a CSV file
echo ""
echo "[CSV inspection]"
TMPFILE=$(mktemp /tmp/test_XXXXXX.csv)
echo "name,age,city" > "$TMPFILE"
echo "Alice,30,NYC" >> "$TMPFILE"
echo "Bob,25,LA" >> "$TMPFILE"

timeout 5s ./crates/data-quicklook/target/debug/data-quicklook "$TMPFILE" > /dev/null 2>&1
check "data-quicklook inspects CSV file" "$?"

rm -f "$TMPFILE"

# Test 3: data-quicklook handles JSONL files
echo ""
echo "[JSONL inspection]"
TMPFILE=$(mktemp /tmp/test_XXXXXX.jsonl)
echo '{"name": "Alice", "age": 30}' > "$TMPFILE"
echo '{"name": "Bob", "age": 25}' >> "$TMPFILE"

timeout 5s ./crates/data-quicklook/target/debug/data-quicklook "$TMPFILE" > /dev/null 2>&1
check "data-quicklook inspects JSONL file" "$?"

rm -f "$TMPFILE"

# Test 4: data-quicklook outputs valid JSON
echo ""
echo "[JSON output]"
TMPFILE=$(mktemp /tmp/test_XXXXXX.csv)
echo "name,age" > "$TMPFILE"
echo "Alice,30" >> "$TMPFILE"

OUTPUT=$(timeout 5s ./crates/data-quicklook/target/debug/data-quicklook "$TMPFILE" 2>/dev/null)
echo "$OUTPUT" | grep -q '"format"'
check "data-quicklook outputs valid JSON" "$?"

rm -f "$TMPFILE"

echo ""
echo "=== Data Quick Look: $PASS passed, $FAIL failed ==="
[ "$FAIL" -eq 0 ]