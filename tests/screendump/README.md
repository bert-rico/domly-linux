# DomlyOS — QEMU Screendump Visual Regression Helper

This directory contains a helper for capturing QEMU screendumps for visual
review and (optionally) comparing them against a baseline to detect visual
regressions.

## Purpose

The screendump helper captures the QEMU screen output and saves it for
review. This is useful for:

1. Verifying that the desktop session renders correctly.
2. Detecting visual regressions by comparing against a baseline.
3. Debugging QML/Lua configuration issues.

## Usage

```bash
# Capture a screendump.
tests/screendump/screendump.sh capture

# Capture a screendump to a specific directory.
tests/screendump/screendump.sh capture /tmp/screens

# Compare a current screendump against a baseline.
tests/screendump/screendump.sh compare /tmp/baseline /tmp/current
```

## Requirements

- A running QEMU instance with the monitor socket enabled.
- ImageMagick (for screendump comparison).

## References

- ADR-010 — Headless QEMU Verification Suite.
- docs/PLAN.md — QEMU harness section.