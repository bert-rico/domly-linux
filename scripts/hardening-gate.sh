#!/usr/bin/env bash
# =============================================================================
# DomlyOS — hardening-gate.sh
# =============================================================================
# Automated systemd unit hardening threshold gate.
#
# For each custom systemd unit file declared by the repository, runs
# `systemd-analyze security <unit>` and parses the numeric exposure score
# directly from the tool output (no named-band labels). The gate fails if any
# custom service scores above the maximum allowed exposure.
#
# Usage:
#   scripts/hardening-gate.sh            # gate all discovered unit files
#   scripts/hardening-gate.sh <unit>    # gate a single unit file by path
#
# The script is read-only with respect to the system: it never installs or
# modifies unit files. Unit files are analyzed in place by absolute path, so
# the gate is idempotent and safe to run repeatedly.
#
# References:
#   docs/PLAN.md — Phase 3/7 exit criteria (custom daemon hardening score).
#   docs/TODO.md — CI pipeline (systemd-analyze security threshold gate).
#   docs/requirements/requirements.md — Non-Functional Requirements table.
# =============================================================================

set -euo pipefail

# -----------------------------------------------------------------------------
# Configuration
# -----------------------------------------------------------------------------

# Maximum allowed numeric exposure score per custom unit (PLAN.md / TODO.md:
# "fail if > 2.0 per custom service"). Scores are reported on a 0.0-10.0
# scale where lower is more secure.
MAX_EXPOSURE="2.0"

# Directories searched for custom unit files, relative to the repo root.
# security/systemd/ is the canonical location (docs/guides/developer-guide.md
# §5.2); crates/*/packaging/ is the per-crate packaging location referenced in
# docs/TODO.md Phase 7.
UNIT_SEARCH_DIRS=(
  "security/systemd"
)

# -----------------------------------------------------------------------------
# Helper functions
# -----------------------------------------------------------------------------

# Resolve the directory containing this script, then the repo root, so the
# gate works regardless of the caller's current working directory.
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Print a section header.
print_header() {
  echo
  echo "============================================================================="
  echo "$1"
  echo "============================================================================="
  echo
}

# Extract the numeric exposure score from `systemd-analyze security` output.
#
# systemd-analyze reports the overall exposure as a decimal on a 0.0-10.0
# scale. Depending on the systemd version, the score appears on a line such as:
#
#     → 7.5/ 10.0
#
# or in a summary line such as:
#
#     Overall Exposure: 7.5/ 10.0
#
# This function pulls the numeric score that follows the "Exposure" keyword
# out of the output. It deliberately parses the numeric score only and never
# the named-band labels ("unprotected", "exposed", "partially hardened",
# "hardened", "protected", "protected + strict"), per the CI gate contract.
#
# The pattern is anchored on the "Exposure" keyword (e.g. "Overall Exposure:
# 7.5/ 10.0") rather than a leading wildcard. A leading ".*" would let the
# regex consume the leading digit(s) of the score and capture only a suffix
# (e.g. "0.0" from "10.0"); anchoring on the keyword guarantees the whole
# number that follows it is captured.
#
# Arguments: $1 = raw systemd-analyze output (passed via variable).
# Returns:   the numeric score on stdout, or nothing if no score is found.
extract_exposure() {
  local output="$1"
  local score

  # Capture the first decimal number that follows an "Exposure" label, e.g.
  # "Overall Exposure: 7.5/ 10.0" -> "7.5". The optional spaces after the
  # colon tolerate both "Exposure: 7.5" and "Exposure:  7.5" renderings.
  score="$(printf '%s\n' "$output" | sed -nE 's/.*[Ee]xposure[:[:space:]]*([0-9]+\.[0-9]+).*/\1/p' | head -n1)"

  printf '%s' "$score"
}

# Compare two decimal numbers. Returns 0 (true) if $1 > $2.
# Arguments: $1 = left operand, $2 = right operand.
gt_decimal() {
  awk -v a="$1" -v b="$2" 'BEGIN { exit !(a > b) }'
}

# -----------------------------------------------------------------------------
# Main
# -----------------------------------------------------------------------------

print_header "DomlyOS Unit Hardening Gate"

# Collect the unit files to gate. When an explicit unit path is passed as an
# argument, gate only that file; otherwise discover every *.service under the
# configured search directories.
units=()
if [[ $# -ge 1 ]]; then
  for arg in "$@"; do
    units+=("${arg}")
  done
else
  for dir in "${UNIT_SEARCH_DIRS[@]}"; do
    abs_dir="${REPO_ROOT}/${dir}"
    if [[ -d "$abs_dir" ]]; then
      while IFS= read -r file; do
        units+=("$file")
      done < <(find "$abs_dir" -maxdepth 1 -name '*.service' -type f | sort)
    fi
  done
fi

if [[ ${#units[@]} -eq 0 ]]; then
  echo "No custom systemd unit files found — nothing to gate."
  echo
  echo "============================================================================="
  echo "Hardening gate passed — no custom units to evaluate."
  echo "============================================================================="
  exit 0
fi

echo "Maximum allowed exposure: ${MAX_EXPOSURE}"
echo "Units under evaluation: ${#units[@]}"
echo

# -----------------------------------------------------------------------------
# Evaluation
# -----------------------------------------------------------------------------

failures=0

for unit in "${units[@]}"; do
  # Resolve to an absolute path so systemd-analyze can load the unit file
  # regardless of the current working directory.
  if [[ "${unit}" != /* ]]; then
    unit="${REPO_ROOT}/${unit}"
  fi

  if [[ ! -f "$unit" ]]; then
    echo "ERROR: unit file not found: ${unit}" >&2
    failures=$((failures + 1))
    continue
  fi

  echo "--- $(basename "$unit") ---"

  # Run the analysis. Capture both stdout and stderr; systemd-analyze writes
  # its report to stdout. A non-zero exit from the tool itself is treated as a
  # gate failure (the unit could not be evaluated).
  if ! output="$(systemd-analyze security "$unit" 2>&1)"; then
    echo "ERROR: systemd-analyze security failed for ${unit}" >&2
    printf '%s\n' "$output" >&2
    failures=$((failures + 1))
    continue
  fi

  # Parse the numeric exposure score from the output.
  score="$(extract_exposure "$output")"

  if [[ -z "$score" ]]; then
    echo "ERROR: could not parse an exposure score for ${unit}" >&2
    printf '%s\n' "$output" >&2
    failures=$((failures + 1))
    continue
  fi

  # Echo the raw score line for the log, then evaluate against the threshold.
  echo "Exposure score: ${score} (max ${MAX_EXPOSURE})"

  if gt_decimal "$score" "$MAX_EXPOSURE"; then
    echo "FAIL: ${unit} exposure ${score} exceeds ${MAX_EXPOSURE}" >&2
    failures=$((failures + 1))
  else
    echo "PASS: ${unit} exposure ${score} <= ${MAX_EXPOSURE}"
  fi

  echo
done

# -----------------------------------------------------------------------------
# Summary
# -----------------------------------------------------------------------------

if [[ "$failures" -gt 0 ]]; then
  echo "============================================================================="
  echo "ERROR: Hardening gate failed — ${failures} unit(s) above the exposure limit."
  echo "============================================================================="
  echo
  echo "Remediation:"
  echo "  1. Add the missing sandboxing directives to the failing unit(s):"
  echo "     ProtectSystem=strict, ProtectHome=read-only, NoNewPrivileges=yes,"
  echo "     PrivateTmp=yes, ProtectKernelTunables=yes, SystemCallFilter=@system-service."
  echo "  2. Re-run scripts/hardening-gate.sh and confirm the score is <= ${MAX_EXPOSURE}."
  echo
  exit 1
fi

echo "============================================================================="
echo "Hardening gate passed — all ${#units[@]} unit(s) at or below ${MAX_EXPOSURE}."
echo "============================================================================="
exit 0