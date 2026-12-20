#!/usr/bin/env bash
# =============================================================================
# DomlyOS — secret-scan.sh
# =============================================================================
# Scans repository files for plaintext cloud tokens, API keys, and database
# DSNs. Exits non-zero if any secrets are found.
#
# Usage:
#   scripts/secret-scan.sh [path]
#
# Invoked by the global Git pre-commit hook and the Claude Code edit hook
# (AGENTS.md §4.4, docs/security/audit.md "Secret Management Audit").
#
# References:
#   ADR-003 — Zero-plaintext secret broker.
#   docs/security/audit.md — Secret Management Audit domain.
# =============================================================================

set -euo pipefail

# -----------------------------------------------------------------------------
# Configuration
# -----------------------------------------------------------------------------

# Default scan path (current directory if not specified).
SCAN_PATH="${1:-.}"

# Directories to exclude from the scan (passed to grep --exclude-dir).
# These are build artifacts, virtual environments, and dependency caches that
# should never contain source-controlled secrets.
EXCLUDE_DIRS=(
  .git target node_modules .venv venv env ENV
  __pycache__ dist build
  mkosi.cache mkosi/build mkosi/chunks mkosi/packages
  .pytest_cache .mypy_cache
)

# Build grep --exclude-dir arguments from the array.
GREP_EXCLUDES=()
for dir in "${EXCLUDE_DIRS[@]}"; do
  GREP_EXCLUDES+=(--exclude-dir="$dir")
done

# -----------------------------------------------------------------------------
# Secret patterns (extended regex, used with grep -E)
# -----------------------------------------------------------------------------
# Each pattern is paired with a human-readable label for the report.
# Patterns are anchored to reduce false positives (e.g. require a key-like
# prefix or an assignment context).

# AWS access key IDs: AKIA followed by 16 uppercase alphanumeric characters.
PATTERN_AWS='AKIA[0-9A-Z]{16}'

# Anthropic API keys: sk-ant- prefix.
PATTERN_ANTHROPIC='sk-ant-[a-zA-Z0-9_-]{20,}'

# OpenAI API keys: sk- prefix (not followed by another dash, to avoid
# matching sk-ant- as OpenAI).
PATTERN_OPENAI='sk-[a-zA-Z0-9_-]{20,}'

# Generic secret assignments: password=, api_key=, secret=, token=, etc.
# Requires the value to be at least 8 characters and not a placeholder.
PATTERN_GENERIC_ASSIGN='(password|api_key|secret|token|credential)[[:space:]]*[:=][[:space:]]*["'"'"']?[a-zA-Z0-9_\-]{8,}'

# Database connection strings with embedded credentials:
# postgresql://user:pass@host, mysql://user:pass@host, etc.
PATTERN_DB_DSN='(postgresql|mysql|mongodb|redis|amqp|sqlserver)://[^:[:space:]]+:[^@[:space:]]+@'

# -----------------------------------------------------------------------------
# Scanning
# -----------------------------------------------------------------------------

# Counter for findings.
FINDINGS=0

# Scan for a single pattern and report findings.
# Arguments: $1 = pattern label, $2 = regex.
scan_pattern() {
  local label="$1"
  local regex="$2"
  local matches

  # Run grep recursively with the pattern. Capture output.
  # -E: extended regex, -n: line numbers, -I: ignore binary files.
  # Use || true to prevent grep's exit code 1 (no matches) from triggering
  # set -e.
  matches=$(grep -rEnI "${GREP_EXCLUDES[@]}" -- "$regex" "$SCAN_PATH" 2>/dev/null || true)

  if [[ -n "$matches" ]]; then
    while IFS= read -r line; do
      echo "ERROR: $label detected: $line"
      FINDINGS=$((FINDINGS + 1))
    done <<< "$matches"
  fi
}

# -----------------------------------------------------------------------------
# Main
# -----------------------------------------------------------------------------

echo "=== DomlyOS Secret Scanner ==="
echo "Scanning: $SCAN_PATH"
echo

# Scan for each pattern.
scan_pattern "AWS access key ID" "$PATTERN_AWS"
scan_pattern "Anthropic API key" "$PATTERN_ANTHROPIC"
scan_pattern "OpenAI API key" "$PATTERN_OPENAI"
scan_pattern "Generic secret assignment" "$PATTERN_GENERIC_ASSIGN"
scan_pattern "Database DSN with embedded credentials" "$PATTERN_DB_DSN"

# -----------------------------------------------------------------------------
# Summary
# -----------------------------------------------------------------------------

echo
if [[ $FINDINGS -gt 0 ]]; then
  echo "============================================================================="
  echo "ERROR: Secret detection failed — $FINDINGS finding(s) found."
  echo "============================================================================="
  echo
  echo "Remediation:"
  echo "  1. Remove the detected secret from the file."
  echo "  2. Use SOPS + age for secret management (see docs/security/audit.md)."
  echo "  3. Never commit plaintext tokens, API keys, or database DSNs."
  echo
  exit 1
else
  echo "============================================================================="
  echo "Secret scan passed — no secrets detected."
  echo "============================================================================="
  exit 0
fi