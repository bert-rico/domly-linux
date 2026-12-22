# ADR-004 to ADR-010: Advanced Architecture Decisions

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

This document covers advanced architecture decisions for DomlyOS.

---

## ADR-004: Schema-Only MCP Data Firewall (DomGate)

### Context

DomlyOS must allow AI agents and local LLMs to inspect data structures while
protecting sensitive data. Raw data access (SELECT queries, PII extraction)
must be controlled.

### Decision

`os-mcp-server` enforces a **SCHEMA_ONLY** mode by default:

| Allowed (Schema-Only) | Blocked (Requires Consent) |
|---|---|
| Table names | Raw SELECT row queries |
| Column data types | PII literal extraction |
| Row counts | Full table scans |
| Null ratios | Cross-database joins |
| Structural EXPLAIN plans | Time-bounded sampling |

**Implementation:**
- Agents may inspect table names, column data types, row counts, null ratios,
  and structural EXPLAIN plans.
- Raw SELECT row queries or PII literal extraction are blocked unless the user
  grants time-bounded table/file consent via polkit.

### Consequences

**Positive:**
- **Privacy:** Raw data protected by default.
- **Compliance:** Meets GDPR, HIPAA, PCI DSS requirements.
- **Control:** Users grant consent explicitly.

**Negative:**
- **Limitation:** Agents cannot access raw data without consent.
- **Complexity:** Additional polkit integration.

**Alternatives Considered:**
- **Full access by default:** Rejected (privacy violation).
- **No MCP access:** Rejected (limits usability).

---

## ADR-005: OOM-Resilient cgroup Slices

### Context

DomlyOS must ensure that the graphical session remains responsive during
analytical spikes. OOM (Out of Memory) conditions must be handled gracefully
without freezing the entire system.

### Decision

Workloads run across three cgroup slices:

| Slice | Purpose | Memory Limits |
|---|---|---|
| `session-shell.slice` | Hyprland, Quickshell, terminal | `ManagedOOMPreference=omit`, `MemoryLow=2G` |
| `data-workload.slice` | Notebooks, uv run, DuckDB, Podman | `ManagedOOMMemoryPressure=kill` |
| `ai-inference.slice` | llama-server | `OOMScoreAdjust=800` |

**Swap:**
- zram (zstd compression, capped at 8 GiB).
- Encrypted disk swap (LUKS2).

**GPU VRAM limits:**
- Combine leaf-cgroup dmem / nvidia-smi memory-limits.
- Explicit `domlyctl gpu claim` pre-job hook that unloads llama-server cleanly.

### Consequences

**Positive:**
- **Resilience:** OOM in one slice doesn't crash the entire system.
- **Isolation:** Each slice has its own memory limits.
- **Control:** Users can set memory limits per workload.

**Negative:**
- **Complexity:** Additional cgroup configuration.
- **Overhead:** Slight memory overhead for cgroup management.

**Alternatives Considered:**
- **No cgroup limits:** Rejected (system freeze risk).
- **Single slice for all:** Rejected (no isolation).

---

## ADR-006: Verified Boot & Dual A/B dm-verity

### Context

DomlyOS must ensure OS integrity and atomic updates. The system must be
cryptographically verified and support single-reboot rollback.

### Decision

mkosi and systemd-repart produce a GPT disk layout:

```
+------------------+
| EFI System Partition |
| (systemd-boot)      |
+------------------+
| /boot (xboot.data)   |
+------------------+
| /usr (dm-verity)     |
| (read-only)          |
+------------------+
| /etc, @var, @home    |
| (LUKS2 encrypted)    |
+------------------+
```

**Security features:**
- **dm-verity** — protected /usr partition.
- **LUKS2** — encrypted /etc, @var, @home.
- **A/B** — atomic updates with single-reboot rollback.
- **Signed UKI** — Unified Kernel Images with embedded root hashes.

### Consequences

**Positive:**
- **Integrity:** OS integrity is cryptographically verified.
- **Atomic updates:** Updates are atomic (A/B).
- **Rollback:** Single-reboot rollback.

**Negative:**
- **Complexity:** Additional boot chain configuration.
- **Storage:** Dual A/B partitions require 2x storage.

**Alternatives Considered:**
- **Single partition:** Rejected (no atomic updates).
- **No dm-verity:** Rejected (no integrity verification).

---

## ADR-007: Rootless Podman 5.x & Auto-CDI

### Context

DomlyOS must run containerized workloads (lakehouse pods, database services)
without requiring root access. GPU access must be auto-configured.

### Decision

Podman 5.x ships configured for rootless execution:

- **subuid/subgid** — user namespace mapping.
- **pasta** — network namespace isolation.
- **NVIDIA Container Toolkit (v1.18+)** with `nvidia-container-runtime.mode=cdi`.
- **Auto-refreshed CDI specs** via `nvidia-cdi-refresh.path/.service`.
- **Legacy OCI hook files removed** to avoid conflicts.

**Pod templates:**
- `postgres-pgvector` — PostgreSQL with pgvector extension (port 5432).
- `s3-minio` — S3-compatible object storage (port 9000).
- `iceberg-rest-catalog` — Iceberg REST catalog service (port 8181).

### Consequences

**Positive:**
- **Security:** No root access required.
- **Isolation:** Each pod runs in its own namespace.
- **Flexibility:** Easy to add new pod templates.

**Negative:**
- **Complexity:** Additional configuration (subuid/subgid, pasta).
- **Overhead:** Slight performance overhead for namespace isolation.

**Alternatives Considered:**
- **Docker:** Rejected (requires root, less secure).
- **No containers:** Rejected (limits usability).

---

## ADR-008: Adaptive Glass & iGPU Battery Guard

### Context

DomlyOS must provide a glassmorphic desktop experience while preserving battery
life on laptop hardware. Continuous refraction/blur shaders can hold integrated
GPUs awake even on static screens.

### Decision

Desktop panels use Hyprland dual-Kawase blur with **static backdrop caching**
(`new_optimizations = true`) and subtle QML specular borders on AC power.

**Adaptive blur switching:**

```mermaid
flowchart TD
    P[Power Source] --> Q{Battery?}
    Q -->|Yes| R[No-Blur Profile<br/>Translucent Matte]
    Q -->|No| S[Full Glass<br/>dual-Kawase blur]
    R --> T[Static backdrop caching<br/>No-Blur profile active]
    S --> U[Dynamic blur<br/>specular borders]
    T --> V[iGPU < 2% idle]
    U --> W[iGPU ~87% idle<br/>N100 test case]
```

**Mandatory behaviors:**
- **On AC power:** Full glassmorphic blur with static backdrop caching.
- **On battery / thermal saver / VM graphics:** High-contrast 'Translucent Matte (No-Blur)'
  profile to avoid continuous iGPU shader wakeups.
- **Static backdrop caching** via `new_optimizations = true`.
- **Automatic No-Blur switching** on battery or VM renderers (llvmpipe/virtio without virgl).

### Consequences

**Positive:**
- **Battery life:** Extended battery life on laptop.
- **Performance:** Reduced iGPU usage on static desktop.
- **User experience:** Adaptive blur based on power source.

**Negative:**
- **Complexity:** Additional configuration for adaptive blur.
- **Visual consistency:** Different visual experience on AC vs. battery.

**Alternatives Considered:**
- **Continuous blur:** Rejected (high iGPU usage, poor battery life).
- **No blur:** Rejected (poor visual experience).

---

## ADR-009: Declarative Monorepo Layout

### Context

DomlyOS must be built as a reproducible, plain-text Git monorepo. All
configuration must be declarative and version-controlled.

### Decision

The repository uses a declarative monorepo layout:

```
domlyos/
├── AGENTS.md                          # Agent instructions
├── Cargo.toml                       # Rust workspace
├── .claude/
│   ├── rules/                       # Path-scoped rules
│   ├── agents/                      # Specialist subagents
│   ├── skills/                      # Workflow skills
│   └── settings.json                # Hooks and enforcement
├── mkosi/
│   ├── mkosi.conf                   # Build configuration
│   ├── mkosi.repart/                # Partition layout
│   └── mkosi.postinst               # Post-install hooks
├── crates/
│   ├── domlyctl/                    # CLI & Config Compiler
│   ├── ai-supervisor/               # Inference Proxy
│   ├── os-mcp-server/              # Agent & Data Bridge
│   ├── data-quicklook/             # Columnar Inspector
│   └── first-boot/                 # Onboarding Wizard
├── config/
│   ├── hypr/                       # Hyprland Lua config
│   ├── quickshell/                 # Quickshell QML
│   └── themes/                     # Declarative theme tokens
├── security/
│   ├── apparmor/                   # AppArmor profiles
│   ├── nftables/                   # Network firewall
│   ├── polkit/                     # Privilege elevation rules
│   └── systemd/                    # Sandbox services
└── tests/
    ├── run-vm-qa.sh                # QEMU verification suite
    ├── oom-test/                   # Synthetic OOM test
    └── screendump/                 # Visual regression tests
```

**Key principles:**
- **All configuration is declarative** — no imperatives or procedural scripts.
- **Every artifact is structured** — use TOML/JSON/YAML for declarations.
- **Atomic changes** — all changes are approved and reviewed before merge.

### Consequences

**Positive:**
- **Reproducibility:** All builds are deterministic and reproducible.
- **Auditability:** All changes are tracked and reviewed.
- **Maintainability:** Human-readable declarations, single responsibility.

**Negative:**
- **Complexity:** Additional configuration layers.
- **Learning curve:** Users must understand declarative configuration.

**Alternatives Considered:**
- **Imperative scripts:** Rejected (not reproducible, hard to audit).
- **Single config file:** Rejected (monolithic, hard to maintain).

---

## ADR-010: Headless QEMU Verification Suite

### Context

DomlyOS must be verified before release. All changes must pass automated
verification in a headless QEMU environment.

### Decision

Every milestone shall pass `tests/run-vm-qa.sh` under `mkosi qemu`:

**Verification checklist:**
1. Zero failed systemd units and no duplicate session daemons.
2. Enforced AppArmor profiles, default-deny nftables, loopback AI confinement.
3. Survival of Hyprland/Quickshell during synthetic OOM allocation.
4. Schema-Only MCP rejection of mock PII row queries.
5. Clean QEMU screendump renders without QML errors.

**Test suite:**
```bash
# Run QEMU verification suite
tests/run-vm-qa.sh
```

**Verification components:**
- **systemd unit tests** — check for failed units.
- **AppArmor tests** — verify profile enforcement.
- **nftables tests** — verify firewall rules.
- **OOM tests** — verify slice isolation.
- **MCP tests** — verify Schema-Only firewall.
- **screendump tests** — verify visual regression.

### Consequences

**Positive:**
- **Reliability:** All changes are verified before release.
- **Confidence:** Automated verification catches regressions.
- **Speed:** Fast feedback loop (sub-2-second QML hot-reloading).

**Negative:**
- **Complexity:** Additional test infrastructure.
- **Overhead:** QEMU verification adds build time.

**Alternatives Considered:**
- **Manual testing:** Rejected (slow, error-prone).
- **No verification:** Rejected (risk of regressions).

---

## References

- [DomlyOS Architecture](../architecture/architecture.md)
- [DomlyOS Security](../security/README.md)
- [DomlyOS Developer Guide](../guides/developer-guide.md)

---

**Compiled with ☕ and Overfitted to Perfection By Bert Rico**

*Data & On-device Models, Locally Yours — because your data deserves respect.*