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
SOPS="${SOPS:-sops}"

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

# Helper to create encrypted secrets file for testing.
create_encrypted_secrets() {
    local test_dir="$1"
    local secrets_file="$test_dir/secrets.yaml"

    # Create sops configuration.
    cat > "$test_dir/.sops.yaml" << 'EOF'
creation_rules:
  - path_regex: .*\.yaml$
    age: age1tz0ssrdxkx8vj33fuxa0fd82uh5gn95386q8wdr0a5sw25c29qsqdma4k2
EOF

    # Create plaintext secrets and encrypt in-place.
    cat > "$secrets_file" << 'EOF'
TEST_SECRET: test-secret-value-12345
API_KEY: sk-test-1234567890
DB_PASSWORD: db-password-12345
SESSION_TOKEN: session-token-12345
AUDIT_TEST: audit-test-value
EOF

    # Encrypt the secrets in-place.
    if ! $SOPS --encrypt --in-place "$secrets_file" >/dev/null 2>&1; then
        echo "Failed to encrypt secrets"
        return 1
    fi

    return 0
}

# Test 1: domlyctl secret exec should inject secrets into the environment.
run_test "secret exec injects secrets" "
    # Create a temporary directory for our test.
    TEST_DIR=\$(mktemp -d)

    # Create encrypted secrets file.
    if ! create_encrypted_secrets \"\$TEST_DIR\"; then
        echo 'Failed to create encrypted secrets!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Run domlyctl secret exec and capture output.
    output=\$(DOMLYCTL_TEST=1 $DOMLYCTL secret exec --path \$TEST_DIR/secrets.yaml -- /usr/bin/env 2>&1)

    # Verify the secret was injected.
    if ! echo \"\$output\" | grep -q 'test-secret-value-12345'; then
        echo 'Secret not injected into environment!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Clean up.
    rm -rf \"\$TEST_DIR\"

    exit 0
"

# Test 2: No plaintext secrets should appear in /proc.
run_test "no plaintext secrets in /proc" "
    # Create a temporary directory for our test.
    TEST_DIR=\$(mktemp -d)

    # Create encrypted secrets file.
    if ! create_encrypted_secrets \"\$TEST_DIR\"; then
        echo 'Failed to create encrypted secrets!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Run domlyctl secret exec.
    $DOMLYCTL secret exec --path \$TEST_DIR/secrets.yaml -- /bin/true

    # Check /proc for any leak of the secret.
    if grep -r 'test-secret-value-12345' /proc 2>/dev/null; then
        echo 'Found secret in /proc!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Clean up.
    rm -rf \"\$TEST_DIR\"

    exit 0
"

# Test 3: No plaintext secrets should appear in tmpfs.
run_test "no plaintext secrets in tmpfs" "
    # Create a temporary directory for our test.
    TEST_DIR=\$(mktemp -d)

    # Create encrypted secrets file.
    if ! create_encrypted_secrets \"\$TEST_DIR\"; then
        echo 'Failed to create encrypted secrets!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Run domlyctl secret exec.
    $DOMLYCTL secret exec --path \$TEST_DIR/secrets.yaml -- /bin/true

    # Check /dev/shm for any leak of the secret.
    if grep -r 'test-secret-value-12345' /dev/shm 2>/dev/null; then
        echo 'Found secret in /dev/shm!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Clean up.
    rm -rf \"\$TEST_DIR\"

    exit 0
"

# Test 4: No plaintext secrets should appear in temporary files.
run_test "no plaintext secrets in temp files" "
    # Create a temporary directory for our test.
    TEST_DIR=\$(mktemp -d)

    # Create encrypted secrets file.
    if ! create_encrypted_secrets \"\$TEST_DIR\"; then
        echo 'Failed to create encrypted secrets!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Run domlyctl secret exec.
    $DOMLYCTL secret exec --path \$TEST_DIR/secrets.yaml -- /bin/true

    # Check /tmp for any leak of the secret.
    if grep -r 'test-secret-value-12345' /tmp 2>/dev/null; then
        echo 'Found secret in /tmp!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Clean up.
    rm -rf \"\$TEST_DIR\"

    exit 0
"

# Test 5: No plaintext secrets should appear in the audit log.
run_test "audit log contains key names only" "
    # Create a temporary directory for our test.
    TEST_DIR=\$(mktemp -d)

    # Create encrypted secrets file.
    if ! create_encrypted_secrets \"\$TEST_DIR\"; then
        echo 'Failed to create encrypted secrets!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Run domlyctl secret exec.
    $DOMLYCTL secret exec --path \$TEST_DIR/secrets.yaml -- /bin/true

    # Check the audit log for the key name but not the value.
    if grep -q 'TEST_SECRET' /tmp/test-audit.log 2>/dev/null; then
        # Key name should be recorded.
        if grep -q 'test-secret-value-12345' /tmp/test-audit.log 2>/dev/null; then
            echo 'Found secret value in audit log!'
            rm -rf \"\$TEST_DIR\"
            exit 1
        fi
    fi

    # Clean up.
    rm -rf \"\$TEST_DIR\"

    exit 0
"

# Test 6: Secret key names should be visible in list command.
run_test "secret list shows key names" "
    # Create a temporary directory for our test.
    TEST_DIR=\$(mktemp -d)

    # Create encrypted secrets file.
    if ! create_encrypted_secrets \"\$TEST_DIR\"; then
        echo 'Failed to create encrypted secrets!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Run domlyctl secret list.
    output=\$($DOMLYCTL secret list --path \$TEST_DIR/secrets.yaml 2>&1)

    # Check that the command succeeded and shows key names.
    if echo \"\$output\" | grep -q 'API_KEY\|DB_PASSWORD\|TEST_SECRET'; then
        # Clean up.
        rm -rf \"\$TEST_DIR\"
        exit 0
    else
        # Clean up.
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi
"

# Test 7: No .env files should be created.
run_test "no .env files created" "
    # Create a temporary directory for our test.
    TEST_DIR=\$(mktemp -d)

    # Create encrypted secrets file.
    if ! create_encrypted_secrets \"\$TEST_DIR\"; then
        echo 'Failed to create encrypted secrets!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Run domlyctl secret exec.
    $DOMLYCTL secret exec --path \$TEST_DIR/secrets.yaml -- /bin/true

    # Check that no .env files were created in the current directory.
    if ls -la .env* 2>/dev/null; then
        echo 'Found .env files!'
        rm -rf \"\$TEST_DIR\"
        exit 1
    fi

    # Clean up.
    rm -rf \"\$TEST_DIR\"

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
fi

exit 0