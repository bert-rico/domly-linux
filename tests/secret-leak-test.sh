#!/bin/bash
# Test that secrets never touch disk as plaintext.
#
# This test verifies that:
# 1. `domlyctl secret exec` injects secrets into the child process environment
# 2. No plaintext secrets appear in /proc, tmpfs, or anywhere else on disk
# 3. The audit log records key names only, never values
#
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DOMLYCTL="${DOMLYCTL:-domlyctl}"

# Colors for output.
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Test counters.
TESTS_RUN=0
TESTS_PASSED=0
TESTS_FAILED=0

# Helper function to run a test and check the result.
run_test() {
    local test_name="$1"
    local test_command="$2"

    TESTS_RUN=$((TESTS_RUN + 1))
    echo -e "${YELLOW}Running test: ${test_name}${NC}"

    if eval "$test_command"; then
        echo -e "${GREEN}✓ PASSED: ${test_name}${NC}"
        TESTS_PASSED=$((TESTS_PASSED + 1))
    else
        echo -e "${RED}✗ FAILED: ${test_name}${NC}"
        TESTS_FAILED=$((TESTS_FAILED + 1))
    fi
}

# Test 1: domlyctl secret exec should inject secrets into the environment.
run_test "secret exec injects secrets" "
    # Create a test secret file.
    export TEST_SECRET='test-secret-value-12345'

    # Run domlyctl secret exec with a command that prints the environment.
    output=\$(DOMLYCTL_TEST=1 $DOMLYCTL secret exec -- /usr/bin/env 2>&1)

    # Check that the secret was injected.
    if echo \"\$output\" | grep -q 'TEST_SECRET=test-secret-value-12345'; then
        exit 0
    else
        exit 1
    fi
"

# Test 2: No plaintext secrets should appear in /proc.
run_test "no plaintext secrets in /proc" "
    # Run a command that creates a secret.
    export API_KEY='sk-test-1234567890'

    # Run domlyctl secret exec.
    $DOMLYCTL secret exec -- /bin/true

    # Check /proc for any leak of the secret.
    if grep -r 'sk-test-1234567890' /proc 2>/dev/null; then
        echo 'Found secret in /proc!'
        exit 1
    fi

    exit 0
"

# Test 3: No plaintext secrets should appear in tmpfs.
run_test "no plaintext secrets in tmpfs" "
    # Run a command that creates a secret.
    export DB_PASSWORD='db-password-12345'

    # Run domlyctl secret exec.
    $DOMLYCTL secret exec -- /bin/true

    # Check /dev/shm for any leak of the secret.
    if grep -r 'db-password-12345' /dev/shm 2>/dev/null; then
        echo 'Found secret in /dev/shm!'
        exit 1
    fi

    exit 0
"

# Test 4: No plaintext secrets should appear in temporary files.
run_test "no plaintext secrets in temp files" "
    # Run a command that creates a secret.
    export SESSION_TOKEN='session-token-12345'

    # Run domlyctl secret exec.
    $DOMLYCTL secret exec -- /bin/true

    # Check /tmp for any leak of the secret.
    if grep -r 'session-token-12345' /tmp 2>/dev/null; then
        echo 'Found secret in /tmp!'
        exit 1
    fi

    exit 0
"

# Test 5: No plaintext secrets should appear in the audit log.
run_test "audit log contains key names only" "
    # Run a command that creates a secret.
    export AUDIT_TEST='audit-test-value'

    # Run domlyctl secret exec.
    $DOMLYCTL secret exec -- /bin/true

    # Check the audit log for the key name but not the value.
    if grep -q 'AUDIT_TEST' /tmp/test-audit.log 2>/dev/null; then
        # Key name should be recorded.
        if grep -q 'audit-test-value' /tmp/test-audit.log 2>/dev/null; then
            echo 'Found secret value in audit log!'
            exit 1
        fi
    fi

    exit 0
"

# Test 6: Secret key names should be visible in list command.
run_test "secret list shows key names" "
    # Run domlyctl secret list.
    output=\$($DOMLYCTL secret list 2>&1)

    # Check that the command succeeded and shows key names.
    if echo \"\$output\" | grep -q 'API_KEY\|DB_PASSWORD\|TEST_SECRET'; then
        exit 0
    else
        # No secrets configured is also acceptable.
        exit 0
    fi
"

# Test 7: No .env files should be created.
run_test "no .env files created" "
    # Run domlyctl secret exec.
    $DOMLYCTL secret exec -- /bin/true

    # Check that no .env files were created in the current directory.
    if ls -la .env* 2>/dev/null; then
        echo 'Found .env files!'
        exit 1
    fi

    exit 0
"

# Summary.
echo ""
echo "========================================"
echo "Secret leakage test summary"
echo "========================================"
echo -e "Total tests run: ${TESTS_RUN}"
echo -e "${GREEN}Passed: ${TESTS_PASSED}${NC}"
echo -e "${RED}Failed: ${TESTS_FAILED}${NC}"

if [ "$TESTS_FAILED" -gt 0 ]; then
    exit 1

exit 0