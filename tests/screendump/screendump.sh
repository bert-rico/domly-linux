#!/usr/bin/env bash
# =============================================================================
# DomlyOS — QEMU screendump visual regression helper
# =============================================================================
# Captures QEMU screendumps for visual review and (optionally) compares them
# against a baseline to detect visual regressions.
#
# Usage:
#   tests/screendump/screendump.sh capture [output-dir]
#   tests/screendump/screendump.sh compare [baseline-dir] [current-dir]
#
# The capture command connects to a running QEMU instance's monitor and
# captures the screen. The compare command checks whether the captured
# screendump matches a baseline (useful for detecting visual regressions).
#
# References:
#   ADR-010 — Headless QEMU Verification Suite.
#   docs/PLAN.md — QEMU harness section.
# =============================================================================

set -euo pipefail

# -----------------------------------------------------------------------------
# Configuration
# -----------------------------------------------------------------------------

# Default QEMU monitor socket path.
QEMU_MONITOR_SOCKET="${QEMU_MONITOR_SOCKET:-/tmp/domlyos-qemu-monitor.sock}"

# Default output directory for screendumps.
DEFAULT_OUTPUT_DIR="tests/screendump/captures"

# -----------------------------------------------------------------------------
# Helper functions
# -----------------------------------------------------------------------------

# Print usage information.
usage() {
  cat >&2 <<EOF
Usage: $0 <command> [args]

Commands:
  capture [output-dir]          Capture a screendump from QEMU
  compare [baseline] [current]  Compare current screendump against baseline
  help                       Show this help message

Examples:
  $0 capture
  $0 capture /tmp/screens
  $0 compare /tmp/baseline /tmp/current
EOF
  exit 1
}

# Check if a command is available.
# Arguments: $1 = command name.
have_command() {
  local cmd="$1"
  command -v "$cmd" >/dev/null 2>&1
}

# Send a command to the QEMU monitor and capture the response.
# Arguments: $1 = command to send.
send_monitor_command() {
  local cmd="$1"

  if [[ ! -S "$QEMU_MONITOR_SOCKET" ]]; then
    echo "ERROR: QEMU monitor socket not found: $QEMU_MONITOR_SOCKET"
    echo "       Ensure QEMU is running with the monitor socket enabled."
    return 1
  fi

  # Use socat to send the command to the monitor socket.
  if have_command socat; then
    echo "$cmd" | socat - "UNIX-CONNECT:$QEMU_MONITOR_SOCKET"
  elif have_command nc; then
    echo "$cmd" | nc -U "$QEMU_MONITOR_SOCKET"
  else
    echo "ERROR: Neither socat nor nc available to communicate with QEMU monitor."
    return 1
  fi
}

# -----------------------------------------------------------------------------
# Commands
# -----------------------------------------------------------------------------

# Capture a screendump from QEMU.
cmd_capture() {
  local output_dir="${1:-$DEFAULT_OUTPUT_DIR}"

  echo "=== QEMU Screendump Capture ==="
  echo "Output directory: $output_dir"
  echo

  # Create the output directory if it doesn't exist.
  mkdir -p "$output_dir"

  # Generate a timestamped filename for the screendump.
  local timestamp
  timestamp=$(date +%Y%m%d_%H%M%S)
  local output_file="$output_dir/screendump_${timestamp}.ppm"

  echo "Capturing screendump from QEMU monitor..."

  # Send the screendump command to the QEMU monitor.
  # The command specifies the output file.
  if ! send_monitor_command "screendump $output_file"; then
    echo "ERROR: Failed to capture screendump."
    exit 1
  fi

  # Wait a moment for the file to be written.
  sleep 1

  if [[ -f "$output_file" ]]; then
    echo "Screendump captured: $output_file"
  else
    echo "ERROR: Screendump file was not created: $output_file"
    exit 1
  fi

  echo
  echo "Note: For visual regression testing, compare this capture against"
  echo "      a baseline screendump using an image comparison tool."
}

# Compare a current screendump against a baseline.
cmd_compare() {
  local baseline_dir="${1:-}"
  local current_dir="${2:-}"

  echo "=== QEMU Screendump Comparison ==="

  if [[ -z "$baseline_dir" ]] || [[ -z "$current_dir" ]]; then
    echo "Usage: $0 compare <baseline-dir> <current-dir>"
    echo
    echo "Compares screendumps in the current directory against the baseline."
    exit 1
  fi

  if [[ ! -d "$baseline_dir" ]]; then
    echo "ERROR: Baseline directory not found: $baseline_dir"
    exit 1
  fi

  if [[ ! -d "$current_dir" ]]; then
    echo "ERROR: Current directory not found: $current_dir"
    exit 1
  fi

  echo "Baseline directory: $baseline_dir"
  echo "Current directory: $current_dir"
  echo

  # Find the most recent screendump in each directory.
  local baseline_file current_file

  baseline_file=$(find "$baseline_dir" -name "*.ppm" -type f 2>/dev/null | sort | tail -1)
  current_file=$(find "$current_dir" -name "*.ppm" -type f 2>/dev/null | sort | tail -1)

  if [[ -z "$baseline_file" ]]; then
    echo "ERROR: No baseline screendump found in $baseline_dir"
    exit 1
  fi

  if [[ -z "$current_file" ]]; then
    echo "ERROR: No current screendump found in $current_dir"
    exit 1
  fi

  echo "Baseline: $baseline_file"
  echo "Current:  $current_file"
  echo

  # Compare the files.
  if have_command compare; then
    # Use ImageMagick's compare tool if available.
    if compare "$baseline_file" "$current_file" 2>/dev/null; then
      echo "Screendumps are identical."
      exit 0
    else
      echo "Screendumps differ (visual regression detected)."
      exit 1
    fi
  elif have_command magick; then
    # Use ImageMagick 7's magick command.
    if magick compare "$baseline_file" "$current_file" 2>/dev/null; then
      echo "Screendumps are identical."
      exit 0
    else
      echo "Screendumps differ (visual regression detected)."
      exit 1
    fi
  else
    echo "No image comparison tool available (ImageMagick required)."
    echo "Please install ImageMagick or compare the screendumps manually."
    exit 1
  fi
}

# -----------------------------------------------------------------------------
# Main
# -----------------------------------------------------------------------------

main() {
  local command="${1:-}"

  case "$command" in
    capture)
      shift
      cmd_capture "$@"
      ;;
    compare)
      shift
      cmd_compare "$@"
      ;;
    help|--help|-h)
      usage
      ;;
    *)
      usage
      ;;
  esac
}

main "$@"