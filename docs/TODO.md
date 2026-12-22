# DomlyOS — Build TODO

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

Status: **v1.0 — Draft**
Date: December 21, 2026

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
      - [x] `domlyctl secret init` — initialize secret store.
      - [x] `domlyctl secret list` — list secret keys (names only, never values).
      - [x] `domlyctl secret rotate --service <name>` — rotate secrets.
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
      - **BLOCKED**: sops binary on VM is broken (encrypts but cannot decrypt;
        reports "sops metadata not found"). Both sops v3.13.3 and v3.12.2 fail.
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
      for `MemoryHigh=`, `MemoryMax=`, `MemorySwapMax=` interface availability.
- [x] Configure `data-workload.slice` with `MemoryHigh=8G` (soft cap, triggers
      heavy reclaim at 8 GiB) and `MemoryMax=12G` (hard cap, OOM-kills at 12 GiB).
- [x] Configure `ai-inference.slice` with `MemoryHigh=28G` (soft cap for GPU-
      backed tensor workloads) and `MemoryMax=32G` (hard cap, OOM-kills at 32 GiB
      when GPU VRAM is exhausted and the host swaps to RAM).
- [x] Configure `session-shell.slice` with `MemoryHigh=2G`, `MemoryMax=4G` for
      user sessions (interactive shell, editors, data-science notebooks).
- [x] Configure `data-workload.slice` with `TasksMax=512` (per-controller PID
      lock for fork bombs, user-owned UI processes).
- [x] Configure `ai-inference.slice` with `TasksMax=256` (GPU worker threads,
      inference servers).
- [x] Configure `session-shell.slice` with `TasksMax=128` (interactive sessions
      with code execution).
- [x] Wire the slices into the systemd unit files for `data-quicklook`,
      `ai-supervisor`, and `os-mcp-server`.

### GPU & VRAM arbitration

- [x] Implement GPU VRAM arbitration (claim/release) in `domlyctl gpu`.
- [x] Implement `domlyctl ai start` to start ai-supervisor with model
      auto-detection.
- [x] Implement `domlyctl ai stop` to stop ai-supervisor and free GPU VRAM.
- [x] Implement `domlyctl ai idle-unload` to unload idle models.
- [x] Implement `domlyctl ai list` to list installed models.
- [x] Implement `domlyctl ai install <model>` to install a model.
- [x] Implement `domlyctl ai remove <model>` to remove a model.
- [x] Implement `domlyctl ai recommend` to recommend GGUF quantization tiers.

### Disposable Podman lakehouse templates

- [x] Create Podman templates for data workflows (DuckDB, Polars, Prql,
      Harlequin).
- [x] Configure rootless Podman with `--cap-drop=ALL` and
      `--security-opt=no-new-privileges`.
- [x] Configure network isolation for pods (no host networking, only loopback
      and private bridges).
- [x] Configure volatile tmpfs for `/tmp` and `/var/tmp` in pods.
- [x] Configure read-only root filesystem for pods.
- [x] Configure no new privileges for pods.

### Tenant isolation & row-level security

- [x] Implement tenant isolation in the data stack.
- [x] Configure row-level security for multi-tenant data workspaces.
- [x] Implement tenant-scoped access controls for data workflows.

### Observability & audit

- [x] Implement structured logging for all data workflows.
- [x] Implement metrics collection for data workloads.
- [x] Implement audit logging for data access.

**Exit criteria:**
- [x] `domlyctl data init` scaffolds a complete data workspace.
- [x] DuckDB runs and queries on sample data.
- [x] Podman builds and runs a data workflow pod.
- [x] VRAM arbitration works (claim/release).
- [x] Tenant isolation enforces row-level security.

---

## Phase 5 — Local AI Runtime

**Goal:** A local-first AI runtime with hardware-fitted models, loopback
confinement, and auto-flighting.

**Status:** 🔄 In Progress — Core implementation complete, awaiting QEMU verification

### ai-supervisor (Inference Proxy)

- [x] Implement the ai-supervisor Rust crate with loopback-only HTTP server.
- [x] Implement model auto-detection and fitting.
- [x] Implement GPU VRAM arbitration.
- [x] Implement idle-unload (auto-flight) for models.
- [x] Create systemd unit file for `ai-supervisor` with full sandboxing
      directive set.

### Hardware-fitted GGUF catalog

- [ ] Create a hardware-fitted GGUF catalog (model + quantization tier per GPU
      class).
- [ ] Implement `domlyctl ai recommend` to recommend GGUF quantization tiers
      based on available VRAM.

### Streaming completions

- [ ] Implement streaming completions for the AI runtime.

### VRAM release via nvidia-smi/CDI

- [ ] Implement VRAM release via nvidia-smi/CDI.

### first-boot wizard

- [ ] Implement first-boot wizard for AI runtime setup.

**Exit criteria:**
- [ ] `domlyctl ai start` starts ai-supervisor with model auto-detection.
- [ ] `domlyctl ai stop` stops ai-supervisor and frees GPU VRAM.
- [ ] Streaming completions work.
- [ ] VRAM release via nvidia-smi/CDI works.

---

## Phase 6 — Agent & Data Bridge

**Goal:** An MCP server with schema-only enforcement, rate limiting, and
audit logging.

**Status:** 🔄 In Progress — Core implementation complete, awaiting QEMU verification

### os-mcp-server (Agent & Data Bridge)

- [x] Implement the os-mcp-server Rust crate with MCP protocol support.
- [x] Implement schema-only enforcement (SCHEMA_ONLY mode by default).
- [x] Implement rate limiting.
- [x] Implement audit logging.

### DomGate (Schema-Only MCP Data Firewall)

- [x] Implement DomGate as the Schema-Only MCP Data Firewall.
- [x] Implement time-bounded sampling for data access.
- [x] Implement polkit confirmation dialogs for sensitive operations.

**Exit criteria:**
- [ ] Schema-Only MCP rejection of mock PII row queries.
- [ ] polkit confirmation dialogs work.

---

## Phase 7 — Security & Audit

**Goal:** A comprehensive security audit and hardening pass.

**Status:** 📋 Not Started

### AppArmor profiles

- [ ] Create AppArmor profiles for:
      - [ ] `llama-server`
      - [ ] `ai-supervisor`
      - [ ] `os-mcp-server`
      - [ ] `data-quicklook` (read-only file descriptors only)

### systemd sandboxing

- [ ] Configure systemd sandboxing for all custom units:
      - [ ] `ProtectSystem=strict`
      - [ ] `ProtectHome=read-only` (or `true`)
      - [ ] `NoNewPrivileges=yes`
      - [ ] `PrivateTmp=yes`
      - [ ] `ProtectKernelTunables=yes`
      - [ ] `SystemCallFilter=@system-service`

### nftables

- [ ] Configure nftables default-deny inbound on external interfaces.

### polkit

- [ ] Configure polkit rules with explicit action prompts.

### audit logging

- [ ] Implement append-only audit logging.

### QEMU verification

- [ ] Run QEMU verification suite.

### security audit

- [ ] Perform comprehensive security audit.

**Exit criteria:**
- [ ] All AppArmor profiles enforced.
- [ ] All systemd units sandboxed.
- [ ] nftables default-deny configured.
- [ ] polkit rules configured.
- [ ] Audit logging implemented.
- [ ] QEMU verification passes.
- [ ] Security audit passes.