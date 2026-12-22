# DomlyOS — Build Plan

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

Status: **v1.0 — Draft**
Date: December 19, 2026
Base OS: Debian 13 ("trixie") + trixie-backports

This is the phased build plan for taking DomlyOS from an empty repository to a
shippable MVP. Each phase produces a coherent, verifiable increment. The
companion [TODO](./TODO.md) tracks the concrete tasks per phase.

---

## 1. Vision and Goals

**Build the world's best and secure data engineering and data analytics OS.**

DomlyOS is a secure, local-first, cryptographically verified Debian 13
distribution engineered for data engineering, data science, and agentic
development. It delivers a cohesive, single-process glassmorphic experience on
a hardened foundation, addressing five systemic gaps on standard Linux data
workstations:

1. **Instant OS-level inspection** of Parquet, Arrow, DuckDB, and Iceberg files.
2. **OOM-isolated systemd slices** that keep the graphical session responsive
   during analytical spikes.
3. **GPU VRAM arbitration** between local LLMs and CUDA/ROCm jobs.
4. **SOPS + age in-memory secret injection** with a Schema-Only MCP Data Firewall.
5. **Zero-touch rootless GPU containers** with auto-refreshed CDI specifications.

The entire distribution is treated as a reproducible, plain-text Git monorepo
built with `mkosi` and iterated via Claude Code inside a fast
build-boot-inspect QEMU harness.

---

## 2. MVP Definition

The MVP ("DomlyOS 1.0 Prism") is a bootable, installable image that satisfies
all six functional requirement domains at a working level:

| Domain | MVP bar |
|---|---|
| **REQ-BASE** | Boots on UEFI x86_64 with verified boot, dm-verity `/usr`, LUKS2 persistence, and A/B rollback. |
| **REQ-UI** | Glassmorphic Hyprland + Quickshell session with launcher, dock, top bar, Compute Pill, lock screen, and polkit dialog. |
| **REQ-SEC** | Enforced AppArmor, default-deny nftables, polkit-gated elevation, and SOPS + age in-memory secret injection. |
| **REQ-AI** | Lazy-loaded `ai-supervisor` on loopback with idle unload and hardware-fitted GGUF recommendations. |
| **REQ-DATA** | Space-bar Quick Look over columnar files, SQL TUI, reactive notebooks, and rootless lakehouse pods. |
| **REQ-DEV** | Reproducible `mkosi` build, headless QEMU verification suite, and deterministic hooks. |

**Non-goals for MVP** (deferred post-1.0): custom Wayland compositor or LLM
tensor engine, legacy X11 session, 32-bit x86 target, executable third-party
theme scripts.

---

## 3. Phase Breakdown

The build is organized into nine phases (Phase 0–8). Each phase has a **goal**, **scope**,
**deliverables**, and **exit criteria** that must pass before the next phase
begins. Phases are strictly sequential where a dependency exists (e.g., the
build harness must exist before any image can be verified).

### Phase 0 — Monorepo & Build Harness

**Goal:** A reproducible, declarative monorepo that builds a bootable Debian 13
base image and verifies it headlessly in QEMU.

**Scope:**
- Git repository layout per [ADR-009](./adr/ADR-004-010-advanced-architecture.md):
  `mkosi/`, `crates/`, `config/`, `security/`, `tests/`, `.claude/`.
- `AGENTS.md` with permanent OS invariants, mkosi commands, and privilege rules.
- Path-scoped `.claude/rules/` (QML 0.3, Hyprland 0.55 Lua, Rust security
  invariants, DEB822 pinning).
- `.claude/skills/` workflow skills: `/build-vm`, `/test-vm`, `/security-audit`,
  `/add-theme`.
- Five specialist subagents: os-builder, glass-ui, rust-core, sec-auditor,
  vm-qa.
- Deterministic `.claude/settings.json` hooks: `cargo clippy --workspace -- -D
  warnings`, `qmllint`, `shellcheck`, secret scanners, and the Secure Boot
  key-path block.
- `mkosi/mkosi.conf` for Debian 13 + trixie-backports (Linux 7.0+ kernel,
  Hyprland 0.55.2+, Quickshell 0.3.0+).
- Headless QEMU harness (`tests/run-vm-qa.sh`) with the build-boot-inspect
  loop and virtiofsd live directory sharing.

**Deliverables:**
- Bootable base image via `mkosi build`.
- Headless QEMU boot to a login prompt with zero failed systemd units.
- CI pipeline running clippy, qmllint, shellcheck, and secret scans.

**Exit criteria:**
- `mkosi build` produces a bootable image on a clean host.
- `mkosi qemu` boots to a login prompt with zero failed units.
- No duplicate session daemons (verified by `systemctl --user list-units` and
  a process-collision check in `tests/run-vm-qa.sh`).
- Incremental iteration latency < 2 s live QML/Lua via virtiofsd; < 30 s
  cached mkosi repack.

---

### Phase 1 — Verified Bootable Base

**Goal:** A cryptographically verified, immutable base OS with secure boot,
atomic updates, and hardware enablement.

**Scope:**
- GPT disk layout per [ADR-006](./adr/ADR-004-010-advanced-architecture.md):
  (1) EFI System Partition running systemd-boot with ukify-signed Unified
  Kernel Images; (2) `/boot` (xboot.data) partition; (3) dual A/B read-only
  dm-verity `/usr` partitions protected by root hashes embedded in the signed
  UKI; (4) LUKS2-encrypted Btrfs persistent volume (`/etc`, `@var`, `@home`)
  with optional TPM 2.0 PCR sealing and passphrase fallback.
- `systemd-repart` partition generation and `mkosi.postinst` for unit hygiene.
- DEB822 `.sources` files with trixie-backports at standard APT priority (100)
  and explicit APT pins for `linux-image-amd64` / `linux-image-arm64` from the
  7.0+ backports series (for GPU VRAM cgroup accounting — verify available
  interfaces against kernel documentation).
- Backports user-unit hygiene: omit or globally mask
  `/etc/systemd/user/graphical-session.target.wants/` symlinks for
  `hyprpaper.service`, `hypridle.service`, `hyprpolkitagent.service`, and
  `hyprsunset.service`.
- GPU & Secure Boot driver matrix: AMD (amdgpu) and Intel (xe / i915) Mesa
  Vulkan/OpenGL stacks out of the box; opt-in signed systemd-sysext NVIDIA
  driver image with guided `mokutil` MOK enrollment during first boot.
- nftables default-deny inbound on external interfaces.
- zram (zstd, capped at 8 GiB) paired with encrypted disk swap.

**Deliverables:**
- Verified boot chain: signed UKI, read-only dm-verity `/usr`, LUKS2 Btrfs
  persistence, dual A/B atomic updates with single-reboot rollback.
- Base package set: Hyprland 0.55.2+, Quickshell 0.3.0+, kernel 7.0+,
  DuckDB 2.0.0, Podman 5.x, ntpd-rs 1.4+, sudo (standard, until sudo-rs
  0.2.13+ passes CI).

**Exit criteria:**
- Verified boot works: dm-verity active, LUKS2 encrypted, A/B rollback tested.
- Cold boot to graphical login < 8 seconds from UEFI handoff on NVMe.
- Idle system RAM (desktop ready, AI unloaded) 550–850 MB total system RSS.
- Zero failed systemd units after boot.

---

### Phase 2 — Glassmorphic Desktop Shell

**Goal:** A single-process QML shell with macOS-inspired frosted-glass
ergonomics and Omarchy-class keyboard velocity.

**Scope:**
- Hyprland 0.55.2+ configured via modular Lua scripts: `hyprland.lua`,
  `bindings.lua`, `monitors.lua`, `rules.lua`.
- Single Quickshell 0.3.0+ process rendering the top bar, floating dock,
  Super+Space Spotlight-style launcher, notification center, OSDs, lock screen,
  and polkit authentication dialog.
- Instant workspace toggling (Super+Shift+F or top-bar mode switch) between
  Omarchy keyboard-driven tiling and macOS-familiar floating window management
  with 3-finger trackpad workspace swipes.
- Persistent top-bar Compute Pill: RAM pressure, GPU VRAM allocation, active
  GGUF model status, and a one-click "Evict AI VRAM" button.
- Adaptive glass & iGPU battery guard: Hyprland dual-Kawase blur with static
  backdrop caching (`new_optimizations = true`) and subtle QML specular borders
  on AC power. Automatic "Translucent Matte (No-Blur)" profile on battery
  power, thermal/power-saver profile, or software-rendered VM graphics
  (llvmpipe/virtio without virgl).
- Declarative data-only themes: strictly validated TOML/JSON token files
  (palette, typography, corner radius, blur level, wallpaper asset) compiled
  atomically by `domlyctl theme apply` into include-files for Quickshell,
  Hyprland, Foot/Ghostty, Neovim, Harlequin, btop, and Chromium without
  overwriting user-owned configuration overrides.

**Deliverables:**
- Working glassmorphic desktop session with all UI components.
- AC/battery adaptive blur switching.
- Floating/tiling toggle.
- Declarative theme system.

**Exit criteria:**
- Clean QEMU screendump renders of the shell without QML errors.
- Idle iGPU utilization on battery power < 2% on static desktop (No-Blur
  profile active), verified by `intel_gpu_top` / `amdgpu_top` sampled across a
  60-second idle window in `tests/run-vm-qa.sh`.
- No duplicate session daemons (verified by `systemctl --user list-units` and
  a process-collision check in `tests/run-vm-qa.sh`).

---

### Phase 3 — Control Plane & Secret Broker

**Goal:** A memory-safe Rust control plane with in-memory secret injection and
zero-plaintext credential governance.

**Scope:**
- **domlyctl** (CLI & Config Compiler): validates and compiles data-only
  TOML/JSON themes atomically across apps; orchestrates Btrfs snapshots, GPU
  VRAM claims, disposable Podman lakehouse templates, and SOPS/age in-memory
  secret injection.
- **SOPS + age** secret broker: `domlyctl secret exec -- <cmd>` decrypts
  project secrets directly into child-process environment memory without
  writing `.env` files to disk.
- Global Git pre-commit hooks and Claude Code edit hooks scan for and block
  plaintext cloud tokens, API keys, and database DSNs in repo files and MCP
  JSON configurations.
- Interactive privilege elevation routed through polkit rules with explicit
  action prompts.
- Network time sync via ntpd-rs (1.4+ from trixie); standard `sudo` remains
  the CLI default until sudo-rs 0.2.13+ (with sudoedit, NOEXEC:, and setuid
  verification) passes CI validation.

**Deliverables:**
- `domlyctl` CLI with 20 subcommands: `data init`, `secret exec`, `secret init`,
  `secret list`, `secret rotate`, `gpu claim`, `gpu release`, `gpu status`,
  `pod up`, `pod down`, `pod list`, `theme apply`, `ai recommend`, `ai install`,
  `ai list`, `ai remove`, `ai start`, `ai stop`, `ai idle-unload`,
  `system health`.
- Secret broker with in-memory injection, secret detection hooks
  (`scripts/secret-scan.sh`, `.claude/hooks/secret-scan.sh`), and append-only
  audit logging of all secret access.
- Polkit rules for elevation prompts.

**Exit criteria:**
- Secrets never touch disk as plaintext (verified by QEMU test that greps
  `/proc` and tmpfs after `domlyctl secret exec`).
- Custom daemon hardening score ≤ 2.0 numeric exposure score per custom
  service (`systemd-analyze security <unit>` automated CI threshold gate;
  parse the numeric score from output directly).
- All `domlyctl` subcommands functional.

---

### Phase 4 — Data-Native Stack

**Goal:** A complete data engineering and data science platform with
OOM-resilient slices and rootless GPU containers.

**Scope:**
- **data-quicklook** (Columnar Inspector): AppArmor-confined read-only worker
  invoked by Quickshell on Space-bar preview to extract schema types, row
  counts, row-group/file sizes, null percentages, min/max zone-map bounds, and
  a virtualized 50-row table preview from `.parquet`, `.arrow`, `.ipc`, `.csv`,
  `.jsonl`, `.duckdb`, DuckLake, and Apache Iceberg `metadata.json` files.
  CSV and JSONL parsing is provided by DuckDB's built-in readers.
- **Curated analytical & reactive stack**: DuckDB 2.0.0 (with offline-cached
  parquet, json, postgres, and ducklake extensions), Harlequin SQL TUI, uv,
  ruff, ty, and marimo.
- `domlyctl data init <dir>` scaffolds a locked `pyproject.toml` (uv +
  polars + duckdb + marimo), `.sops.yaml` template, and local marimo-pair +
  HTTP MCP configuration.
- **OOM-resilient slices & VRAM arbitration**: workloads run across three
  cgroup slices. Verify all properties against `systemd.resource-control(5)`
  and current kernel documentation before implementation (the "dmem" cgroup
  controller referenced in source requirements may not exist in mainline
  Linux):
  1. `session-shell.slice` (Hyprland, Quickshell, primary terminal) with
     `MemoryLow=2G` and appropriate `OOMPolicy=`.
  2. `data-workload.slice` (notebooks, uv run, DuckDB, Podman) with
     appropriate `OOMScoreAdjust=`.
  3. `ai-inference.slice` (llama-server) with `OOMScoreAdjust=800`.
- **Rootless Podman 5.x & auto-CDI**: subuid/subgid + pasta; NVIDIA Container
  Toolkit (v1.18+) with `nvidia-container-runtime.mode=cdi`, legacy OCI hook
  files removed, and `nvidia-cdi-refresh.path/.service` to maintain
  `/var/run/cdi/nvidia.yaml` across driver updates.
- `domlyctl pod up <template>` launches disposable local pods:
  `postgres-pgvector` (5432), `s3-minio` (9000), `iceberg-rest-catalog` (8181).
  All pod services are loopback-only (`127.0.0.1`) by default; any exposed
  endpoint requires TLS 1.2+ (target 1.3) with a stated rationale.
- **Tenant isolation & data classification** (non-negotiable invariants per
  AGENTS.md §7): lakehouse templates must include PII/PHI classification tags
  on tenant-owned columns, enforce Row-Level Security in the data layer
  (e.g., `postgres-pgvector` RLS policies), and configure private-bucket ACLs,
  versioning, and encryption for object storage (`s3-minio`). Access to tenant
  data is logged in the append-only audit log.
- **Observability**: all custom daemons emit structured logs (JSON to journald),
  export metrics for slice/VRAM/RAM budgets, and wire alerting rules on SLOs.

**Deliverables:**
- Glassmorphic Data Quick Look overlay (Domly Lens / Lylight).
- SQL TUI (Harlequin) and reactive notebooks (marimo-pair).
- Disposable rootless Podman lakehouse pods.

**Exit criteria:**
- Data Quick Look latency < 150 ms from Space keypress to first QML frame
  (100 MB local Parquet).
- Hyprland/Quickshell survive a synthetic OOM allocation inside
  `data-workload.slice`.
- Rootless Podman pods start and stop cleanly.

---

### Phase 5 — Local AI Runtime

**Goal:** A lazy-loaded, loopback-confined inference runtime with
hardware-fitted model recommendations.

**Scope:**
- **ai-supervisor** (Inference Proxy): binds `127.0.0.1:11434` (OpenAI-compatible
  `/v1` endpoints) and `/run/user/$UID/domly-ai.sock` while targeting < 8 MB
  idle RSS when unloaded. Upon receiving an inference request, it spawns
  llama-server in `ai-inference.slice`, buffers concurrent HTTP requests while
  polling `/health` until startup HTTP 503 responses clear, streams completions,
  and terminates llama-server after a configurable idle timeout (default: 5
  minutes).
- **Hardware-fitted GGUF catalog**: `domlyctl ai recommend` and first-boot setup
  inspect system RAM, iGPU shared memory aperture, CPU SIMD flags (AVX2,
  AVX-512, ARM NEON), and discrete GPU VRAM (Vulkan/CUDA/ROCm) to recommend
  GGUF quantization tiers that preserve at least 6–8 GiB of headroom for the
  desktop and analytical workloads.
- **GPU VRAM arbitration**: nvidia-smi/CDI-based VRAM limits (or verified
  cgroup interfaces from the Phase 4 research spike) with an explicit
  `domlyctl gpu claim` pre-job hook that unloads llama-server cleanly.
- **first-boot** (Onboarding Wizard): guides LUKS2/TPM2 enrollment, Secure Boot
  MOK enrollment (when NVIDIA sysext is selected), keyboard/layout selection
  (tiling vs. floating default), and hardware-fitted GGUF model selection.

**Deliverables:**
- `ai-supervisor` with HTTP 503 queue, idle unload, and VRAM release via
  nvidia-smi/CDI-based limits (or verified cgroup interfaces).
- `domlyctl ai recommend` and `domlyctl ai install`.
- First-boot onboarding wizard.

**Exit criteria:**
- Idle local AI standby overhead < 8 MB RSS; 0 MB GPU VRAM allocated prior to
  first prompt.
- Loopback confinement: `IPAddressDeny=any`, `IPAddressAllow=127.0.0.1 ::1`
  (or `PrivateNetwork=yes` over a Unix domain socket).
- No external network egress path for local inference workers.

---

### Phase 6 — Agent Integration & MCP Firewall

**Goal:** A typed, polkit-gated MCP bridge with a Schema-Only Data Firewall.

**Scope:**
- **os-mcp-server** (Agent & Data Bridge): exposes structured read-only MCP
  tools (`get_journal_errors`, `inspect_coredump`, `get_resource_pressure`,
  `search_os_manual`, `list_themes`).
- System-mutating tools (`propose_config_patch`, `switch_theme`, `manage_pod`)
  reject arbitrary shell strings, present a unified diff preview, and require
  interactive polkit approval prior to atomic application.
- **Schema-Only MCP Data Firewall (DomGate)**: `os-mcp-server` defaults to
  SCHEMA_ONLY mode. Agents and local LLMs may inspect metadata (table names,
  column data types, row counts, null ratios, structural EXPLAIN plans) but
  cannot access raw data without explicit user consent.

  | Allowed (Schema-Only) | Blocked (Requires Consent) |
  |---|---|
  | Table names | Raw SELECT row queries |
  | Column data types | PII literal extraction |
  | Row counts | Full table scans |
  | Null ratios | Cross-database joins |
  | Structural EXPLAIN plans | Time-bounded sampling |

- Raw data access requires the user to grant time-bounded table/file consent
  via polkit.

**Deliverables:**
- `os-mcp-server` with typed read-only and polkit-gated mutating tools.
- DomGate Schema-Only Data Firewall.

**Exit criteria:**
- Schema-Only MCP rejection of mock PII row queries (verified in QEMU).
- Polkit confirmation dialogs for any system mutation or PII data sampling.
- No arbitrary shell execution in `os-mcp-server`.

---

### Phase 7 — Security Hardening & Verification

**Goal:** Enforced, audited security across all planes with automated
verification.

**Scope:**
- **AppArmor profiles** (enforced) for: `llama-server`, `ai-supervisor`,
  `os-mcp-server`, and `data-quicklook` (limiting `data-quicklook` to
  read-only file descriptors only).
- **systemd sandboxing** for all custom units: `ProtectSystem=strict`,
  `ProtectHome=read-only` (or `true`), `NoNewPrivileges=yes`,
  `PrivateTmp=yes`, `ProtectKernelTunables=yes`,
  `SystemCallFilter=@system-service`.
- **nftables**: default-deny inbound traffic on external interfaces.
- **polkit rules** with explicit action prompts for interactive privilege
  elevation.
- **Append-only audit logging**: immutable or forward-protected journald storage
  (or `auditd`/`audispd` ruleset) covering secret access (`domlyctl secret exec`
  invocations and which keys were decrypted), MCP data access (schema-only vs
  consent-granted queries, with the consent grant's expiry), polkit elevation
  events, and system mutations. The QEMU suite verifies log entries are produced
  for each event class and that the log cannot be truncated by a confined
  service.
- **Audit cadence** per `docs/security/audit.md`: monthly/quarterly/annual
  audits covering all 10 monthly items (penetration testing, code review, log
  review, incident review, etc.) plus `scripts/security-audit.sh` with the
  four domain checklists (database, storage, network, secrets).
- **Headless QEMU verification suite**: every milestone passes
  `tests/run-vm-qa.sh` under `mkosi qemu` verifying:
  1. Zero failed systemd units and no duplicate session daemons.
  2. Enforced AppArmor profiles, default-deny nftables, loopback AI
     confinement, and active dm-verity.
  3. Survival of Hyprland/Quickshell during a synthetic OOM allocation inside
     `data-workload.slice`.
  4. Schema-Only MCP rejection of mock PII row queries.
  5. Clean QEMU screendump renders of the shell and Data Quick Look overlay
     without QML errors.

**Deliverables:**
- Enforced AppArmor profiles for all custom services.
- Automated QEMU verification suite.
- Append-only audit log covering secret access, MCP data access, polkit
  elevation, and system mutations.
- Security audit reports at monthly/quarterly/annual cadence (compliant /
  non-compliant checklist, security waiver requests, data-flow traces,
  vulnerability scans, security timeline, risk matrix) via
  `scripts/security-audit.sh` with the four domain checklists (database,
  storage, network, secrets).

**Exit criteria:**
- All security invariants enforced and verified (AppArmor, nftables, polkit,
  sandboxing, audit logging, TLS, tenant isolation, data classification).
- Custom daemon hardening score ≤ 2.0 numeric exposure score per custom
  service (`systemd-analyze security <unit>` automated CI threshold gate).
- All QEMU verification checks pass (including audit log integrity and
  per-rule nftables/polkit checks).

---

### Phase 8 — Release & Installer

**Goal:** A shippable, installable ISO with a guided first-boot experience.

**Scope:**
- USB installer packaging: `domlyos-1.0-prism.iso`.
- First-boot wizard (`first-boot` crate): language and keyboard selection,
  LUKS2/TPM2 enrollment, Secure Boot MOK enrollment (when NVIDIA sysext is
  selected), keyboard/layout selection (tiling vs. floating default), and
  hardware-fitted GGUF model selection.
- Release naming: **DomlyOS 1.0 "Prism"**.
- Documentation: getting-started, user guide, developer guide, operations
  runbook, troubleshooting runbook.

**Deliverables:**
- Installable ISO with first-boot wizard.
- Complete documentation set.
- Release notes and changelog.

**Exit criteria:**
- ISO installs successfully on reference hardware (4-core/8-thread x86_64,
  NVMe SSD, 16–32 GB RAM, integrated Intel/AMD graphics).
- First-boot wizard completes without errors.
- All documentation reviewed and published.

---

## 4. Dependencies & Sequencing

```
Phase 0 (Harness) ──► Phase 1 (Base OS) ──► Phase 2 (Shell)
                              │                    │
                              ▼                    ▼
                       Phase 3 (Control Plane) ◄──┘
                              │
                              ▼
                       Phase 4 (Data Stack)
                              │
                              ▼
                       Phase 5 (AI Runtime)
                              │
                              ▼
                       Phase 6 (MCP Firewall)
                              │
                              ▼
                       Phase 7 (Security Hardening)
                              │
                              ▼
                       Phase 8 (Release)
```

**Strict dependencies:**
- Phase 0 must complete before any image can be built or verified.
- Phase 1 (base OS) must complete before the desktop shell (Phase 2) can run.
- Phase 3 (control plane) must complete before the data stack (Phase 4) and AI
  runtime (Phase 5) can be orchestrated.
- Phase 7 (security hardening) must complete before release (Phase 8).

**Parallelizable work** (within a phase, or across independent subsystems):
- Rust crate development (domlyctl, ai-supervisor, os-mcp-server,
  data-quicklook, first-boot) can proceed in parallel once the workspace and
  hooks are in place.
- QML/Lua shell development can proceed in parallel with Rust control-plane
  development, provided the build harness (Phase 0) exists.

---

## 5. Key Engineering Risks & Mitigations

| Risk Area | Severity | Mitigation Strategy |
|---|---|---|
| **Agentic Convenience vs. Host Security** | High | Confine AI daemons via AppArmor and systemd directives, restrict llama-server to loopback sockets, prohibit arbitrary shell execution in os-mcp-server, and require polkit user confirmation for system diffs or PII sampling. |
| **NVIDIA Proprietary Drivers + Secure Boot** | Medium–High | Default Intel/AMD systems to zero-touch Secure Boot; package NVIDIA support as an explicit profile/sysext with automated first-boot mokutil MOK enrollment guidance and Podman 5.x CDI auto-refresh. |
| **trixie-backports Package Drift** | Medium | Pin tested package versions in DEB822 preferences/lockfiles and gate version bumps behind automated QEMU screendump and boot smoke tests before merging. |
| **Glassmorphic UI Polish & Micro-Interactions** | Medium | Use virtiofsd live mounts into QEMU for sub-2-second QML hot-reloading and pair automated screendump checks with human visual review of easing curves, typography, and contrast. |
| **GPU VRAM cgroup accounting** | Medium | The "dmem" cgroup controller referenced in source requirements may not exist in mainline Linux. Verify against current kernel documentation before building. Fallback: use `MemoryLow=`/`MemoryHigh=`/`MemoryMax=` for system RAM, `OOMPolicy=`/`OOMScoreAdjust=` for process priority, and nvidia-smi/CDI-based VRAM limits for GPU memory. Research spike required in Phase 4 to confirm available interfaces. |
| **NVIDIA VRAM Soft-Limit Eviction** | Medium | On NVIDIA GPUs, nvidia-smi memory-limits targets leaf cgroups as root and ignores cudaMallocManaged UVM; ai-supervisor must support explicit process unload on GPU claim (CUDA MPS v3 for soft-limit eviction). |

---

## 6. Timeline

The architecture baseline targets an **eight-week** delivery window across four
milestones. The nine-phase structure above maps onto those milestones:

| Phase | Architecture Milestone | Window |
|---|---|---|
| Phase 0 | M0 — Foundation | Week 1 |
| Phase 1 | M0 — Verified Bootable Base & Harness | Weeks 1–2 |
| Phase 2 | M1 — Glassmorphic Shell | Weeks 3–4 |
| Phase 3 | M1 — Rust domlyctl | Weeks 3–4 |
| Phase 4 | M2 — Data-Native Stack & OOM Slices | Weeks 5–6 |
| Phase 5 | M3 — Local AI Supervisor | Weeks 7–8 |
| Phase 6 | M3 — MCP Firewall | Weeks 7–8 |
| Phase 7 | M3 — Security Hardening | Weeks 7–8 |
| Phase 8 | M3 — ISO & Release | Weeks 7–8 |

Actual delivery windows vary with task dependency chains, hardware availability
for QEMU verification, and the learning curve of each subsystem. The eight-week
baseline assumes a developer with prior Linux distribution experience and access
to reference hardware (4-core/8-thread x86_64 CPU, NVMe SSD, 16–32 GB RAM,
integrated Intel/AMD graphics) for validation.

---

## 7. Non-Functional Targets

| Quality Attribute | Target Engineering Budget | Verification & CI Measurement Method |
|---|---|---|
| Cold Boot to Graphical Login | Typically < 8 seconds from UEFI handoff on NVMe | `systemd-analyze time` inside KVM / reference hardware boot |
| Idle System RAM (Desktop Ready, AI Unloaded) | Typically 550–850 MB total system RSS | `free -m` & `systemd-cgtop` measured 60 seconds after graphical login |
| Idle Local AI Standby Overhead (ai-supervisor) | Target < 8 MB RSS; 0 MB GPU VRAM allocated | `/proc/$PID/status` VmRSS & nvidia-smi/CDI VRAM query prior to first prompt |
| Idle iGPU Utilization on Battery Power | Target < 2% on static desktop (No-Blur profile active) | `intel_gpu_top` / `amdgpu_top` sampled across a 60-second idle window |
| Data Quick Look Latency (100 MB Local Parquet) | Target < 150 ms from Space keypress to first QML frame | Instrumented Rust worker timestamp to Quickshell frame-rendered signal |
| Custom Daemon Hardening Score | Target ≤ 2.0 numeric exposure score per custom service | `systemd-analyze security <unit>` automated CI threshold gate (parse numeric score from output directly) |
| Incremental Developer Iteration Latency | < 2 s live QML/Lua via virtiofsd; < 30 s cached mkosi repack | Timed build benchmark on Btrfs/XFS host using `mkosi.cache` |

---

## 8. References

- [Requirements](./requirements/requirements.md)
- [Architecture](./architecture/architecture.md)
- [ADRs](./adr/ADR-004-010-advanced-architecture.md) (consolidated ADR-004
  through ADR-010)
- [Developer Guide](./guides/developer-guide.md)
- [Operations Runbook](./runbooks/operations.md)
- [Troubleshooting Runbook](./runbooks/troubleshooting.md)

---

**Compiled with ☕ and Overfitted to Perfection By Bert Rico**

*Data & On-device Models, Locally Yours — because your data deserves respect.*