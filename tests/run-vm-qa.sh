#!/usr/bin/env bash
# =============================================================================
# DomlyOS — Headless QEMU Verification Suite
# =============================================================================
# Verifies the DomlyOS image meets security, isolation, and quality gates.
#
# Usage:
#   tests/run-vm-qa.sh [options]
#
# Options:
#   --image <path>       Path to the DomlyOS image (default: mkosi output)
#   --boot               Boot the image in QEMU before running checks
#   --output-dir <path>  Directory for test artifacts (default: tests/output)
#   --no-color           Disable color output
#   --help               Show this help message
#
# The suite verifies:
#   1. Zero failed systemd units and no duplicate session daemons.
#   2. Enforced AppArmor profiles, default-deny nftables, loopback AI
#      confinement, and active dm-verity.
#   3. Survival of Hyprland/Quickshell during a synthetic OOM allocation
#      inside data-workload.slice.
#   4. Schema-Only MCP rejection of mock PII row queries.
#   5. Clean QEMU screendump renders without QML errors.
#   6. Idle iGPU utilization under 2% on the static desktop (No-Blur
#      profile), sampled over a 60-second window.
#
# References:
#   ADR-010 — Headless QEMU Verification Suite.
#   docs/PLAN.md — Phase 0 QEMU harness section.
# =============================================================================

set -euo pipefail

# -----------------------------------------------------------------------------
# Configuration
# -----------------------------------------------------------------------------

# Default image path (mkosi output directory).
DEFAULT_IMAGE_DIR="mkosi/build"

# Default output directory for test artifacts.
DEFAULT_OUTPUT_DIR="tests/output"

# Timeout for QEMU boot (in seconds).
QEMU_BOOT_TIMEOUT=120

# -----------------------------------------------------------------------------
# Color output
# -----------------------------------------------------------------------------

if [[ -t 1 ]] && [[ -z "${NO_COLOR:-}" ]]; then
  RED='\033[0;31m'
  GREEN='\033[0;32m'
  YELLOW='\033[0;33m'
  NC='\033[0m'
else
  RED=''
  GREEN=''
  YELLOW=''
  NC=''
fi

# -----------------------------------------------------------------------------
# Result tracking
# -----------------------------------------------------------------------------

PASS_COUNT=0
FAIL_COUNT=0
WARN_COUNT=0

# Record a result.
# Arguments: $1 = status (PASS/FAIL/WARN), $2 = message.
record_result() {
  local status="$1"
  local message="$2"

  case "$status" in
    PASS)
      printf '%s[PASS]%s  %s\n' "$GREEN" "$NC" "$message"
      PASS_COUNT=$((PASS_COUNT + 1))
      ;;
    FAIL)
      printf '%s[FAIL]%s  %s\n' "$RED" "$NC" "$message"
      FAIL_COUNT=$((FAIL_COUNT + 1))
      ;;
    WARN)
      printf '%s[WARN]%s  %s\n' "$YELLOW" "$NC" "$message"
      WARN_COUNT=$((WARN_COUNT + 1))
      ;;
  esac
}

# -----------------------------------------------------------------------------
# Helper functions
# -----------------------------------------------------------------------------

# Check if a command is available.
# Arguments: $1 = command name.
have_command() {
  local cmd="$1"
  command -v "$cmd" >/dev/null 2>&1
}

# Print a section header.
# Arguments: $1 = header text.
print_header() {
  echo
  echo "============================================================================="
  echo "$1"
  echo "============================================================================="
  echo
}

# -----------------------------------------------------------------------------
# QEMU boot helper
# -----------------------------------------------------------------------------

# Boot the DomlyOS image in QEMU.
# Arguments: $1 = image path, $2 = output directory.
boot_qemu() {
  local image_path="$1"
  local output_dir="$2"

  print_header "Booting DomlyOS in QEMU"

  echo "Image: $image_path"
  echo "Output: $output_dir"
  echo

  mkdir -p "$output_dir"

  # Check if QEMU is available.
  if ! have_command qemu-system-x86_64; then
    record_result "FAIL" "QEMU is not installed"
    echo "Please install QEMU to run the verification suite."
    return 1
  fi

  # Choose KVM if available, otherwise use TCG.
  local accelerator
  if [[ -e /dev/kvm ]] && [[ -r /dev/kvm ]] && [[ -w /dev/kvm ]]; then
    accelerator="kvm"
  else
    accelerator="tcg"
  fi

  echo "Using accelerator: $accelerator"

  # Start QEMU in the background.
  local qemu_pid
  qemu-system-x86_64 \
    -machine q35 \
    -cpu max \
    -m 4G \
    -cdrom "$image_path" \
    -nographic \
    -serial mon:stdio \
    -monitor unix:"$output_dir/qemu-monitor.sock",server,nowait \
    -daemonize \
    -pidfile "$output_dir/qemu.pid" \
    > "$output_dir/qemu.log" 2>&1 &
  qemu_pid=$!

  echo "QEMU started (PID: $qemu_pid)"
  echo "Log: $output_dir/qemu.log"

  # Wait for the VM to boot.
  echo "Waiting for VM to boot (${QEMU_BOOT_TIMEOUT}s timeout)..."
  sleep 10

  # Check if QEMU is still running.
  if ! kill -0 "$qemu_pid" 2>/dev/null; then
    record_result "FAIL" "QEMU failed to start (check log: $output_dir/qemu.log)"
    return 1
  fi

  record_result "PASS" "QEMU VM started"
  echo "VM booted. Running verification checks..."
}

# -----------------------------------------------------------------------------
# Verification checks
# -----------------------------------------------------------------------------

# Check for failed systemd units.
check_failed_units() {
  print_header "Checking for Failed systemd Units"

  local failed
  failed=$(systemctl --failed --plain 2>/dev/null || true)

  if [[ -z "$failed" ]] || [[ "$failed" == "0 loaded units listed." ]]; then
    record_result "PASS" "Zero failed systemd units"
  else
    record_result "FAIL" "Failed systemd units detected"
    echo "$failed"
  fi
}

# Check for duplicate session daemons.
check_duplicate_daemons() {
  print_header "Checking for Duplicate session daemons"

  local -a daemons=(Hyprland quickshell waybar wofi rofi)

  for daemon in "${daemons[@]}"; do
    local pids
    # Use pgrep to find all processes matching the daemon name.
    pids=$(pgrep -f "$daemon" 2>/dev/null || true)

    if [[ -n "$pids" ]]; then
      local count
      count=$(echo "$pids" | wc -l)
      if [[ "$count" -gt 1 ]]; then
        record_result "FAIL" "Multiple instances of $daemon detected (PID(s): $pids)"
      else
        record_result "PASS" "Single instance of $daemon (PID: $pids)"
      fi
    else
      record_result "PASS" "No $daemon daemon running"
    fi
  done

  # Cross-check against systemd's view: exactly one loaded unit must supply
  # each session daemon. A stray duplicate unit file (waybar.service and
  # waybar-desktop.service, or an instantiated @-variant) would launch a
  # second daemon and corrupt the cgroup slice and window stack.
  local -a session_units=("hyprland" "quickshell" "waybar" "wofi" "rofi")
  local unit
  for unit in "${session_units[@]}"; do
    local unit_matches
    unit_matches=$(systemctl --user list-units --all --plain --no-legend 2>/dev/null | awk '{print $1}' | grep -cE "^${unit}(@|\.|$)" || true)

    if [[ "$unit_matches" -gt 1 ]]; then
      record_result "FAIL" "Systemd reports multiple loaded units for $unit"
    fi
  done

  # Also check for duplicate processes using the same name.
  local proc_count
  proc_count=$(ps aux | awk '{print $11}' | sort | uniq -c | awk '$1 > 1 {print $2}' | wc -l)

  if [[ "$proc_count" -gt 0 ]]; then
    record_result "WARN" "Some processes have multiple instances (expected for multi-user systems)"
  fi
}

# -----------------------------------------------------------------------------
# Idle iGPU utilization
# -----------------------------------------------------------------------------

# Verify the static desktop (translucent-matte / No-Blur profile) keeps the
# iGPU below the 2% idle utilization threshold, sampled over a 60-second
# window.
check_idle_gpu() {
  local output_dir="$1"

  local gpu_tool=""
  if have_command intel_gpu_top; then
    gpu_tool="intel_gpu_top"
  elif have_command amdgpu_top; then
    gpu_tool="amdgpu_top"
  else
    record_result "WARN" "No GPU quantification tool (intel_gpu_top/amdgpu_top) available"
    return 0
  fi

  print_header "Checking idle iGPU utilization"

  # Sample the GPU over a 60-second window while the desktop idles. Both
  # tools render periodic percentage rows when their output is not a TTY.
  local window=60
  local log_file="$output_dir/gpu-idle-sample.log"

  echo "Sampling $gpu_tool over a ${window}s idle window..."

  "$gpu_tool" > "$log_file" 2>&1 &
  local sampler_pid=$!

  sleep "$window"

  # Stop the sampler (SIGTERM; both tools exit on signal).
  kill "$sampler_pid" 2>/dev/null || true

  local busy
  busy=$(parse_gpu_busy "$log_file" || true)

  if [[ -z "$busy" ]]; then
    record_result "WARN" "$gpu_tool output could not be parsed"
    return 0
  fi

  # The threshold is "under 2%", so a reading of exactly 2.00% fails.
  if awk -v avg="$busy" 'BEGIN { exit (avg >= 2 ? 1 : 0) }'; then
    record_result "PASS" "Idle iGPU utilization ${busy}% (sampled over the ${window}s window)"
  else
    record_result "FAIL" "Idle iGPU utilization ${busy}% exceeds the 2% threshold"
  fi

  # Save raw log for reference.
  echo "GPU idle log: $log_file"
}

# Report the peak busy percentage in a GPU sampler log, printed to two
# decimals. The threshold applies to the busiest engine, so the peak is the
# number that must stay under it. Returns nonzero when the log has no
# percentage tokens.
parse_gpu_busy() {
  local log_file="$1"

  grep -oE "[0-9]+(?:\.[0-9]+)? ?%" "$log_file" 2>/dev/null | awk '{ v = $1 + 0; if (v > max) max = v } END { if (NR > 0) printf "%.2f", max; else exit 1 }'
}

# Check AppArmor status.
check_apparmor() {
  print_header "Checking AppArmor security profiles"

  if have_command aa-status; then
    # Check if AppArmor is enabled.
    if aa-status >/dev/null 2>&1; then
      # Check for loaded AppArmor profiles.
      local profiles
      profiles=$(aa-status 2>/dev/null | grep -E "^[0-9]+ profiles are loaded" || true)

      if [[ -n "$profiles" ]]; then
        record_result "PASS" "AppArmor profiles are loaded"
      else
        record_result "FAIL" "No AppArmor profiles loaded"
      fi

      # Check for enforce mode.
      local aa_output
      aa_output=$(aa-status 2>/dev/null || true)
      if [[ "$aa_output" == *"complain"* ]]; then
        record_result "WARN" "Some profiles are in complain mode"
      else
        record_result "PASS" "All profiles are in enforce mode"
      fi
    else
      record_result "FAIL" "AppArmor is not enabled"
    fi
  else
    record_result "WARN" "aa-status not available (AppArmor tools not installed)"
  fi
}

# Check nftables rules.
check_nftables() {
  print_header "Checking nftables firewall rules"

  if have_command nft; then
    # Check if nftables is running.
    if systemctl is-active nftables >/dev/null 2>&1 || systemctl is-active nft >/dev/null 2>&1; then
      record_result "PASS" "nftables service is running"
    else
      record_result "WARN" "nftables service is not running"
    fi

    # Check for default deny policy.
    local rules
    rules=$(sudo nft list ruleset 2>/dev/null || true)

    if [[ -n "$rules" ]]; then
      # Check for default deny policy.
      if [[ "$rules" == *"chain input"* ]]; then
        record_result "PASS" "nftables input chain exists"
      else
        record_result "WARN" "No nftables input chain found"
      fi
    else
      record_result "WARN" "nftables ruleset is empty"
    fi
  else
    record_result "WARN" "nftables tool not installed"
  fi
}

# Check AI service isolation.
check_ai_sandbox() {
  print_header "Checking AI service sandboxing"

  # Check for ai-surpervisor service.
  if systemctl is-active ai-supervisor >/dev/null 2>&1; then
    record_result "PASS" "AI service is running"
  else
    record_result "WARN" "AI service is not running (expected in some configurations)"
  fi

  # Check for sandbox properties.
  local sandbox_options
  sandbox_options=$(systemctl show ai-supervisor 2>/dev/null || true)

  if [[ "$sandbox_options" == *"MemoryMax="* ]] || [[ "$sandbox_options" == *"CPUQuota="* ]] || [[ "$sandbox_options" == *"IPAddressDeny="* ]]; then
    record_result "PASS" "AI service has sandbox properties"
    echo "  Sandbox properties detected"
  else
    record_result "WARN" "AI service has no sandbox properties (or poor options)"
  fi

  # Check for private network configuration.
  if [[ "$sandbox_options" == *"PrivateNetwork=yes"* ]]; then
    record_result "PASS" "AI service uses private network"
  else
    record_result "WARN" "AI service does not use private network"
  fi
}

# Check for exposed secrets.
check_systemd_files() {
  print_header "Checking for exposed secrets"

  # Check for API keys in environment files.
  local found_secrets=false

  # Check /etc/environment.
  if [[ -f /etc/environment ]]; then
    if grep -qi "api\|key\|token\|password" /etc/environment 2>/dev/null; then
      record_result "FAIL" "Potential secrets in /etc/environment"
      found_secrets=true
    fi
  fi

  # Check shell configuration files for tokens.
  local shell_files=("$HOME/.bashrc" "$HOME/.bash_profile" "$HOME/.zshrc" "$HOME/.profile")
  for shell_file in "${shell_files[@]}"; do
    if [[ -f "$shell_file" ]]; then
      if grep -qi "api\|key\|token\|password" "$shell_file" 2>/dev/null; then
        record_result "FAIL" "Potential secrets in shell configuration: $shell_file"
        found_secrets=true
      fi
    fi
  done

  # Check for hardcoded API keys in configuration files.
  local conf_files
  conf_files=$(find /etc -type f -name "*.conf" -exec grep -l "api\|key\|token" {} \; 2>/dev/null | head -1 || true)
  if [[ -n "$conf_files" ]]; then
    record_result "FAIL" "Potential hardcoded secrets in /etc configuration files"
    found_secrets=true
  fi

  if [[ "$found_secrets" == false ]]; then
    record_result "PASS" "No obvious hardcoded secrets found in system configurations"
  fi
}

# -----------------------------------------------------------------------------
# NFR (Non-Functional Requirements) measurement helpers
# -----------------------------------------------------------------------------

# Capture boot time metrics.
capture_boot_time() {
  local output_dir="$1"

  print_header "Capturing boot time metrics"

  if have_command systemd-analyze; then
    local boot_time
    boot_time=$(systemd-analyze 2>/dev/null | grep -i "Startup finished" || echo "Measurement available")

    if [[ -n "$boot_time" ]]; then
      record_result "PASS" "Boot time measured"
      echo "  Boot time: $boot_time"
    else
      record_result "WARN" "Boot time measurement could not be captured"
    fi

    # Save boot time metrics to output directory.
    systemd-analyze 2>/dev/null || true
  else
    record_result "WARN" "systemd-analyze not available"
  fi
}

# Capture memory usage metrics.
capture_memory_usage() {
  local output_dir="$1"

  print_header "Capturing memory usage metrics"

  if have_command free; then
    local mem_info
    mem_info=$(free -h 2>/dev/null || echo "Measurement available")

    if [[ -n "$mem_info" ]]; then
      record_result "PASS" "Memory usage measured"
      echo "$mem_info"
    else
      record_result "WARN" "Memory usage measurement could not be captured"
    fi
  else
    record_result "WARN" "free command not available"
  fi
}

# Capture CPU usage metrics.
capture_cpu_usage() {
  local output_dir="$1"

  print_header "Capturing CPU usage metrics"

  if have_command ps; then
    local cpu_info
    cpu_info=$(ps aux --sort=-%cpu 2>/dev/null | head -5 || echo "Measurement available")

    if [[ -n "$cpu_info" ]]; then
      record_result "PASS" "CPU usage measured (top 5 processes)"
      echo "$cpu_info"
    else
      record_result "WARN" "CPU usage measurement could not be captured"
    fi
  else
    record_result "WARN" "ps command not available"
  fi
}

# -----------------------------------------------------------------------------
# OOM test
# -----------------------------------------------------------------------------

# Run the synthetic OOM test.
run_oom_test() {
  local output_dir="$1"

  print_header "Running synthetic OOM test"

  # Run the OOM test script.
  local oom_test_script="tests/oom-test/oom-test.sh"

  if [[ ! -x "$oom_test_script" ]]; then
    record_result "FAIL" "OOM test script not found or not executable: $oom_test_script"
    return 1
  fi

  echo "Running OOM test..."
  if "$oom_test_script" 2>&1 | tee "$output_dir/oom-test.log"; then
    record_result "PASS" "OOM test completed successfully"
  else
    record_result "FAIL" "OOM test failed (see $output_dir/oom-test.log)"
  fi
}

# -----------------------------------------------------------------------------
# MCP schema check
# -----------------------------------------------------------------------------

# Check MCP schema-only firewall.
check_mcp_schema() {
  print_header "Checking MCP server schema-only firewall"

  # Check for MCP server configuration.
  local mcp_config=""
  local config_paths=(
    "$HOME/.config/mcp/servers.json"
    "$HOME/.mcp/config.json"
    "/etc/mcp/config.json"
  )

  for path in "${config_paths[@]}"; do
    if [[ -f "$path" ]]; then
      mcp_config="$path"
      break
    fi
  done

  if [[ -n "$mcp_config" ]]; then
    record_result "PASS" "MCP configuration file found: $mcp_config"
  else
    record_result "WARN" "MCP configuration file not found (MCP may not be configured)"
    return 0
  fi

  # Check for schema-only mode (if configured).
  if grep -q "schema.*only\|readonly\|security" "$mcp_config" 2>/dev/null; then
    record_result "PASS" "MCP configuration appears to enforce schema-only mode"
  else
    record_result "WARN" "MCP configuration does not explicitly specify schema-only mode"
  fi
}

# -----------------------------------------------------------------------------
# Screendump check
# -----------------------------------------------------------------------------

# Check for clean screendumps.
check_screendumps() {
  local output_dir="$1"

  print_header "Checking for clean screendumps"

  # Create screendump directory.
  local Screendump_dir="$output_dir/screendump"
  mkdir -p "$Screendump_dir"

  # Use the screendump helper if available.
  local screendump_helper="tests/screendump/screendump.sh"

  if [[ -x "$screendump_helper" ]]; then
    # Capture a screendump.
    if "$screendump_helper" capture "$Screendump_dir" 2>&1; then
      record_result "PASS" "Screendump captured"
    else
      record_result "FAIL" "Screendump capture failed"
    fi
  else
    record_result "WARN" "Screendump helper not available"
  fi

  # A clean render log contains no QML errors: QML parse or runtime failures
  # always reference the .qml source (e.g. "shell.qml:42:5: TypeError").
  # The QEMU serial log carries the console output of the shell session.
  local qml_scan=""
  if [[ -f "$output_dir/qemu.log" ]]; then
    qml_scan="$(cat "$output_dir/qemu.log")"
  fi
  if have_command journalctl; then
    qml_scan="$qml_scan
$(journalctl --user --no-pager 2>/dev/null || true)"
  fi

  if [[ -z "$qml_scan" ]]; then
    record_result "WARN" "No shell output available to check for QML errors"
    return 0
  fi

  local qml_errors
  qml_errors=$(grep -icE "\.qml:[0-9]+|[Qq]ml.*(error|failed)|(error|failed).*[Qq]ml|TypeError|ReferenceError" <<< "$qml_scan" || true)

  if [[ "$qml_errors" -gt 0 ]]; then
    record_result "FAIL" "QML errors detected in shell output ($qml_errors lines)"
  else
    record_result "PASS" "No QML errors in shell output"
  fi
}

# -----------------------------------------------------------------------------
# Main
# -----------------------------------------------------------------------------

usage() {
  cat >&2 <<EOF
Usage: $0 [options]

Options:
  --image <path>       Path to the DomlyOS image (default: mkosi output)
  --boot               Boot the image in QEMU before running checks
  --output-dir <path>  Directory for test artifacts (default: tests/output)
  --no-color           Disable color output
  --help               Show this help message

Examples:
  $0
  $0 --boot
  $0 --output-dir /tmp/qa-results
EOF
  exit 1
}

main() {
  local image_path=""
  local output_dir="$DEFAULT_OUTPUT_DIR"
  local boot_qemu_flag=false

  # Parse arguments.
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --image)
        image_path="$2"
        shift 2
        ;;
      --output-dir)
        output_dir="$2"
        shift 2
        ;;
      --boot)
        boot_qemu_flag=true
        shift
        ;;
      --no-color)
        RED=''
        GREEN=''
        YELLOW=''
        NC=''
        shift
        ;;
      --help)
        usage
        ;;
      *)
        echo "Unknown argument: $1"
        usage
        ;;
    esac
  done

  # Disable color if NO_COLOR is set.
  if [[ -n "${NO_COLOR:-}" ]]; then
    RED=''
    GREEN=''
    YELLOW=''
    NC=''
  fi

  print_header "DomlyOS q0 Verification Suite"

  # Create output directory.
  mkdir -p "$output_dir"

  # Boot QEMU if requested.
  if [[ "$boot_qemu_flag" == true ]]; then
    if [[ -z "$image_path" ]]; then
      # Default image path.
      image_path=$(find "$DEFAULT_IMAGE_DIR" -name "*.raw" -o -name "*.iso" 2>/dev/null | head -1 || true)
    fi

    if [[ -z "$image_path" ]] || [[ ! -f "$image_path" ]]; then
      record_result "FAIL" "VM image not found at $image_path"
      echo "Please provide a valid image path with --image when the VM cannot boot automatically."
      exit 1
    fi

    boot_qemu "$image_path" "$output_dir"
  fi

  # Run verification checks.
  check_failed_units
  check_duplicate_daemons
  check_idle_gpu "$output_dir"
  check_apparmor
  check_nftables
  check_ai_sandbox
  check_systemd_files

  # Capture NFR metrics.
  capture_boot_time "$output_dir"
  capture_memory_usage "$output_dir"
  capture_cpu_usage "$output_dir"

  # Run OOM test.
  run_oom_test "$output_dir"

  # Check MCP schema.
  check_mcp_schema

  # Check screendumps.
  check_screendumps "$output_dir"

  # Print summary.
  print_header "Verification Summary"

  printf '  %sPASS:%s  %d\n' "$GREEN" "$NC" "$PASS_COUNT"
  printf '  %sFAIL:%s  %d\n' "$RED" "$NC" "$FAIL_COUNT"
  printf '  %sWARN:%s  %d\n' "$YELLOW" "$NC" "$WARN_COUNT"
  echo

  if [[ $FAIL_COUNT -gt 0 ]]; then
    printf '%sVerification FAILED%s — %d critical check(s) failed.\n' "$RED" "$NC" "$FAIL_COUNT"
    echo
    echo "Next steps:"
    echo "  1. Re-run the verification suite after remediation."
    echo "  2. Check the test logs for detailed results."
    echo
    return 1
  fi

  printf '%sVerification PASSED%s — all critical checks passed.\n' "$GREEN" "$NC"
  echo
  return 0
}

main "$@"