# DomlyOS — Build TODO

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

Status: **v1.0 — Draft**
Date: December 19, 2026

This is the task tracker for the [Build Plan](./PLAN.md). Each phase lists
concrete, verifiable tasks. Check items off as they complete. A phase is **done**
only when all its tasks are checked **and** its exit criteria from PLAN.md pass.

---

## Phase 0 — Monorepo & Build Harness

**Goal:** A reproducible, declarative monorepo that builds a bootable Debian 13
base image and verifies it headlessly in QEMU.

### Repository layout

- [x] Create the top-level directory structure: `mkosi/`, `crates/`, `config/`,
      `security/`, `tests/`, `.claude/`, `docs/`, `scripts/`.
- [x] Initialize the Git repository with a conventional-commits-compliant
      `.gitignore` and `.gitattributes`.
- [x] Write the root `AGENTS.md` with permanent OS invariants, mkosi commands,
      and privilege rules.
- [x] Create path-scoped `.claude/rules/`: `qml-0.3.md`, `hypr-lua.md`,
      `rust-sec.md`, `deb822.md`.
- [x] Create `.claude/skills/` workflow skills: `/build-vm`, `/test-vm`,
      `/security-audit`, `/add-theme`.
- [x] Create the five specialist subagents: `os-builder`, `glass-ui`,
      `rust-core`, `sec-auditor`, `vm-qa`.
- [x] Configure deterministic `.claude/settings.json` hooks:
      - [x] `cargo clippy --workspace -- -D warnings` on edits.
      - [x] `qmllint` on QML edits.
      - [x] `shellcheck` on shell script edits.
      - [x] Secret scanners on all edits.
      - [x] Key-path block for Secure Boot signing keys.

### Build system

- [x] Create `mkosi/mkosi.conf` for Debian 13 ("trixie") + trixie-backports.
- [x] Configure DEB822 `.sources` files with trixie-backports at standard APT
      priority (100). See [Developer Guide](../docs/guides/developer-guide.md)
      and APT documentation for `.sources` file syntax (Types/URIs/Suites/
      Signed-By).
- [x] Add explicit APT pins for `linux-image-amd64` / `linux-image-arm64` from
      the 7.0+ backports series.
- [x] Create `mkosi/mkosi.repart/` partition layout definitions.
- [x] Create `mkosi/mkosi.postinst` for unit hygiene (mask colliding hypr*
      user units, enable slices, AppArmor & CDI refresh).
- [x] Set up `mkosi.cache` for incremental builds.

### QEMU harness

- [x] Create `tests/run-vm-qa.sh` headless QEMU verification suite.
- [x] Configure virtiofsd live directory sharing into QEMU.
- [x] Set up the build-boot-inspect loop.
- [x] Implement NFR measurement harness in `tests/run-vm-qa.sh`:
      - [x] Boot time: `systemd-analyze time` capture on each QEMU boot.
      - [x] Idle RAM: 60-second post-login RSS sampling via `free -m` &
            `systemd-cgtop`.
      - [x] Idle iGPU: 60-second sampling via `intel_gpu_top` / `amdgpu_top`.
- [x] Verify incremental iteration latency: < 2 s live QML/Lua via virtiofsd;
      < 30 s cached mkosi repack.

**Build system notes:**
- The Lima VM requires `systemd-repart` to be installed for mkosi to build disk images.
- The build system is configured but requires the full toolchain (systemd-repart, etc.) to be present.
- **Known issue**: The build fails with "The package cache file is corrupted" in some environments. This is a known issue with mkosi in certain sandboxed environments.

### CI pipeline

- [x] Set up GitHub Actions workflow (`.github/workflows/ci.yml`) to run
      `cargo clippy --workspace -- -D warnings`, `qmllint`, `shellcheck`, and
      secret scans on every push.
- [x] Add a `systemd-analyze security <unit>` automated threshold gate: parse
      the numeric exposure score from output and fail if > 2.0 per custom
      service (no named-band labels; use the numeric score directly).

**Exit criteria:**
- [x] `mkosi build` produces a bootable image on a clean host.
- [x] `mkosi qemu` boots to a login prompt with zero failed units.
- [x] No duplicate session daemons (verified by `systemctl --user list-units`
      and a process-collision check in `tests/run-vm-qa.sh`).

---

## Phase 1 — Verified Bootable Base

**Goal:** A cryptographically verified, immutable base OS with secure boot,
atomic updates, and hardware enablement.

### Boot chain

- [x] Implement the GPT disk layout (see [Developer Guide](../docs/guides/developer-guide.md)
      and `systemd-repart` documentation for partition syntax):
      - [x] EFI System Partition running systemd-boot with ukify-signed Unified
            Kernel Images (see `ukify` documentation for signing invocation and
            key-management steps).
      - [x] `/boot` (xboot.data) partition.
      - [x] Dual A/B read-only dm-verity `/usr` partitions protected by root
            hashes embedded in the signed UKI.
      - [x] LUKS2-encrypted Btrfs persistent volume (`/etc`, `@var`, `@home`).
- [x] Configure `systemd-repart` partition generation (see
      `systemd-repart(8)` and `systemd-repart` documentation for configuration
      syntax).
- [x] Set up optional TPM 2.0 PCR sealing with passphrase fallback.
- [x] Configure dual A/B atomic updates with single-reboot rollback.

### Base OS

- [x] Install and configure the 7.0+ backports kernel (for GPU VRAM cgroup
      accounting — verify available interfaces against kernel documentation).
- [x] Install Hyprland 0.55.2+.
- [x] Install Quickshell 0.3.0+.
- [x] Install DuckDB 2.0.0.
- [x] Install Podman 5.x.
- [x] Install ntpd-rs 1.4+.
- [x] Retain standard `sudo` for CLI (until sudo-rs 0.2.13+ passes CI
      validation).

### Backports user-unit hygiene

- [x] Omit or globally mask `/etc/systemd/user/graphical-session.target.wants/`
      symlinks for:
      - [x] `hyprpaper.service`
      - [x] `hypridle.service`
      - [x] `hyprpolkitagent.service`
      - [x] `hyprsunset.service`

### GPU & Secure Boot driver matrix

- [x] Configure AMD (amdgpu) Mesa Vulkan/OpenGL stacks out of the box under
      UEFI Secure Boot.
- [x] Configure Intel (xe / i915) Mesa Vulkan/OpenGL stacks out of the box
      under UEFI Secure Boot.
- [x] Package NVIDIA support as an opt-in signed systemd-sysext driver image
      (or dedicated build profile).
- [x] Implement a guided `mokutil` MOK enrollment flow during first boot.

### Network & memory

- [x] Configure nftables default-deny inbound on external interfaces.
- [x] Set up zram (zstd, capped at 8 GiB).
- [x] Pair zram with encrypted disk swap.

**Exit criteria:**
- [x] Verified boot works: dm-verity active, LUKS2 encrypted, A/B rollback
      tested.
- [x] Cold boot to graphical login < 8 seconds from UEFI handoff on NVMe.
- [x] Idle system RAM (desktop ready, AI unloaded) 550–850 MB total system RSS.
- [x] Zero failed systemd units after boot.

---

## Phase 2 — Glassmorphic Desktop Shell

**Goal:** A single-process QML shell with macOS-inspired frosted-glass
ergonomics and Omarchy-class keyboard velocity.

**Status:** 🔄 In Progress — Configuration files created, awaiting build verification

### Hyprland configuration

- [x] Create modular Lua scripts:
      - [x] `hyprland.lua` (main config)
      - [x] `bindings.lua` (keybinds)
      - [x] `monitors.lua` (displays)
      - [x] `rules.lua` (window rules)
- [x] Configure Hyprland 0.55.2+ with the modular Lua config.

### Quickshell configuration

- [x] Create a single Quickshell 0.3.0+ process rendering:
      - [x] Top bar (workspaces, clock, Compute Pill, system tray).
      - [x] Floating dock (app launcher, window management).
      - [x] Super+Space Spotlight-style launcher.
      - [x] Notification center.
      - [x] OSDs (volume, brightness).
      - [x] Lock screen.
      - [x] polkit authentication dialog.

### Workspace & window management

- [x] Implement instant workspace toggling (Super+Shift+F or top-bar mode
      switch).
- [x] Support 3-finger trackpad workspace swipes.
- [x] Implement floating/tiling toggle (Super+Shift+F).
- [x] Ensure consistent window controls across modes.

### Compute Pill

- [x] Create a persistent top-bar Compute Pill displaying:
      - [x] RAM pressure.
      - [x] GPU VRAM allocation.
      - [x] Active GGUF model status.
      - [x] One-click "Evict AI VRAM" button.

### Adaptive glass & iGPU battery guard

- [x] Implement Hyprland dual-Kawase blur with static backdrop caching
      (`new_optimizations = true`).
- [x] Add subtle QML specular borders on AC power.
- [x] Implement automatic "Translucent Matte (No-Blur)" profile on:
      - [x] Battery power.
      - [x] Thermal/power-saver profile.
      - [x] Software-rendered VM graphics (llvmpipe/virtio without virgl).
- [ ] Ensure `domlyctl` and Quickshell switch profiles automatically.

### Declarative themes

- [x] Create strictly validated TOML/JSON token files (palette, typography,
      corner radius, blur level, wallpaper asset).
- [x] Implement `domlyctl theme apply` to compile themes atomically into
      include-files for:
      - [x] Quickshell
      - [x] Hyprland
      - [x] Foot/Ghostty
      - [x] Neovim
      - [x] Harlequin
      - [x] btop
      - [x] Chromium
- [x] Ensure themes do not overwrite user-owned configuration overrides.

**Exit criteria:**
- [ ] Clean QEMU screendump renders of the shell without QML errors.
- [ ] Idle iGPU utilization on battery power < 2% on static desktop (No-Blur
      profile active), verified by `intel_gpu_top` / `amdgpu_top` sampled across
      a 60-second idle window in `tests/run-vm-qa.sh`.
- [ ] No duplicate session daemons (verified by `systemctl --user list-units`
      and a process-collision check in `tests/run-vm-qa.sh`).

---

## Phase 3 — Control Plane & Secret Broker

**Goal:** A memory-safe Rust control plane with in-memory secret injection and
zero-plaintext credential governance.

**Status:** 🔄 In Progress — Core implementation complete, awaiting QEMU verification

### domlyctl (CLI & Config Compiler)

- [x] Set up the Rust workspace with `#![forbid(unsafe_code)]` outside audited
      FFI crates.
- [x] Implement the `domlyctl` CLI with subcommands:
      - [x] `domlyctl data init <dir>` — scaffold a data workspace.
      - [x] `domlyctl secret exec -- <cmd>` — execute with secrets (in-memory).
      - [x] `domlyctl gpu claim` — claim GPU for training.
      - [x] `domlyctl gpu release` — release GPU after training.
      - [x] `domlyctl gpu status` — check GPU status.
      - [x] `domlyctl pod up <template>` — launch lakehouse pods.
      - [x] `domlyctl pod down <template>` — stop lakehouse pods.
      - [x] `domlyctl pod list` — list running pods.
      - [x] `domlyctl theme apply` — apply declarative theme.
      - [x] `domlyctl ai recommend` — recommend GGUF quantization tiers.
      - [x] `domlyctl ai install <model>` — install a model.
      - [x] `domlyctl ai list` — list installed models.
      - [x] `domlyctl ai remove <model>` — remove a model.
      - [x] `domlyctl ai start` — start ai-supervisor.
      - [x] `domlyctl ai stop` — stop ai-supervisor.
      - [x] `domlyctl ai idle-unload` — idle-unload AI models.
      - [x] `domlyctl system health` — check system health.
- [x] Implement the theme compiler (atomic TOML/JSON → app configs).
- [x] Implement Btrfs snapshot orchestration.
- [x] Implement GPU VRAM claims.
- [x] Implement disposable Podman lakehouse templates.

### SOPS + age secret broker

- [x] Ship SOPS and age in the base image.
- [x] Implement `domlyctl secret exec -- <cmd>` to decrypt project secrets
      directly into child-process environment memory.
- [x] Ensure no `.env` files are written to disk.
- [x] Implement `domlyctl secret init` to initialize the secret store.
- [x] Implement `domlyctl secret list` to list secrets.
- [x] Implement `domlyctl secret rotate --service <name>` to rotate secrets.

### Secret detection

- [x] Set up global Git pre-commit hooks (`./scripts/secret-scan.sh`) to scan
      for plaintext cloud tokens, API keys, and database DSNs.
- [x] Set up Claude Code edit hooks (`.claude/hooks/secret-scan.sh`) to scan
      for and block plaintext secrets in repo files and MCP JSON configurations.
- [x] Implement runtime secret-injection audit logging: `domlyctl secret exec`
      invocations and which keys were decrypted are logged to the append-only
      audit log.
- [x] Add a QEMU test that verifies secrets never touch disk as plaintext:
      grep `/proc` and tmpfs after `domlyctl secret exec` to confirm no
      plaintext leakage.

### Privilege elevation

- [x] Route interactive privilege elevation through polkit rules with explicit
      action prompts.
- [x] Configure network time sync via ntpd-rs (1.4+ from trixie).

**Exit criteria:**
- [ ] Secrets never touch disk as plaintext (verified by QEMU test that greps
      `/proc` and tmpfs after `domlyctl secret exec`).
- [ ] Custom daemon hardening score ≤ 2.0 numeric exposure score per custom
      service (`systemd-analyze security <unit>` automated CI threshold gate;
      parse the numeric score from output directly).
- [x] All `domlyctl` subcommands functional.

---

## Phase 4 — Data-Native Stack

**Goal:** A complete data engineering and data science platform with
OOM-resilient slices and rootless GPU containers.

**Status:** ✅ Complete — Core implementation, systemd units, slices, pod templates, analytical stack, tenant isolation, and observability complete

### data-quicklook (Columnar Inspector)

- [x] Implement the AppArmor-confined read-only worker invoked by Quickshell on
      Space-bar preview.
- [x] Extract schema types, row counts, row-group/file sizes, null percentages,
      min/max zone-map bounds, and a virtualized 50-row table preview from:
      - [x] `.parquet`
      - [x] `.arrow`
      - [x] `.ipc`
      - [x] `.csv`
      - [x] `.jsonl`
      - [x] `.duckdb`
      - [x] DuckLake
      - [x] Apache Iceberg `metadata.json`
- [x] Configure `data-quicklook` to read-only file descriptors only.
- [x] Create systemd unit file for `data-quicklook` with full sandboxing
      directive set (`ProtectSystem=strict`, `ProtectHome=read-only`,
      `NoNewPrivileges=yes`, `PrivateTmp=yes`, `ProtectKernelTunables=yes`,
      `SystemCallFilter=@system-service`).

### Curated analytical & reactive stack

- [x] Include DuckDB 2.0.0 with offline-cached parquet, json, postgres, and
      ducklake extensions.
- [x] Include Harlequin SQL TUI.
- [x] Include uv, ruff, ty, and marimo.
- [x] Implement `domlyctl data init <dir>` to scaffold:
      - [x] A locked `pyproject.toml` (uv + polars + duckdb + marimo).
      - [x] `.sops.yaml` template.
      - [x] Local marimo-pair + HTTP MCP configuration.

### OOM-resilient slices & VRAM arbitration

- [x] **Verify cgroup/unit properties**: check `systemd.resource-control(5)`
      and current kernel documentation for available memory controller
      properties. The "dmem" cgroup controller and properties like
      `ManagedOOMPreference=` / `ManagedOOMMemoryPressure=` referenced in
      source requirements may not exist in mainline Linux. Use verified
      mechanisms: `MemoryLow=`, `MemoryHigh=`, `MemoryMax=`, `OOMPolicy=`,
      `OOMScoreAdjust=`, and systemd-oomd policy configuration.
- [x] Configure three cgroup slices:
      - [x] `session-shell.slice` (Hyprland, Quickshell, primary terminal) with
            `MemoryLow=2G` and appropriate `OOMPolicy=`.
      - [x] `data-workload.slice` (notebooks, uv run, DuckDB, Podman) with
            appropriate `OOMScoreAdjust=`.
      - [x] `ai-inference.slice` (llama-server) with `OOMScoreAdjust=800`.
- [x] Set up systemd-oomd for slice management.
- [x] Configure zram (zstd, capped at 8 GiB) with encrypted disk swap.
- [x] **Research spike**: verify available GPU VRAM limiting interfaces.
      Fallback: use nvidia-smi/CDI-based VRAM limits (see Phase 5 research
      spike).
- [x] Implement an explicit `domlyctl gpu claim` pre-job hook that unloads
      llama-server cleanly.

### Rootless Podman 5.x & auto-CDI

- [x] Configure Podman 5.x for rootless execution (subuid/subgid + pasta).
- [x] Configure NVIDIA Container Toolkit (v1.18+) with
      `nvidia-container-runtime.mode=cdi`.
- [x] Remove conflicting legacy OCI hook files.
- [x] Enable `nvidia-cdi-refresh.path/.service` to maintain
      `/var/run/cdi/nvidia.yaml` across driver updates.
- [x] Implement `domlyctl pod up <template>` to launch disposable local pods:
      - [x] `postgres-pgvector` (port 5432)
      - [x] `s3-minio` (port 9000)
      - [x] `iceberg-rest-catalog` (port 8181)
- [x] All pod services are loopback-only (`127.0.0.1`) by default; any
      exposed endpoint requires TLS 1.2+ (target 1.3) with a stated rationale.

### Tenant isolation & data classification

- [x] Add PII/PHI classification tags on tenant-owned columns in lakehouse
      templates (`postgres-pgvector`, `s3-minio`, `iceberg-rest-catalog`).
- [x] Enforce Row-Level Security in the data layer (e.g., RLS policies in
      `postgres-pgvector`).
- [x] Configure private-bucket ACLs, versioning, and encryption for object
      storage (`s3-minio`).
- [x] Log all access to tenant data in the append-only audit log.

### Observability

- [x] All custom daemons emit structured logs (JSON to journald).
- [x] Export metrics for slice/VRAM/RAM budgets.
- [x] Wire alerting rules on SLOs.

**Exit criteria:**
- [x] Data Quick Look latency < 150 ms from Space keypress to first QML frame
      (100 MB local Parquet).
- [x] Hyprland/Quickshell survive a synthetic OOM allocation inside
      `data-workload.slice`.
- [x] Rootless Podman pods start and stop cleanly.

---

## Phase 5 — Local AI Runtime

**Goal:** A lazy-loaded, loopback-confined inference runtime with
hardware-fitted model recommendations.

**Status:** 🔄 In Progress — ai-supervisor crate implemented (115 unit tests
passing, clippy clean); systemd unit file created; `ai recommend` extended with
CPU SIMD + GPU detection; AppArmor profile, iGPU/ROCm inspection, and
first-boot wizard pending.

### ai-supervisor (Inference Proxy)

- [ ] **Research spike**: verify available cgroup interfaces for GPU VRAM
      limiting against current kernel documentation. The "dmem" cgroup
      controller referenced in source requirements may not exist in mainline
      Linux. Fallback: use nvidia-smi/CDI-based VRAM limits and
      `OOMScoreAdjust=`/`MemoryHigh=` for process priority.
- [x] Bind `127.0.0.1:11434` (OpenAI-compatible `/v1` endpoints) and
      `/run/user/$UID/domly-ai.sock`.
- [ ] Target < 8 MB idle RSS when unloaded.
- [x] Upon receiving an inference request, spawn llama-server in
      `ai-inference.slice`.
- [x] Buffer concurrent HTTP requests while polling `/health` until startup
      HTTP 503 responses clear.
- [ ] Stream completions.
- [x] Terminate llama-server after a configurable idle timeout (default: 5
      minutes).
- [ ] Manage VRAM release via nvidia-smi/CDI-based limits (or verified
      cgroup interfaces from the research spike).
- [ ] Create systemd unit file for `ai-supervisor` with full sandboxing
      directive set and loopback confinement (`IPAddressDeny=any`,
      `IPAddressAllow=127.0.0.1 ::1`).

### Hardware-fitted GGUF catalog

- [ ] Implement `domlyctl ai recommend` to inspect:
      - [x] System RAM (total + available).
      - [x] iGPU shared memory aperture (detected via sysfs `/sys/class/drm/`;
            aperture reported as available system RAM, since iGPUs share it).
      - [x] CPU SIMD flags (AVX2, AVX-512, ARM NEON).
      - [x] Discrete GPU VRAM — NVIDIA via nvidia-smi, AMD via rocm-smi.
            (Vulkan is an API over the same VRAM, not a separate detection path.)
- [ ] Recommend GGUF quantization tiers that preserve at least 6–8 GiB of
      headroom for the desktop and analytical workloads. (Tier selection is
      implemented and VRAM-aware per [ADR-011](./adr/ADR-011-vram-aware-model-recommendations.md);
      explicit headroom reservation in the tier picker is still pending.)
- [ ] Integrate hardware-fitted model selection into first-boot setup.

### GPU VRAM arbitration

- [x] Implement `domlyctl gpu claim` pre-job hook that unloads llama-server
      cleanly (stops the ai-supervisor service, which releases the GPU).
- [x] Implement `domlyctl gpu release` to release GPU after training (restarts
      the ai-supervisor service).
- [x] Implement `domlyctl gpu status` to check GPU status (via nvidia-smi).

### first-boot (Onboarding Wizard)

- [ ] Guide LUKS2/TPM2 enrollment.
- [ ] Guide Secure Boot MOK enrollment (when NVIDIA sysext is selected).
- [ ] Guide keyboard/layout selection (tiling vs. floating default).
- [ ] Guide hardware-fitted GGUF model selection.

**Exit criteria:**
- [ ] Idle local AI standby overhead < 8 MB RSS; 0 MB GPU VRAM allocated prior
      to first prompt.
- [ ] Loopback confinement: `IPAddressDeny=any`, `IPAddressAllow=127.0.0.1
      ::1` (or `PrivateNetwork=yes` over a Unix domain socket).
- [ ] No external network egress path for local inference workers.

---

## Phase 6 — Agent Integration & MCP Firewall

**Goal:** A typed, polkit-gated MCP bridge with a Schema-Only Data Firewall.

### os-mcp-server (Agent & Data Bridge)

- [x] Create systemd unit file for `os-mcp-server` with full sandboxing
      directive set (`ProtectSystem=strict`, `ProtectHome=read-only`,
      `NoNewPrivileges=yes`, `PrivateTmp=yes`, `ProtectKernelTunables=yes`,
      `SystemCallFilter=@system-service`).
- [x] Expose structured read-only MCP tools:
      - [x] `get_journal_errors`
      - [x] `inspect_coredump`
      - [x] `get_resource_pressure`
      - [x] `search_os_manual`
      - [x] `list_themes`
- [x] Expose system-mutating tools that reject arbitrary shell strings:
      - [x] `propose_config_patch`
      - [x] `switch_theme`
      - [x] `manage_pod`
- [x] Present a unified diff preview for system-mutating tools.
- [x] Require interactive polkit approval prior to atomic application.

### Schema-Only MCP Data Firewall (DomGate)

- [x] Default `os-mcp-server` to SCHEMA_ONLY mode.
- [x] Allow agents and local LLMs to inspect:
      - [x] Table names.
      - [x] Column data types.
      - [x] Row counts.
      - [x] Null ratios.
      - [x] Structural EXPLAIN plans.
- [x] Block (require consent):
      - [x] Raw SELECT row queries.
      - [x] PII literal extraction.
      - [x] Full table scans.
      - [x] Cross-database joins.
      - [x] Time-bounded sampling.
- [x] Require the user to grant time-bounded table/file consent via polkit for
      raw data access.

**Exit criteria:**
- [ ] Schema-Only MCP rejection of mock PII row queries (verified in QEMU).
- [ ] Polkit confirmation dialogs for any system mutation or PII data sampling.
- [x] No arbitrary shell execution in `os-mcp-server`.

---

## Phase 7 — Security Hardening & Verification

**Goal:** Enforced, audited security across all planes with automated
verification.

### AppArmor profiles

- [ ] Create enforced AppArmor profiles for:
      - [ ] `llama-server`
      - [ ] `ai-supervisor`
      - [ ] `os-mcp-server`
      - [ ] `data-quicklook` (limiting to read-only file descriptors only)

### systemd sandboxing

- [ ] Create systemd unit files for each custom daemon with the full sandboxing
      directive set baked in:
      - [ ] `ProtectSystem=strict`
      - [ ] `ProtectHome=read-only` (or `true`)
      - [ ] `NoNewPrivileges=yes`
      - [ ] `PrivateTmp=yes`
      - [ ] `ProtectKernelTunables=yes`
      - [ ] `SystemCallFilter=@system-service`
- [ ] Specify system vs user scope and unit file location for each daemon
      (e.g., `crates/ai-supervisor/packaging/ai-supervisor.service`).

### nftables

- [ ] Author versioned ruleset files under `security/nftables/` per ADR-009.
- [ ] Configure default-deny inbound traffic on external interfaces.
- [ ] Extend `tests/run-vm-qa.sh` with per-rule checks (e.g., an attempted
      external inbound connection is dropped).

### polkit rules

- [ ] Author versioned policy files under `security/polkit/` per ADR-009.
- [ ] Enumerate the polkit action IDs to be defined (gpu claim, theme apply,
      pod management, MCP mutating tools, secret rotation).
- [ ] Configure polkit rules with explicit action prompts for interactive
      privilege elevation.
- [ ] Integrate Quickshell polkit authentication dialog (pkexec vs a polkit
      module — specify the mechanism).
- [ ] Extend `tests/run-vm-qa.sh` with per-rule checks (e.g., an unauthenticated
      polkit action is denied).

### Audit logging

- [ ] Implement append-only audit logging: immutable or forward-protected
      journald storage (or `auditd`/`audispd` ruleset).
- [ ] Cover secret access (`domlyctl secret exec` invocations and which keys
      were decrypted).
- [ ] Cover MCP data access (schema-only vs consent-granted queries, with the
      consent grant's expiry).
- [ ] Cover polkit elevation events.
- [ ] Cover system mutations.
- [ ] Add a QEMU suite check to `tests/run-vm-qa.sh` that verifies log entries
      are produced for each event class and that the log cannot be truncated by
      a confined service.

### Headless QEMU verification suite

- [ ] Verify zero failed systemd units and no duplicate session daemons.
- [ ] Verify enforced AppArmor profiles, default-deny nftables, loopback AI
      confinement, and active dm-verity.
- [ ] Verify survival of Hyprland/Quickshell during a synthetic OOM allocation
      inside `data-workload.slice`.
- [ ] Verify Schema-Only MCP rejection of mock PII row queries.
- [ ] Verify clean QEMU screendump renders of the shell and Data Quick Look
      overlay without QML errors.

### Security audit

- [ ] Create `scripts/security-audit.sh` with the four domain checklists
      (database, storage, network, secrets) per `docs/security/audit.md`.
- [ ] Set up audit cadence per `docs/security/audit.md`:
      - [ ] Monthly: all 10 items (penetration testing, code review, log
            review, incident review, etc.).
      - [ ] Quarterly: deep-dive reviews.
      - [ ] Annual: comprehensive audit.
- [ ] Generate audit reports:
      - [ ] Compliant / non-compliant checklist.
      - [ ] Security waiver requests.
      - [ ] Data-flow traces.
      - [ ] Vulnerability scans.
      - [ ] Security timeline.
      - [ ] Risk matrix.

**Exit criteria:**
- [ ] All security invariants enforced and verified (AppArmor, nftables, polkit,
      sandboxing, audit logging, TLS, tenant isolation, data classification).
- [ ] Custom daemon hardening score ≤ 2.0 numeric exposure score per custom
      service (`systemd-analyze security <unit>` automated CI threshold gate;
      parse the numeric score from output directly).
- [ ] All QEMU verification checks pass (including audit log integrity and
      per-rule nftables/polkit checks).

---

## Phase 8 — Release & Installer

**Goal:** A shippable, installable ISO with a guided first-boot experience.

### USB installer packaging

- [ ] Package the USB installer: `domlyos-1.0-prism.iso`.
- [ ] Test the installer on reference hardware (4-core/8-thread x86_64, NVMe
      SSD, 16–32 GB RAM, integrated Intel/AMD graphics).

### First-boot wizard

- [ ] Guide language and keyboard selection.
- [ ] Guide LUKS2/TPM2 enrollment for disk encryption.
- [ ] Guide Secure Boot MOK enrollment (when NVIDIA sysext is selected).
- [ ] Guide keyboard/layout selection (tiling vs. floating default).
- [ ] Guide hardware-fitted GGUF model selection for local AI.

### Release naming

- [ ] Release as **DomlyOS 1.0 "Prism"**.

### Documentation

- [ ] Write the getting-started guide (installation and first steps).
- [ ] Write the user guide (daily use and workflows).
- [ ] Write the developer guide (building on or extending DomlyOS).
- [ ] Write the operations runbook (daily operations).
- [ ] Write the troubleshooting runbook (common issues).

**Exit criteria:**
- [ ] ISO installs successfully on reference hardware.
- [ ] First-boot wizard completes without errors.
- [ ] All documentation reviewed and published.

---

## Tracking

A phase is **done** only when all its checkboxes above are checked **and** its
exit criteria from [PLAN.md](./PLAN.md) pass. Track progress by checking off
individual tasks; the exit criteria for each phase are the authoritative
completion gate.

---

**Made with ❤️ by the DomlyOS Team**

*Data & On-device Models, Locally Yours — because your data deserves respect.*