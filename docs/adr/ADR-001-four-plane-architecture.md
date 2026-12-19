# ADR-001: Four-Plane Privilege & Resource Model

## Context

DomlyOS is a secure, local-first data engineering and analytics OS. It must
balance:

- **High-velocity interactive graphics** — responsive desktop experience.
- **Untrusted data parsing** — Parquet, Arrow, DuckDB, Iceberg files.
- **Local LLM inference** — GGUF models on-device.
- **Immutable OS verification** — verified boot, dm-verity, LUKS2.

These workloads have different security requirements and resource needs. They
must run in isolated failure domains to prevent one workload from affecting others.

## Decision

DomlyOS partitions execution across **four privilege and resource planes**:

| Plane | Slice | Purpose |
|---|---|---|
| **Interactive Graphics** | `session-shell.slice` | Hyprland, Quickshell, terminal |
| **Untrusted Data Parsing** | `data-workload.slice` | Notebooks, DuckDB, Podman |
| **Local LLM Inference** | `ai-inference.slice` | llama-server |
| **Immutable OS Verification** | (boot chain) | mkosi, dm-verity, LUKS2, A/B |

### Plane Details

#### 1. Interactive Graphics (session-shell.slice)

- **Purpose:** High-velocity desktop experience.
- **Components:** Hyprland, Quickshell, primary terminal.
- **Memory:** `ManagedOOMPreference=omit`, `MemoryLow=2G`.
- **Security:** User session isolation, XWayland confinement.

#### 2. Untrusted Data Parsing (data-workload.slice)

- **Purpose:** Parse and inspect untrusted data files.
- **Components:** Notebooks, DuckDB, Podman.
- **Memory:** `ManagedOOMMemoryPressure=kill`.
- **Security:** AppArmor confinement, read-only file descriptors.

#### 3. Local LLM Inference (ai-inference.slice)

- **Purpose:** Run local GGUF models.
- **Components:** llama-server.
- **Memory:** `OOMScoreAdjust=800`.
- **Security:** Loopback confinement, no external network egress.

#### 4. Immutable OS Verification (boot chain)

- **Purpose:** Ensure OS integrity and atomic updates.
- **Components:** mkosi, dm-verity, LUKS2, A/B partitions.
- **Security:** Signed UKI, read-only /usr, encrypted /etc, @var, @home.

## Consequences

### Positive

- **Isolation:** Each workload runs in its own failure domain.
- **Security:** Untrusted data cannot affect the desktop session.
- **Reliability:** OOM in one slice doesn't crash the entire system.
- **Verification:** OS integrity is cryptographically verified.

### Negative

- **Complexity:** More moving parts to configure and maintain.
- **Overhead:** Additional systemd units and slice configuration.
- **Learning curve:** Users must understand slice management.

### Neutral

- **Performance:** Slight overhead from cgroup management.
- **Disk space:** Additional storage for isolated workspaces.

## Alternatives Considered

### Alternative 1: Single User Session

**Description:** Run all workloads in a single user session.

**Reasons not adopted:**
- No isolation between workloads.
- OOM in one workload crashes the entire session.
- Cannot enforce different security policies per workload.

### Alternative 2: Container-Based Isolation

**Description:** Run each workload in a separate container.

**Reasons not adopted:**
- Adds container overhead (CPU, memory, I/O).
- Complicates development workflow.
- Doesn't provide the same level of isolation as systemd slices.

### Alternative 3: Virtual Machine Isolation

**Description:** Run each workload in a separate VM.

**Reasons not adopted:**
- Excessive resource overhead.
- Slow startup times.
- Complex management.

## References

- [systemd.slice(5)](https://www.freedesktop.org/software/systemd/man/systemd.slice.html)
- [cgroups(7)](https://www.kernel.org/doc/html/latest/admin-guide/cgroup-v2.html)
- [DomlyOS Architecture](../architecture/architecture.md)

## Audit

- **Date:** 2026-12-19
- **Auditor:** AI systems-architect
- **Findings:** Architecture sound, isolation complete.