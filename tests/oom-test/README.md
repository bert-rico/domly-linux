# DomlyOS — Synthetic OOM Test

This directory contains a synthetic OOM (Out of Memory) test helper that
verifies the DomlyOS session survives an OOM condition inside the
`data-workload.slice` cgroup.

## Purpose

The test allocates memory inside the `data-workload.slice` cgroup with a
strict memory limit (`MemoryMax=`), which triggers the OOM killer. The test
then verifies that:

1. The memory-allocating process is OOM-killed (not the desktop session).
2. Hyprland and Quickshell are still running after the OOM condition.

This verifies the OOM-resilient cgroup slices described in ADR-005.

## Usage

```bash
# Run the OOM test with the default memory limit (512 MB).
tests/oom-test/oom-test.sh

# Run the OOM test with a custom memory limit.
tests/oom-test/oom-test.sh 1024
```

## References

- ADR-005 — OOM-Resilient cgroup Slices.
- docs/architecture/architecture.md — Four-plane architecture.
- docs/PLAN.md — Phase 4 OOM-resilient slices.