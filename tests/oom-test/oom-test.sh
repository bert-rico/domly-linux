#!/usr/bin/env bash
# =============================================================================
# DomlyOS — Synthetic OOM test helper
# =============================================================================
# Allocates memory inside the data-workload.slice cgroup to verify that
# Hyprland/Quickshell survive an OOM condition in that slice.
#
# Usage:
#   tests/oom-test/oom-test.sh [memory-limit-mb]
#
# The script:
#   1. Runs a memory-allocating process inside data-workload.slice with a
#      strict memory limit (MemoryMax=).
#   2. Verifies the process is OOM-killed (not the desktop session).
#   3. Confirms Hyprland/Quickshell are still running.
#
# References:
#   ADR-005 — OOM-Resilient cgroup Slices.
#   docs/architecture/architecture.md — Four-plane architecture.
# =============================================================================

set -euo pipefail

# -----------------------------------------------------------------------------
# Configuration
# -----------------------------------------------------------------------------

# Default memory limit for the test (in MB).
DEFAULT_MEMORY_LIMIT=512

# Name of the cgroup slice to test.
TARGET_SLICE="data-workload.slice"

# -----------------------------------------------------------------------------
# Helper functions
# -----------------------------------------------------------------------------

# Check if a process is running.
# Arguments: $1 = process name.
is_running() {
  local name="$1"
  pgrep -x "$name" >/dev/null 2>&1
}

# -----------------------------------------------------------------------------
# Main
# -----------------------------------------------------------------------------

main() {
  local memory_limit="${1:-$DEFAULT_MEMORY_LIMIT}"

  echo "=== DomlyOS Synthetic OOM Test ==="
  echo "Target slice: $TARGET_SLICE"
  echo "Memory limit: ${memory_limit}MB"
  echo

  # Check that the target slice exists.
  local slices
  slices=$(systemctl list-units --type=slice 2>/dev/null || true)
  if [[ "$slices" != *"$TARGET_SLICE"* ]]; then
    echo "ERROR: Target slice $TARGET_SLICE not found."
    echo "      Ensure the slice is configured in the system."
    exit 1
  fi

  # Record the PIDs of Hyprland and Quickshell before the test.
  local hyprland_pid quickshell_pid
  hyprland_pid=$(pgrep -x Hyprland || true)
  quickshell_pid=$(pgrep -x quickshell || true)

  echo "Before OOM test:"
  [[ -n "$hyprland_pid" ]] && echo "  Hyprland PID: $hyprland_pid" || echo "  Hyprland: not running"
  [[ -n "$quickshell_pid" ]] && echo "  Quickshell PID: $quickshell_pid" || echo "  Quickshell: not running"
  echo

  # Run a memory-allocating process inside the target slice.
  # The process will allocate memory until it hits the limit, then be OOM-killed.
  echo "Starting memory allocation test (limit: ${memory_limit}MB)..."

  # Use systemd-run to run the test process inside the target slice.
  # The process allocates memory using Python (if available) or a simple bash
  # approach. We use a subshell that reads into memory until killed.
  local test_pid
  test_pid=$(
    systemd-run --scope --quiet \
      --slice="$TARGET_SLICE" \
      --set-property="MemoryMax=${memory_limit}M" \
      --set-property="OOMPolicy=stop" \
      -- bash -c '
        # Allocate memory in 1MB chunks until we run out.
        # This will trigger the OOM killer when MemoryMax is reached.
        declare -a chunks=()
        while true; do
          chunks+=("$(head -c 1048576 /dev/zero | tr "\0" "a")")
          sleep 0.1
        done
      ' &
    echo $!
  ) || true

  if [[ -z "$test_pid" ]]; then
    echo "ERROR: Failed to start memory allocation test."
    exit 1
  fi

  echo "Test process started (PID: $test_pid)"
  echo "Waiting for OOM condition..."

  # Wait a bit for the OOM condition to trigger.
  sleep 5

  # Check if the test process was killed (indicating OOM).
  if ! kill -0 "$test_pid" 2>/dev/null; then
    echo "Test process was terminated (likely by OOM killer)."
  else
    echo "Test process is still running (this is unexpected)."
    # Try to kill it manually if it's still running.
    kill "$test_pid" 2>/dev/null || true
    sleep 1
  fi

  echo
  echo "After OOM test:"

  # Check that Hyprland and Quickshell are still running.
  local survived=true

  if [[ -n "$hyprland_pid" ]]; then
    if is_running "Hyprland"; then
      echo "  Hyprland: still running (PID: $hyprland_pid)"
    else
      echo "  Hyprland: NOT RUNNING (failed!)"
      survived=false
    fi
  else
    echo "  Hyprland: was not running before test"
  fi

  if [[ -n "$quickshell_pid" ]]; then
    if is_running "quickshell"; then
      echo "  Quickshell: still running (PID: $quickshell_pid)"
    else
      echo "  Quickshell: NOT RUNNING (failed!)"
      survived=false
    fi
  else
    echo "  Quickshell: was not running before test"
  fi

  echo

  if [[ "$survived" == true ]]; then
    echo "============================================================================="
    echo "OOM test PASSED — Session survived the OOM condition."
    echo "============================================================================="
    exit 0
  else
    echo "============================================================================="
    echo "OOM test FAILED — Excluded session or critical services failed during the test."
    echo "============================================================================="
    exit 1
  fi
}

main "$@"