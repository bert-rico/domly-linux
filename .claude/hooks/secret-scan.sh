#!/bin/bash
# Claude Code edit hook: block plaintext secrets in repo files.
#
# Scans for plaintext cloud tokens, API keys, and database DSNs.
# Exits with 1 if secrets are detected, 0 otherwise.
#
set -euo pipefail

# Colors for output.
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Patterns to detect.
PATTERNS=(
    # AWS credentials
    "aws_access_key_id.*=.*[A-Z0-9]{20}"
    "aws_secret_access_key.*=.*[A-Z0-9]{40}"

    # Google Cloud credentials
    "google_application_credentials.*=.*"
    "GOOGLE_APPLICATION_CREDENTIALS.*=.*"

    # Azure credentials
    "azure_storage_account.*=.*"
    "azure_storage_key.*=.*"

    # Database DSNs
    "postgres://[^@]+:[^@]+@[^/]+/"
    "mysql://[^@]+:[^@]+@[^/]+/"
    "mongodb://[^@]+:[^@]+@[^/]+/"
    "redis://[^@]+:[^@]+@[^/]+/"

    # API keys (generic patterns)
    "api_key.*=.*[A-Za-z0-9]{20,}"
    "api_secret.*=.*[A-Za-z0-9]{20,}"
    "access_token.*=.*[A-Za-z0-9]{20,}"
    "auth_token.*=.*[A-Za-z0-9]{20,}"

    # Private keys
    "-----BEGIN PRIVATE KEY-----"
    "-----BEGIN RSA PRIVATE KEY-----"
    "-----BEGIN EC PRIVATE KEY-----"

    # Password in URLs
    "://[^@]+:[^@]+@"

    # Generic secret patterns
    "secret.*=.*[A-Za-z0-9]{20,}"
    "password.*=.*[A-Za-z0-9]{20,}"
    "token.*=.*[A-Za-z0-9]{20,}"
)

# Files to scan.
FILES_TO_SCAN=(
    "*.rs"
    "*.toml"
    "*.json"
    "*.yaml"
    "*.yml"
    "*.sh"
    "*.env"
    "*.config"
    "*.credentials"
)

# Excluded directories.
EXCLUDED_DIRS=(
    ".git"
    "target"
    "node_modules"
    ".venv"
    "__pycache__"
    "dist"
    "build"
)

# Build find exclude arguments.
EXCLUDE_ARGS=()
for dir in "${EXCLUDED_DIRS[@]}"; do
    EXCLUDE_ARGS+=("-name" "$dir" "-o")
done

# Remove the last "-o".
unset 'EXCLUDE_ARGS[-1]'

echo -e "${YELLOW}Scanning for secrets...${NC}"
echo ""

# Check for forbidden files.
FORBIDDEN_FILES=(
    ".env"
    ".env.local"
    ".env.production"
    ".env.staging"
    ".secrets"
    "secrets.json"
    "config/credentials.json"
    "credentials.json"
    "service-account.json"
)

for file in "${FORBIDDEN_FILES[@]}"; do
    if find . -name "$(basename "$file")" -not -path "./.git/*" | grep -q .; then
        echo -e "${RED}✗ Forbidden file detected: ${file}${NC}"
        echo "  Files containing secrets must not be committed."
        exit 1
    fi
done

# Scan files for secret patterns.
DETECTED=false

for pattern in "${PATTERNS[@]}"; do
    if find . -type f \( "${FILES_TO_SCAN[@]}" \) -not -path "./.git/*" -exec grep -H -E "$pattern" {} \; 2>/dev/null | grep -v "Binary file" | head -n 3 | grep -q .; then
        echo -e "${RED}✗ Secret pattern detected: ${pattern}${NC}"
        DETECTED=true
    fi
done

# Check for unencrypted secrets in files.
if find . -type f \( "${FILES_TO_SCAN[@]}" \) -not -path "./.git/*" -exec grep -l "BEGIN PRIVATE KEY" {} \; 2>/dev/null | head -n 1 | grep -q .; then
    echo -e "${RED}✗ Private key file detected${NC}"
    DETECTED=true
fi

# Summary.
echo ""
if [ "$DETECTED" = true ]; then
    echo -e "${RED}Secret detection failed! Remove or encrypt secrets before committing.${NC}"
    exit 1
else
    echo -e "${GREEN}No secrets detected. Commit successful!${NC}"
    exit 0
fi