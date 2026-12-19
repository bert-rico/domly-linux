# DomlyOS — Requirements

> **DomlyOS**: Data & On-device Models, Locally Yours.
> Named for **Dom**inik and **Lyl**ah, in the tradition of Debian (Debra + Ian).

Status: **v2.0 — Validated Architectural Baseline**
Date: December 19, 2026
Base OS: Debian 13 ("trixie") + trixie-backports

---

## 1. Product Vision

Most Linux distributions treat analytical engineering and local AI workflows as
user-space afterthoughts. They ship a generic desktop session and leave
practitioners to reconcile Python dependency drift, broken rootless GPU
containers, desktop-freezing out-of-memory events, and plaintext database
credentials exposed to coding agents.

DomlyOS brings a cohesive, single-process glassmorphic experience to a hardened,
cryptographically verified Debian 13 foundation. It delivers
Omarchy-class keyboard velocity and macOS-inspired frosted-glass ergonomics
while addressing five systemic gaps on standard Linux data workstations:

1. **Instant OS-level inspection** of Parquet, Arrow, DuckDB, and Iceberg files.
2. **OOM-isolated systemd slices** that keep the graphical session responsive
   during analytical spikes.
3. **GPU VRAM arbitration** between local LLMs and CUDA/ROCm jobs.
4. **SOPS + age in-memory secret injection** with a Schema-Only MCP Data Firewall.
5. **Zero-touch rootless GPU containers** with auto-refreshed CDI specifications.

DomlyOS treats an entire Linux workstation distribution as a reproducible,
plain-text Git monorepo built with `mkosi` and iterated via Claude Code inside
a fast build-boot-inspect QEMU harness.

---

## 2. Target Personas

### 2.1 Local-First Data Engineer

Works daily with Parquet, Arrow IPC, DuckDB, Apache Iceberg metadata,
PostgreSQL, and S3-compatible stores.

**Differentiators:** Sub-second Space-bar Quick Look previews for columnar
datasets, <1s SQL TUI startup (Harlequin + DuckDB 2.0.0), disposable rootless
Podman lakehouse pods, and brokered SOPS + age secrets that avoid plaintext
`.env` files.

### 2.2 Applied Data Scientist & ML Engineer

Executes reactive Python notebooks (marimo), Polars transformations, PyTorch
training, and local GGUF inference on one machine.

**Differentiators:** Reproducible `uv` + marimo-pair workspaces, isolated systemd
cgroup slices that terminate runaway queries without crashing the desktop, and
one-click or pre-job GPU VRAM eviction of local LLM weights.

### 2.3 Security-Conscious Systems & AI Builder

Uses Claude Code and local MCP servers extensively while requiring strong host
integrity and privilege separation.

**Differentiators:** Signed UEFI Secure Boot UKIs, read-only dm-verity `/usr`
partitions, loopback-confined inference daemons, AppArmor enforcement, and
polkit confirmation dialogs for any system mutation or PII data sampling.

---

## 3. Explicit Non-Goals

- **No custom Wayland compositor or LLM tensor engine from scratch.** DomlyOS
  reuses upstream Hyprland, Quickshell, and llama.cpp where C/C++ GPU shaders
  and SIMD/CUDA/Vulkan kernels already perform near hardware limits. Custom Rust
  code focuses on control-plane services, security boundaries, and data
  inspection helpers.
- **No legacy X11 desktop session or 32-bit x86 target.** The graphical session
  is exclusively Wayland-native. Legacy X11 applications run via on-demand
  XWayland within confined scopes.
- **No executable third-party theme scripts.** Visual themes are strictly
  declarative TOML/JSON token files. System extensions or compositor plugins are
  treated as executable code requiring explicit user opt-in and separate
  confinement.

---

## 4. Functional Requirements

Requirements are grouped into six functional domains: **REQ-BASE**, **REQ-UI**,
**REQ-SEC**, **REQ-AI**, **REQ-DATA**, and **REQ-DEV**.

### 4.1 Base OS, Boot Chain & Hardware Enablement (REQ-BASE)

| ID | Requirement |
|---|---|
| **REQ-BASE-01** | **Debian 13 + Backports Kernel.** The OS image shall build from Debian 13 (trixie) using DEB822 `.sources` files with trixie-backports enabled at standard APT priority (100). Explicit APT pins shall pull `linux-image-amd64` / `linux-image-arm64` from the 7.0+ backports series (providing the Linux 6.14+ dmem cgroup v2 controller) alongside Hyprland (0.55.2+) and Quickshell (0.3.0+). |
| **REQ-BASE-02** | **Verified Boot & Dual A/B dm-verity.** `mkosi` and `systemd-repart` shall produce a GPT disk layout comprising: (1) an EFI System Partition running systemd-boot with ukify-signed Unified Kernel Images; (2) dual A/B read-only dm-verity `/usr` partitions protected by root hashes embedded in the signed UKI for atomic updates and single-reboot rollback; and (3) a LUKS2-encrypted Btrfs persistent volume (`/etc`, `@var`, `@home`) supporting optional TPM 2.0 PCR sealing with passphrase fallback. |
| **REQ-BASE-03** | **Backports User-Unit Hygiene.** To prevent session daemon collisions with Quickshell's unified single-process handlers, `mkosi.postinst` shall omit or globally mask `/etc/systemd/user/graphical-session.target.wants/` symlinks for `hyprpaper.service`, `hypridle.service`, `hyprpolkitagent.service`, and `hyprsunset.service`. |
| **REQ-BASE-04** | **GPU & Secure Boot Driver Matrix.** AMD (amdgpu) and Intel (xe / i915) Mesa Vulkan/OpenGL stacks shall operate out of the box under UEFI Secure Boot. For NVIDIA workstations, DomlyOS shall provide an opt-in signed systemd-sysext driver image (or dedicated build profile) paired with a guided `mokutil` Machine Owner Key enrollment flow during first boot. |

### 4.2 Glassmorphic Desktop Shell, UX & Power Guardrails (REQ-UI)

| ID | Requirement |
|---|---|
| **REQ-UI-01** | **Single-Process QML Shell.** The graphical session shall pair Hyprland 0.55.2+ (configured via modular Lua scripts: `hyprland.lua`, `bindings.lua`, `monitors.lua`, `rules.lua`) with a single Quickshell 0.3.0+ process rendering the top bar, floating dock, Super+Space Spotlight-style launcher, notification center, OSDs, lock screen, and polkit authentication dialog. |
| **REQ-UI-02** | **macOS Intuition + Omarchy Velocity.** Workspaces shall support instant toggling (Super+Shift+F or top-bar mode switch) between Omarchy keyboard-driven tiling and macOS-familiar floating window management with 3-finger trackpad workspace swipes and consistent window controls. A persistent top-bar Compute Pill shall display RAM pressure, GPU VRAM allocation, active GGUF model status, and a one-click 'Evict AI VRAM' button. |
| **REQ-UI-03** | **Adaptive Glass & iGPU Battery Guard.** Desktop panels shall use Hyprland dual-Kawase blur with static backdrop caching (`new_optimizations = true`) and subtle QML specular borders on AC power. Whenever running on laptop battery power, thermal/power-saver profile, or software-rendered VM graphics (llvmpipe/virtio without virgl), `domlyctl` and Quickshell shall automatically switch to a high-contrast 'Translucent Matte (No-Blur)' profile to avoid continuous iGPU shader wakeups. |
| **REQ-UI-04** | **Declarative Data-Only Themes.** Themes shall be strictly validated TOML/JSON token files (palette, typography, corner radius, blur level, wallpaper asset) compiled atomically by `domlyctl theme apply` into include-files for Quickshell, Hyprland, Foot/Ghostty, Neovim, Harlequin, btop, and Chromium without overwriting user-owned configuration overrides. |

### 4.3 Security, Hardening & Credential Governance (REQ-SEC)

| ID | Requirement |
|---|---|
| **REQ-SEC-01** | **Memory-Safe Control Plane & Elevation.** Custom OS services shall live in a single Cargo workspace enforcing `#![forbid(unsafe_code)]` outside audited FFI crates. Interactive privilege elevation shall route through polkit rules with explicit action prompts. Network time sync shall use ntpd-rs (1.4+ from trixie); standard `sudo` shall remain the CLI default until sudo-rs 0.2.13+ (with sudoedit, NOEXEC:, and setuid verification) passes CI validation. |
| **REQ-SEC-02** | **Network & Loopback AI Confinement.** nftables shall enforce default-deny inbound traffic on external interfaces. The llama-server systemd service unit shall enforce `IPAddressDeny=any` and `IPAddressAllow=127.0.0.1 ::1` (or `PrivateNetwork=yes` over a Unix domain socket) so local inference workers have no external network egress path. |
| **REQ-SEC-03** | **AppArmor & systemd Service Sandboxing.** Enforced AppArmor profiles shall confine llama-server, ai-supervisor, os-mcp-server, and data-quicklook (limiting data-quicklook to read-only file descriptors). Custom systemd units shall enable `ProtectSystem=strict`, `ProtectHome=read-only` (or `true`), `NoNewPrivileges=yes`, `PrivateTmp=yes`, `ProtectKernelTunables=yes`, and `SystemCallFilter=@system-service`. |
| **REQ-SEC-04** | **Zero-Plaintext Secret Broker.** SOPS and age shall ship in the base image. `domlyctl secret exec -- <cmd>` shall decrypt project secrets directly into child-process environment memory without writing `.env` files to disk. Global Git pre-commit hooks and Claude Code edit hooks shall scan for and block plaintext cloud tokens, API keys, and database DSNs in repo files and MCP JSON configurations. |

### 4.4 Local AI-Native Runtime & Agent Integration (REQ-AI)

| ID | Requirement |
|---|---|
| **REQ-AI-01** | **Lazy-Loaded Rust ai-supervisor.** `ai-supervisor` shall bind `127.0.0.1:11434` (OpenAI-compatible `/v1` endpoints) and `/run/user/$UID/domly-ai.sock` while targeting <8 MB idle RSS when unloaded. Upon receiving an inference request, it shall spawn llama-server in `ai-inference.slice`, buffer concurrent HTTP requests while polling `/health` until startup HTTP 503 responses clear, stream completions, and terminate llama-server after a configurable idle timeout (default: 5 minutes). |
| **REQ-AI-02** | **Hardware-Fitted GGUF Catalog.** Via `domlyctl ai recommend` and first-boot setup, `ai-supervisor` shall inspect system RAM, iGPU shared memory aperture, CPU SIMD flags (AVX2, AVX-512, ARM NEON), and discrete GPU VRAM (Vulkan/CUDA/ROCm) to recommend GGUF quantization tiers that preserve at least 6–8 GiB of headroom for the desktop and analytical workloads. |
| **REQ-AI-03** | **Typed os-mcp-server & Crash-to-Diff.** `os-mcp-server` shall expose structured read-only MCP tools (`get_journal_errors`, `inspect_coredump`, `get_resource_pressure`, `search_os_manual`, `list_themes`). System-mutating tools (`propose_config_patch`, `switch_theme`, `manage_pod`) shall reject arbitrary shell strings, present a unified diff preview, and require interactive polkit approval prior to atomic application. |

### 4.5 Data Engineering & Data Science Platform (REQ-DATA)

| ID | Requirement |
|---|---|
| **REQ-DATA-01** | **Glassmorphic Data Quick Look.** Pressing Space on `.parquet`, `.arrow`, `.ipc`, `.csv`, `.jsonl`, `.duckdb`, DuckLake, or Apache Iceberg `metadata.json` files in the file manager or Super+Space launcher shall render a frosted-glass Quickshell overlay powered by data-quicklook (DuckDB 2.0.0), displaying schema types, row counts, row-group/file sizes, null percentages, min/max zone-map bounds, and a virtualized 50-row table preview. |
| **REQ-DATA-02** | **Curated Analytical & Reactive Stack.** The base image shall include DuckDB 2.0.0 (with offline-cached parquet, json, postgres, and ducklake extensions), Harlequin SQL TUI, uv, ruff, ty, and marimo. `domlyctl data init <dir>` shall scaffold a locked `pyproject.toml` (uv + polars + duckdb + marimo), `.sops.yaml` template, and local marimo-pair + HTTP MCP configuration. |
| **REQ-DATA-03** | **Schema-Only MCP Data Firewall.** `os-mcp-server`'s Data Introspection Connector shall default to SCHEMA_ONLY mode: coding agents and local LLMs may inspect table names, column data types, row counts, null ratios, and structural EXPLAIN plans, while raw SELECT row queries or PII literal extraction are blocked unless the user grants time-bounded table/file consent via polkit. |
| **REQ-DATA-04** | **OOM-Resilient Slices & VRAM Arbitration.** Workloads shall run across three cgroup slices: (1) `session-shell.slice` (Hyprland, Quickshell, primary terminal) with `ManagedOOMPreference=omit` and `MemoryLow=2G`; (2) `data-workload.slice` (notebooks, uv run, DuckDB, Podman) with `ManagedOOMMemoryPressure=kill`; and (3) `ai-inference.slice` (llama-server) with `OOMScoreAdjust=800`. Swap shall pair zram (zstd, capped at 8 GiB) with encrypted disk swap. GPU VRAM limits shall combine leaf-cgroup dmem / nvidia-smi memory-limits with an explicit `domlyctl gpu claim` pre-job hook that unloads llama-server cleanly. |
| **REQ-DATA-05** | **Rootless Podman 5.x & Auto-CDI.** Podman 5.x shall ship configured for rootless execution (subuid/subgid + pasta). NVIDIA profiles shall configure NVIDIA Container Toolkit (v1.18+) with `nvidia-container-runtime.mode=cdi`, remove conflicting legacy OCI hook files, and enable `nvidia-cdi-refresh.path/.service` to maintain `/var/run/cdi/nvidia.yaml` across driver updates. `domlyctl pod up <template>` shall launch disposable local pods (postgres-pgvector, s3-minio, iceberg-rest-catalog). |

### 4.6 Claude Code Monorepo Harness & Automated QEMU QA (REQ-DEV)

| ID | Requirement |
|---|---|
| **REQ-DEV-01** | **Monorepo Governance & Subagents.** The repository shall provide a concise root `AGENTS.md`, path-scoped `.claude/rules/` (QML 0.3, Hyprland 0.55 Lua, Rust security invariants, DEB822 pinning), and five specialist subagents (os-builder, glass-ui, rust-core, sec-auditor, vm-qa). Deterministic `.claude/settings.json` hooks shall run `cargo clippy -- -D warnings`, `qmllint`, `shellcheck`, and secret scanners on edits while blocking agent read/write access to Secure Boot signing keys. |
| **REQ-DEV-02** | **Headless QEMU Verification Suite.** Every milestone shall pass `tests/run-vm-qa.sh` under `mkosi qemu` verifying: (1) zero failed systemd units and no duplicate session daemons; (2) enforced AppArmor profiles, default-deny nftables, loopback AI confinement, and active dm-verity; (3) survival of Hyprland/Quickshell during a synthetic OOM allocation inside `data-workload.slice`; (4) Schema-Only MCP rejection of mock PII row queries; and (5) clean QEMU screendump renders of the shell and Data Quick Look overlay without QML errors. |

---

## 5. Non-Functional Requirements & Target Engineering Budgets

| Quality Attribute | Target Engineering Budget | Verification & CI Measurement Method |
|---|---|---|
| Cold Boot to Graphical Login | Typically < 8 seconds from UEFI handoff on NVMe | `systemd-analyze time` inside KVM / reference hardware boot |
| Idle System RAM (Desktop Ready, AI Unloaded) | Typically 550 – 850 MB total system RSS | `free -m` & `systemd-cgtop` measured 60 seconds after graphical login |
| Idle Local AI Standby Overhead (ai-supervisor) | Target < 8 MB RSS; 0 MB GPU VRAM allocated | `/proc/$PID/status` VmRSS & cgroup `dmem.current` prior to first prompt |
| Idle iGPU Utilization on Battery Power | Target < 2% on static desktop (No-Blur profile active) | `intel_gpu_top` / `amdgpu_top` sampled across a 60-second idle window |
| Data Quick Look Latency (100 MB Local Parquet) | Target < 150 ms from Space keypress to first QML frame | Instrumented Rust worker timestamp to Quickshell frame-rendered signal |
| Custom Daemon Hardening Score | Target <= 2.0 ('SAFE' exposure band) per custom service | `systemd-analyze security <unit>` automated CI threshold gate |
| Incremental Developer Iteration Latency | < 2 s live QML/Lua via virtiofsd; < 30 s cached mkosi repack | Timed build benchmark on Btrfs/XFS host using `mkosi.cache` |

Actual figures vary with hardware topology, firmware initialization time, LUKS2/TPM2
key derivation settings, and attached peripherals. Targets assume a reference
mid-range developer laptop (4-core/8-thread x86_64 CPU, NVMe SSD, 16–32 GB RAM,
integrated Intel/AMD graphics).

---

## 6. Naming & Branding System

### 6.1 The Name

**DomlyOS** is named after **Dom**inik and **Lyl**ah, following the exact naming
heritage of its base operating system. In 1993, Ian Murdock named Debian by
combining **De**bra (his then-girlfriend, later wife) and **Ian**. Domly carries
that open-source tradition forward while giving a punchy, two-syllable,
five-letter name that feels right alongside Omarchy, Marimo, and Polars.

### 6.2 The D.O.M.L.Y. Acronym

**D.O.M.L.Y.** maps naturally onto the architecture:

> **Data & On-device Models, Locally Yours**

That single line captures the DuckDB/Parquet analytics stack (**Data**), the
hardware-fitted llama.cpp runtime (**On-device Models**), and the loopback-
confined, SOPS + age privacy architecture (**Locally Yours**).

### 6.3 The Domus & "Data Domain" Philosophy

In data engineering (especially data mesh and lakehouse design), everything
revolves around **Data Domains** — and both *domain* and *domestic* come from
the Latin *domus* ("home"). DomlyOS is positioned around "keeping your data
domains at home":

- **Warehouse credentials stay encrypted at home** via SOPS + age rather than
  leaking into `.env` or MCP files.
- **Raw PII rows stay behind the Schema-Only MCP Data Firewall** on 127.0.0.1.
- **Heavy Parquet, DuckDB, and Iceberg tables are inspected locally** on your own
  silicon in milliseconds.

### 6.4 Cohesive Data-Native Tooling Names

Echoing the **Dom** and **Lyl** roots across the distro's built-in data
subsystems:

| Component | Name | Role |
|---|---|---|
| Control-plane CLI | `domlyctl` | The Rust control-plane CLI (`domlyctl data init`, `domlyctl secret exec`, `domlyctl gpu claim`, `domlyctl pod up`, `domlyctl theme apply`) |
| Workspace manifest | `.domly.toml` | The declarative per-repo data workspace manifest defining its locked uv environment, disposable local Podman lakehouse pods (Postgres, MinIO, Iceberg REST), and required SOPS secret keys |
| Quick Look inspector | **Domly Lens** (or **Lylight**) | The frosted-glass Quickshell Space-bar Quick Look inspector for `.parquet`, `.arrow`, `.duckdb`, and Iceberg metadata files |
| MCP Data Firewall | **DomGate** | The polkit-gated Schema-Only MCP Data Firewall |

### 6.5 Release Naming Tradition

Just as Debian names releases after Toy Story characters (trixie, forky),
DomlyOS pairs its personal name with data, optics, or crystal release codenames:

- **DomlyOS 1.0 "Prism"**
- **DomlyOS 1.1 "Quartz"**

...bridging the glassmorphic desktop with transparent data inspection.