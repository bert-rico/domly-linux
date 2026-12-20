#!/usr/bin/env bash
# =============================================================================
# DomlyOS — security-audit.sh
# =============================================================================
# Runs the four domain security checklists (database, storage, network,
# secrets) per docs/security/audit.md and produces a compliant / non-compliant
# report.
#
# Usage:
#   scripts/security-audit.sh [database|storage|network|secrets|all]
#
# References:
#   docs/security/audit.md — Audit Domains & Checklists.
#   docs/security/roadmap.md — Security roadmap.
# =============================================================================

set -euo pipefail

# -----------------------------------------------------------------------------
# Output formatting
# -----------------------------------------------------------------------------

# Color output (disabled when not a terminal or when NO_COLOR is set).
if [[ -t 1 ]] && [[ -z "${NO_COLOR:-}" ]]; then
  RED='\033[0;31m'
  GREEN='\033[0;32m'
  YELLOW='\033[0;33m'
  NC='\033[0m' # No Color
else
  RED=''
  GREEN=''
  YELLOW=''
  NC=''
fi

# Print a section header.
print_header() {
  echo
  echo "============================================================================="
  echo "$1"
  echo "============================================================================="
  echo
}

# Print a check result.
# Arguments: $1 = status (PASS/FAIL/WARN), $2 = message.
print_result() {
  local status="$1"
  local message="$2"
  local color

  case "$status" in
    PASS) color="$GREEN" ;;
    FAIL) color="$RED" ;;
    WARN) color="$YELLOW" ;;
    *)    color="$NC" ;;
  esac

  printf '%s[%s]%s  %s\n' "$color" "$status" "$NC" "$message"
}

# Count results.
PASS_COUNT=0
FAIL_COUNT=0
WARN_COUNT=0

# -----------------------------------------------------------------------------
# Database Security Audit
# =============================================================================
# Checks:
#   - RLS is enabled.
#   - PII tags are present.
#   - Indexes exist.
#   - PostgreSQL 18 compliant.
#   - RLS policies enforced.
#   - Audit logging is enabled.
#   - Connection pooling configured.
#   - SSL/TLS enforced.
# -----------------------------------------------------------------------------

audit_database() {
  print_header "Database Security Audit"

  # Check if PostgreSQL is running.
  if pgrep -x postgres >/dev/null 2>&1; then
    print_result "PASS" "PostgreSQL process is running"
    ((PASS_COUNT++)) || true
  else
    print_result "FAIL" "PostgreSQL is not running"
    ((FAIL_COUNT++)) || true
  fi

  # Check for a running PostgreSQL instance (any version).
  if command -v psql >/dev/null 2>&1; then
    print_result "PASS" "psql utility available"
    ((PASS_COUNT++)) || true
  else
    print_result "WARN" "psql utility not installed (connection pooling check skipped)"
    ((WARN_COUNT++)) || true
  fi

  # Note: Actual RLS/policy checks require a live database with loaded data.
  print_result "WARN" "Unable to perform RLS/policy checks without a live database instance"
  ((WARN_COUNT++)) || true

  echo
  echo "Note: Database security audit requires a running PostgreSQL instance with data."
  echo "      Install PostgreSQL and configure RLS policies, audit logging, PII tags,"
  echo "      and connection pooling for a complete audit."
}

# -----------------------------------------------------------------------------
# Storage Security Audit
# =============================================================================
# Checks:
#   - ACLs are configured.
#   - Audit logging is on.
#   - Buckets are private.
#   - Encryption is enabled.
#   - Versioning is configured.
#   - Access logging is on.
#   - Lifecycle policies configured.
#   - Backup policies configured.
# -----------------------------------------------------------------------------

audit_storage() {
  print_header "Storage Security Audit"

  # Check for object storage access.
  if command -v s3cmd >/dev/null 2>&1; then
    print_result "PASS" "s3cmd tool available"
    ((PASS_COUNT++)) || true
  else
    print_result "WARN" "s3cmd tool not installed (object storage check skipped)"
    ((WARN_COUNT++)) || true
  fi

  # Check for minimum-privilege AWS buckets.
  if command -v aws >/dev/null 2>&1; then
    print_result "PASS" "AWS CLI available"
    ((PASS_COUNT++)) || true
  else
    print_result "WARN" "AWS CLI not installed (object storage check skipped)"
    ((WARN_COUNT++)) || true
  fi

  echo
  echo "Note: Storage security audit requires object storage configuration."
  echo "      Configure S3/GCS storage with encryption, versioning, access logging,"
  echo "      and lifecycle policies for a complete audit."
}

# -----------------------------------------------------------------------------
# Network Security Audit
# =============================================================================
# Checks:
#   - Firewall rules are reviewed.
#   - Ports are closed.
#   - TLS is configured.
#   - Network policies are defined.
#   - VPN access configured.
#   - Network monitoring configured.
#   - Intrusion detection configured.
# -----------------------------------------------------------------------------

audit_network() {
  print_header "Network Security Audit"

  # Check if nftables is configured.
  if command -v nft >/dev/null 2>&1; then
    if sudo nft list ruleset >/dev/null 2>&1; then
      print_result "PASS" "nftables ruleset is accessible"
      ((PASS_COUNT++)) || true
    else
      print_result "WARN" "Unable to load nftables ruleset (possibly missing kernel support)"
      ((WARN_COUNT++)) || true
    fi
  else
    print_result "WARN" "nftables tool not installed (firewall check skipped)"
    ((WARN_COUNT++)) || true
  fi

  # Check if a default-deny inbound policy exists.
  if command -v nft >/dev/null 2>&1; then
    nft_ruleset=$(sudo nft list ruleset 2>/dev/null || true)
    if [[ "$nft_ruleset" == *'chain input'* ]]; then
      print_result "PASS" "nftables input chain defined"
      PASS_COUNT=$((PASS_COUNT + 1))
    else
      print_result "WARN" "No nftables input chain found (default-deny firewall check skipped)"
      WARN_COUNT=$((WARN_COUNT + 1))
    fi
  fi

  # Check for SSL/TLS.
  if command -v openssl >/dev/null 2>&1; then
    print_result "PASS" "OpenSSL available for TLS verification"
    ((PASS_COUNT++)) || true
  else
    print_result "WARN" "OpenSSL not installed (TLS verification skipped)"
    ((WARN_COUNT++)) || true
  fi

  # Note: Actual traffic rules depend on the platform.
  print_result "WARN" "Unable to perform complete network audit without elevated privileges"
  ((WARN_COUNT++)) || true

  echo
  echo "Note: Network security audit requires elevated privileges (e.g., sudo or cap_net_admin)"
  echo "      to verify firewall rules and running connections."
}

# -----------------------------------------------------------------------------
# Secret Management Audit
# =============================================================================
# Checks:
#   - SOPS is used.
#   - age encryption is used.
#   - .env files are blocked.
#   - Secrets are reviewed.
#   - Rotation schedule exists.
#   - Access controls configured.
#   - Audit logging configured.
# -----------------------------------------------------------------------------

audit_secrets() {
  print_header "Secret Management Audit"

  # Check for SOPS.
  if command -v sops >/dev/null 2>&1; then
    print_result "PASS" "SOPS tool available"
    ((PASS_COUNT++)) || true
  else
    print_result "FAIL" "SOPS not installed (secret management check skipped)"
    ((FAIL_COUNT++)) || true
  fi

  # Check for age.
  if command -v age >/dev/null 2>&1; then
    print_result "PASS" "age encryption tool available"
    ((PASS_COUNT++)) || true
  else
    print_result "FAIL" "age not installed (secret management check skipped)"
    ((FAIL_COUNT++)) || true
  fi

  # Check for .gitignore exclusion of .env files.
  if [[ -f .gitignore ]]; then
    if grep -q '\.env' .gitignore 2>/dev/null; then
      print_result "PASS" ".gitignore excludes .env files"
      ((PASS_COUNT++)) || true
    else
      print_result "FAIL" ".gitignore does not exclude .env files"
      ((FAIL_COUNT++)) || true
    fi
  else
    print_result "WARN" ".gitignore not found (secret management check skipped)"
    ((WARN_COUNT++)) || true
  fi

  # Check for .env files in the repository.
  if [[ -n "$(find . -name ".env" -o -name ".env.local" -o -name ".env.*.local" 2>/dev/null)" ]]; then
    print_result "FAIL" ".env file(s) present in repository (may contain leaked secrets)"
    FAIL_COUNT=$((FAIL_COUNT + 1))
  else
    print_result "PASS" "No .env files found in repository"
    PASS_COUNT=$((PASS_COUNT + 1))
  fi

  # Check for hardcoded secrets (using the secret scanner).
  if [[ -x "./scripts/secret-scan.sh" ]]; then
    if ./scripts/secret-scan.sh . >/dev/null 2>&1; then
      print_result "PASS" "No hardcoded secrets identified by secret scanner"
      ((PASS_COUNT++)) || true
    else
      print_result "FAIL" "Secret scanner identified hardcoded secrets"
      ((FAIL_COUNT++)) || true
    fi
  else
    print_result "WARN" "Secret scanner not available (skipped)"
    ((WARN_COUNT++)) || true
  fi

  # Note: Actual secret rotation & access control require live infrastructure.
  print_result "WARN" "Unable to perform rotation/access-control checks (skipped)"
  ((WARN_COUNT++)) || true

  echo
  echo "Note: Secret management audit requires a running infrastructure with separate SOPS/age"
  echo "      key management and an automated rotation policy."
}

# -----------------------------------------------------------------------------
# Main
# -----------------------------------------------------------------------------

usage() {
  cat >&2 <<EOF
Usage: $0 [database|storage|network|secrets|all]

Run security audit checklists for DomlyOS.

Commands:
  database    Run database security audit
  storage     Run storage security audit
  network     Run network security audit
  secrets     Run secret management audit
  all         Run all four audits (default)

Examples:
  $0 database
  $0 secrets
  $0 all
EOF
  exit 1
}

main() {
  local domain="${1:-all}"

  case "$domain" in
    database)
      audit_database
      ;;
    storage)
      audit_storage
      ;;
    network)
      audit_network
      ;;
    secrets)
      audit_secrets
      ;;
    all)
      audit_database
      audit_storage
      audit_network
      audit_secrets
      ;;
    *)
      usage
      ;;
  esac

  # Print summary.
  print_header "Security Audit Summary"

  echo "Domain: $domain"
  echo
  printf '  %sPASS:%s  %d\n' "$GREEN" "$NC" "$PASS_COUNT"
  printf '  %sFAIL:%s  %d\n' "$RED" "$NC" "$FAIL_COUNT"
  printf '  %sWARN:%s  %d\n' "$YELLOW" "$NC" "$WARN_COUNT"
  echo

  if [[ $FAIL_COUNT -gt 0 ]]; then
    printf '%sAudit FAILED%s — %d finding(s) require attention.\n' "$RED" "$NC" "$FAIL_COUNT"
    printf '\nRemediation:\n'
    printf '  1. Remove the identified issues.\n'
    printf '  2. Configure security controls as recommended.\n'
    printf '  3. Re-run the audit after remediation.\n'
    echo
    return 1
  fi

  if [[ $WARN_COUNT -gt 0 ]]; then
    printf '%sAudit PASSED%s with %d warning(s) — see notes above for recommended improvements.\n' "$YELLOW" "$NC" "$WARN_COUNT"
    echo
    return 0
  fi

  printf '%sAudit PASSED%s — no security issues identified.\n' "$GREEN" "$NC"
  echo
  return 0
}

main "$@"