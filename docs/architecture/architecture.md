# DomlyOS — System Architecture

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

Status: **v2.0 — Validated Architectural Baseline**
Date: December 19, 2026

---

## 1. Architectural Thesis

DomlyOS partitions execution across **four privilege and resource planes** so
that high-velocity interactive graphics, untrusted data parsing, local LLM
inference, and immutable operating system verification operate within isolated
failure domains.

The system treats an entire Linux workstation distribution as a reproducible,
plain-text Git monorepo built with `mkosi` and iterated via Claude Code inside
a fast build-boot-inspect QEMU harness. By pairing Debian 13 stability and
backported Wayland/kernel stacks with memory-safe Rust control-plane daemons,
DomlyOS delivers Omarchy-class keyboard velocity and macOS-inspired
frosted-glass ergonomics.

---

## 2. Four-Plane Privilege & Resource Model

```mermaid
flowchart TD
    subgraph P1["Plane 1: Interactive Graphics (session-shell.slice)"]
        HY[Hyprland 0.55.2<br/>Lua config]
        QS[Quickshell 0.3.0<br/>Single-process QML]
        TERM[Primary terminal<br/>Foot/Ghostty]
    end

    subgraph P2["Plane 2: Untrusted Data Parsing (data-workload.slice)"]
        DQ[data-quicklook<br/>DuckDB 2.0.0 worker]
        UV[uv + marimo-pair<br/>reactive notebooks]
        POD[Rootless Podman 5.x<br/>lakehouse pods]
    end

    subgraph P3["Plane 3: Local LLM Inference (ai-inference.slice)"]
        AIS[ai-supervisor<br/>loopback proxy]
        LL[llama-server<br/>GGUF runtime]
    end

    subgraph P4["Plane 4: Immutable OS Verification"]
        MK[mkosi build<br/>deterministic images]
        VB[dm-verity + LUKS2<br/>verified boot]
        AB[Dual A/B<br/>atomic updates]
    end

    HY --> QS
    QS --> DQ
    DQ --> UV
    UV --> POD
    POD --> AIS
    AIS --> LL
    LL --> MK
    MK --> VB
    VB --> AB

    classDef plane1 fill:#e3f2fd,stroke:#1976d2
    classDef plane2 fill:#fff3e0,stroke:#f57c00
    classDef plane3 fill:#f3e5f5,stroke:#7b1fa2
    classDef plane4 fill:#e8f5e9,stroke:#388e3c
    class P1 plane1
    class P2 plane2
    class P3 plane3
    class P4 plane4
```

### 2.1 Plane Responsibilities

| Plane | Slice | Purpose | Isolation |
|---|---|---|---|
| **Interactive Graphics** | `session-shell.slice` | Hyprland, Quickshell, primary terminal | `ManagedOOMPreference=omit`, `MemoryLow=2G` |
| **Untrusted Data Parsing** | `data-workload.slice` | Notebooks, uv run, DuckDB, Podman | `ManagedOOMMemoryPressure=kill` |
| **Local LLM Inference** | `ai-inference.slice` | llama-server | `OOMScoreAdjust=800` |
| **Immutable OS Verification** | (boot chain) | mkosi, dm-verity, LUKS2, A/B | Read-only `/usr`, signed UKI |

---

## 3. Hybrid Rust Allocation Strategy

Rather than rewriting GPU compositors or tensor math kernels in Rust, DomlyOS
deploys Rust across the **control plane, privilege boundaries, secret brokers,
and file-inspection workers** — where static single-binary compilation removes
Python/Node runtime overhead in RAM and memory-safety enforcement mitigates
parser and D-Bus/polkit bugs.

### 3.1 Rust Workspace Crates

| Crate | Primary Dependencies | Architectural Responsibility & Security Value |
|---|---|---|
| **domlyctl** (CLI & Config Compiler) | clap, serde, toml, nix, age | Validates and compiles data-only TOML/JSON themes atomically across apps; orchestrates Btrfs snapshots, GPU VRAM claims, disposable Podman lakehouse templates, and SOPS/age in-memory secret injection. |
| **ai-supervisor** (Inference Proxy) | tokio, hyper/axum, sysinfo, zbus | Listens on loopback/Unix socket (<8 MB target idle RSS), lazily spawns llama-server in `ai-inference.slice`, queues concurrent requests during HTTP 503 weight loading, enforces idle unload, and manages dmem/VRAM release. |
| **os-mcp-server** (Agent & Data Bridge) | tokio, serde_json, duckdb, zbus | Exposes typed read-only OS diagnostics, enforces the SCHEMA_ONLY Data Privacy Firewall on local datasets and databases, and routes config patch diffs through interactive polkit authorization. |
| **data-quicklook** (Columnar Inspector) | duckdb (2.0.0), arrow, serde_json | AppArmor-confined read-only worker invoked by Quickshell on Space-bar preview to extract schema, row counts, zone-map bounds, null ratios, and a 50-row slice from Parquet, Arrow, DuckDB, DuckLake, and Iceberg files. |
| **first-boot** (Onboarding Wizard) | ratatui / QML bridge, nix | Guides LUKS2/TPM2 enrollment, Secure Boot MOK enrollment (when NVIDIA sysext is selected), keyboard/layout selection (tiling vs. floating default), and hardware-fitted GGUF model selection. |

### 3.2 Crate Dependency Graph

```mermaid
graph TD
    DC[domlyctl<br/>CLI & Config Compiler] --> |orchestrates| AIS
    DC --> |orchestrates| OMS
    DC --> |orchestrates| DQ
    DC --> |orchestrates| FB

    AIS[ai-supervisor<br/>Inference Proxy] --> |spawns| LL[llama-server<br/>GGUF runtime]
    OMS[os-mcp-server<br/>Agent & Data Bridge] --> |enforces| DFW[Schema-Only<br/>Data Firewall]
    DQ[data-quicklook<br/>Columnar Inspector] --> |reads| DDB[(DuckDB 2.0.0)]
    FB[first-boot<br/>Onboarding Wizard] --> |configures| SEC[SOPS + age<br/>Secret Broker]

    classDef control fill:#e1f5ff,stroke:#0288d1
    classDef data fill:#fff3e0,stroke:#f57c00
    classDef ai fill:#f3e5f5,stroke:#7b1fa2
    class DC control
    class OMS,DQ data
    class AIS ai
```

---

## 4. Security Architecture

### 4.1 Defense-in-Depth Layers

```mermaid
flowchart TB
    subgraph L1["Layer 1: Hardware & Boot"]
        SB[UEFI Secure Boot<br/>signed UKI]
        DK[dm-verity<br/>read-only /usr]
        EN[LUKS2 encryption<br/>/etc, @var, @home]
    end

    subgraph L2["Layer 2: Network & Access"]
        NF[nftables<br/>default-deny inbound]
        LP[loopback confinement<br/>AI inference only]
    end

    subgraph L3["Layer 3: Process Sandboxing"]
        AA[AppArmor profiles<br/>llama-server, ai-supervisor,<br/>os-mcp-server, data-quicklook]
        SD[systemd sandboxing<br/>ProtectSystem=strict,<br/>NoNewPrivileges=yes]
    end

    subgraph L4["Layer 4: Data & Secrets"]
        SE[SOPS + age<br/>in-memory injection]
        FW[Schema-Only MCP<br/>Data Firewall]
        PK[polkit<br/>elevation prompts]
    end

    SB --> NF
    NF --> AA
    AA --> SE
    SE --> PK

    classDef hw fill:#e8f5e9,stroke:#388e3c
    classDef net fill:#e3f2fd,stroke:#1976d2
    classDef proc fill:#fff3e0,stroke:#f57c00
    classDef data fill:#fce4ec,stroke:#c2185b
    class L1 hw
    class L2 net
    class L3 proc
    class L4 data
```

### 4.2 Zero-Plaintext Secret Broker

SOPS and age ship in the base image. The secret flow:

```mermaid
sequenceDiagram
    participant U as User / Agent
    participant D as domlyctl
    participant S as SOPS + age
    participant P as Child Process

    U->>D: domlyctl secret exec -- <cmd>
    D->>S: decrypt .sops.yaml (in memory)
    S-->>D: plaintext secrets (memory only)
    D->>P: spawn with env vars injected
    Note over P: No .env written to disk
    P-->>U: execute with secrets
```

**Key properties:**
- Secrets never touch disk as plaintext.
- Global Git pre-commit hooks and Claude Code edit hooks scan for and block
  plaintext cloud tokens, API keys, and database DSNs.
- MCP JSON configurations are scanned before agent use.

### 4.3 Schema-Only MCP Data Firewall (DomGate)

`os-mcp-server` enforces a **SCHEMA_ONLY** mode by default:

| Allowed (Schema-Only) | Blocked (Requires Consent) |
|---|---|
| Table names | Raw SELECT row queries |
| Column data types | PII literal extraction |
| Row counts | Full table scans |
| Null ratios | Cross-database joins |
| Structural EXPLAIN plans | Time-bounded sampling |

Agents and local LLMs may inspect metadata, but raw data access requires the
user to grant time-bounded table/file consent via polkit.

---

## 5. Data Architecture

### 5.1 Lakehouse Stack

```mermaid
graph TB
    subgraph "Storage Layer"
        PQ[(Parquet files<br/>columnar storage)]
        AR[(Arrow IPC<br/>in-memory exchange)]
        DK[(DuckDB 2.0.0<br/>embedded SQL)]
        DL[(DuckLake<br/>lakehouse format)]
        IC[(Iceberg<br/>table format)]
    end

    subgraph "Compute Layer"
        DQ[data-quicklook<br/>read-only inspector]
        HV[Harlequin<br/>SQL TUI]
        UV[uv + marimo-pair<br/>reactive notebooks]
        PL[Polars<br/>dataframes]
    end

    subgraph "Access Layer"
        QL[Domly Lens<br/>Space-bar Quick Look]
        MC[os-mcp-server<br/>Schema-Only firewall]
    end

    PQ --> DQ
    AR --> DQ
    DK --> DQ
    DL --> DQ
    IC --> DQ

    DQ --> QL
    DQ --> MC
    HV --> PL
    UV --> PL

    classDef storage fill:#e1f5ff,stroke:#0288d1
    classDef compute fill:#fff3e0,stroke:#f57c00
    classDef access fill:#f3e5f5,stroke:#7b1fa2
    class PQ,AR,DK,DL,IC storage
    class DQ,HV,UV,PL compute
    class QL,MC access
```

### 5.2 Disposable Local Lakehouse Pods

`domlyctl pod up <template>` launches disposable rootless Podman 5.x pods:

| Pod Template | Purpose | Ports |
|---|---|---|
| `postgres-pgvector` | PostgreSQL with pgvector extension | 5432 |
| `s3-minio` | S3-compatible object storage | 9000 |
| `iceberg-rest-catalog` | Iceberg REST catalog service | 8181 |

**Configuration:**
- Rootless execution (subuid/subgid + pasta).
- NVIDIA Container Toolkit (v1.18+) with `nvidia-container-runtime.mode=cdi`.
- Auto-refreshed CDI specs via `nvidia-cdi-refresh.path/.service`.
- Legacy OCI hook files removed to avoid conflicts.

---

## 6. Local AI Runtime Architecture

### 6.1 Lazy-Loaded Inference Pipeline

```mermaid
sequenceDiagram
    participant C as Client (Agent/User)
    participant S as ai-supervisor
    participant L as llama-server
    participant G as GPU/cGPU

    C->>S: POST /v1/completions
    Note over S: First request triggers spawn
    S->>L: spawn in ai-inference.slice
    L->>G: allocate VRAM (dmem cgroup)
    Note over L: Loading weights (HTTP 503)
    S->>S: queue concurrent requests
    loop Poll /health
        S->>L: GET /health
        L-->>S: 503 (loading)
    end
    L-->>S: 200 (ready)
    S->>L: forward completion request
    L->>G: run inference
    G-->>L: tokens
    L-->>S: stream response
    S-->>C: stream completions
    Note over S: Idle timeout (5 min)
    S->>L: terminate
    L->>G: release VRAM
```

### 6.2 Hardware-Fitted GGUF Catalog

`domlyctl ai recommend` inspects:

- **System RAM** (total + available).
- **iGPU shared memory aperture** (for integrated graphics).
- **CPU SIMD flags** (AVX2, AVX-512, ARM NEON).
- **Discrete GPU VRAM** (Vulkan/CUDA/ROCm).

It recommends GGUF quantization tiers that preserve at least **6–8 GiB of
headroom** for the desktop and analytical workloads.

---

## 7. Desktop Shell Architecture

### 7.1 Single-Process QML Shell

```mermaid
graph TB
    subgraph "Hyprland 0.55.2+"
        HL[hyprland.lua<br/>main config]
        HB[bindings.lua<br/>keybinds]
        HM[monitors.lua<br/>displays]
        HR[rules.lua<br/>window rules]
    end

    subgraph "Quickshell 0.3.0+"
        QS[Single Process<br/>QML Runtime]
        TB[Top Bar<br/>Workspaces, Clock, Compute Pill]
        DK[Floating Dock<br/>app launcher]
        LP[Super+Space<br/>Spotlight launcher]
        NC[Notification Center]
        OSD[OSDs<br/>volume, brightness]
        LS[Lock Screen]
        PK[polkit auth dialog]
    end

    HL --> QS
    HB --> QS
    HM --> QS
    HR --> QS

    QS --> TB
    QS --> DK
    QS --> LP
    QS --> NC
    QS --> OSD
    QS --> LS
    QS --> PK

    classDef hl fill:#e1f5ff,stroke:#0288d1
    classDef qs fill:#fff3e0,stroke:#f57c00
    class HL,HB,HM,HR hl
    class QS,TB,DK,LP,NC,OSD,LS,PK qs
```

### 7.2 Adaptive Glass & iGPU Battery Guard

```mermaid
flowchart TD
    P[Power Source] --> Q{Battery?}
    Q -->|Yes| R[No-Blur Profile<br/>Translucent Matte]
    Q -->|No| S[Full Glass<br/>dual-Kawase blur]
    R --> T[Static backdrop caching<br/>No-Blur profile active]
    S --> U[Dynamic blur<br/>specular borders]
    T --> V[iGPU < 2% idle]
    U --> W[iGPU ~87% idle<br/>N100 test case]

    classDef good fill:#e8f5e9,stroke:#388e3c
    classDef bad fill:#ffebee,stroke:#c62828
    class R,T,V good
    class S,U,W bad
```

**Mandatory behaviors:**
- **On AC power:** Full glassmorphic blur with static backdrop caching.
- **On battery / thermal saver / VM graphics:** High-contrast 'Translucent Matte (No-Blur)'
  profile to avoid continuous iGPU shader wakeups.
- **Static backdrop caching** via `new_optimizations = true`.
- **Automatic No-Blur switching** on battery or VM renderers (llvmpipe/virtio without virgl).

---

## 8. Development Workflow

### 8.1 Monorepo Layout

```
domlyos/
├── AGENTS.md                          # Permanent OS invariants, mkosi commands & privilege rules
├── Cargo.toml                       # Rust workspace: domlyctl, ai-supervisor, os-mcp-server, data-quicklook
├── .claude/
│   ├── rules/                       # Path-scoped rules (qml-0.3.md, hypr-lua.md, rust-sec.md, deb822.md)
│   ├── agents/                      # os-builder, glass-ui, rust-core, sec-auditor, vm-qa
│   ├── skills/                      # /build-vm, /test-vm, /security-audit, /add-theme
│   └── settings.json                # Hooks: clippy, qmllint, shellcheck, secret scan, key-path block
├── mkosi/
│   ├── mkosi.conf                   # Debian 13 + trixie-backports (Linux 7.0+, Hyprland 0.55.2, Quickshell 0.3.0)
│   ├── mkosi.repart/                # ESP + Dual A/B dm-verity /usr + LUKS2 Btrfs persistent partitions
│   └── mkosi.postinst               # Mask colliding hypr* user units, enable slices, AppArmor & CDI refresh
├── crates/                          # Memory-safe Rust control-plane & DuckDB 2.0.0 Quick Look crates
├── config/
│   ├── hypr/                        # Modular Lua config + adaptive AC blur / battery matte rules
│   ├── quickshell/                  # Single-process QML bar, Compute Pill, dock, launcher & Quick Look UI
│   └── themes/                      # Declarative TOML/JSON theme tokens
├── security/                        # AppArmor profiles, nftables.conf, sysctl.d/, polkit rules, systemd slices
└── tests/                           # Headless QEMU boot, synthetic OOM slice test, MCP PII firewall & screendump QA
```

### 8.2 Headless QEMU Verification Suite

Every milestone shall pass `tests/run-vm-qa.sh` under `mkosi qemu` verifying:

1. Zero failed systemd units and no duplicate session daemons.
2. Enforced AppArmor profiles, default-deny nftables, loopback AI confinement, and active dm-verity.
3. Survival of Hyprland/Quickshell during a synthetic OOM allocation inside `data-workload.slice`.
4. Schema-Only MCP rejection of mock PII row queries.
5. Clean QEMU screendump renders of the shell and Data Quick Look overlay without QML errors.

---

## 9. Upstream Technical Audit & Validated Assumptions

Prior to freezing requirements, core architectural assumptions were audited
against upstream Debian 13 (trixie and trixie-backports), Linux kernel, NVIDIA
Container Toolkit, DuckDB, and Omarchy releases as of December 2026.

### 9.1 Confirmed Upstream Capabilities

- **Omarchy 4.0–4.6.1 Architectural Parity:** Omarchy 4.0 ("Quattro", August
  2026) consolidated eight discrete desktop utilities into a single Quickshell
  process and transitioned Hyprland configuration to Lua. Omarchy 4.6 / 4.6.1
  (December 2026) introduced hardware-fitted local model execution inside a
  network-isolated container, systemd-boot with opt-in Secure Boot signing,
  Btrfs boot snapshots, encrypted installs, and an 8 GiB zram cap.

- **DuckDB 2.0.0 & DuckLake 1.0/2.0 Feature Set:** DuckDB 2.0.0 ("Cinnamon
  Teal", released October 21, 2026) includes native VARIANT shredded Parquet
  querying, disk-spilling aggregations, CONNECT remote SQL pushdown to
  PostgreSQL and MySQL, and APPROX NEAREST ... BY SIMILARITY vector joins.

- **Ollama v0.30.0 vs. Raw llama.cpp:** Ollama v0.30.0 (May 2026) replaced its
  custom GGML fork by linking directly against llama.cpp. Deploying
  loopback-confined llama-server directly avoids accidental external prompt routing.

- **Declarative mkosi Tooling on Debian 13:** Debian 13 natively packages mkosi,
  mkosi-initrd, ukify (Unified Kernel Images), systemd-repart (dm-verity and
  LUKS2 generation), mkosi.cache, and virtiofsd live directory sharing into QEMU.

### 9.2 Audited Discrepancies & Required Corrections

| Original Assumption | Audit Finding | Validated Reality & Required Adjustment |
|---|---|---|
| Quickshell version & backports systemd units | Incorrect Version + Unit Collision | trixie-backports ships quickshell 0.3.0-1~bpo13+1 (<7 MB installed on amd64, not 3.0) alongside hyprland 0.55.2. Installing hyprpaper, hypridle, hyprpolkitagent, and hyprsunset creates global `/etc/systemd/user/graphical-session.target.wants/` symlinks that collide with Quickshell unless omitted or masked in `mkosi.postinst`. |
| dmem GPU cgroups & NVIDIA VRAM eviction | Kernel 6.12 Gap + CUDA MPS Constraint | Debian 13 stable ships Linux 6.12, whereas the kernel dmem cgroup controller landed in Linux 6.14 (with live reclaim landing in Linux 7.3). DomlyOS must pull the trixie-backports kernel (7.0.x series). On NVIDIA GPUs, nvidia-smi memory-limits targets leaf cgroups as root, ignores cudaMallocManaged UVM, and requires CUDA MPS (v3) for soft-limit eviction; ai-supervisor must therefore support explicit process unload on GPU claim. |
| Direct systemd .socket activation of llama-server | Incomplete Without Readiness Proxy | llama-server historically binds its own port and returns HTTP 503 while loading weights. Reliable lazy startup requires ai-supervisor to hold/queue incoming HTTP requests while polling `/health` until 503 responses clear. |
| Continuous glassmorphism on laptop iGPUs | High Idle iGPU Power Draw | Continuous refraction/blur shaders can hold integrated GPUs awake even on static screens. Static backdrop caching and automatic No-Blur switching on battery or VM renderers are mandatory. |
| sudo-rs drop-in readiness in Debian 13 | Incomplete in trixie 0.2.5 Package | ntpd-rs (1.4.0-6) is production-ready in trixie, whereas Debian 13's sudo-rs (0.2.5-5+deb13u1) omits sudoedit and NOEXEC:. Retain standard sudo for CLI compatibility while routing GUI/MCP elevation through polkit. |
| Phase-2 replacement of Quickshell with Slint / Iced | Low Engineering ROI | Neither Slint nor upstream Iced ships native zwlr_layer_shell_v1 bar/panel roles without raw Wayland handle hooks. Retaining QML for the shell while writing daemons in Rust is strongly preferred. |
| nvidia-cdi-refresh path & Podman compatibility | Path & Legacy Hook Caveat | NVIDIA Container Toolkit v1.18+ writes auto-refreshed CDI specs to `/var/run/cdi/nvidia.yaml` (cdiVersion 0.7.0, requiring Podman 5.x) and conflicts with `/usr/share/containers/oci/hooks.d/oci-nvidia-hook.json` unless `nvidia-container-runtime.mode=cdi` is set and legacy hooks are cleared. |

---

## 10. Implementation Roadmap

### 10.1 Eight-Week Milestone Delivery Plan

| Phase / Window | Milestone Focus | Core Deliverables & Exit Criteria |
|---|---|---|
| **Milestone 0** (Weeks 1–2) | Verified Bootable Base & Harness | Scaffold monorepo, `AGENTS.md`, subagents, and hooks; configure mkosi Debian 13 + trixie-backports Linux 7.0+ kernel, systemd-repart (A/B dm-verity /usr + LUKS2 Btrfs), nftables, zram + swap, and headless QEMU boot QA. |
| **Milestone 1** (Weeks 3–4) | Glassmorphic Shell & Rust domlyctl | Integrate Hyprland 0.55.2+ (Lua) and Quickshell 0.3.0+ (QML); mask colliding backports user units; deliver domlyctl atomic theme compiler, AC/battery adaptive blur switching, floating/tiling toggle, and SOPS + age exec. |
| **Milestone 2** (Weeks 5–6) | Data-Native Stack & OOM Slices | Ship Rust + DuckDB 2.0.0 Data Quick Look overlay; enforce session-shell.slice and data-workload.slice with systemd-oomd; pre-wire uv + marimo-pair + Harlequin; validate rootless Podman 5.x + `/var/run/cdi/nvidia.yaml`. |
| **Milestone 3** (Weeks 7–8) | Local AI Supervisor, MCP Firewall & ISO | Deliver ai-supervisor (HTTP 503 queue, idle unload, dmem / domlyctl gpu claim hooks) and os-mcp-server (SCHEMA_ONLY Data Firewall + polkit diff approvals); finalize AppArmor enforcement and USB installer packaging. |

### 10.2 Key Engineering Risks & Mitigations

| Risk Area | Severity | Mitigation Strategy |
|---|---|---|
| Agentic Convenience vs. Host Security | High | Confine AI daemons via AppArmor and systemd directives, restrict llama-server to loopback sockets, prohibit arbitrary shell execution in os-mcp-server, and require polkit user confirmation for system diffs or PII sampling. |
| NVIDIA Proprietary Drivers + Secure Boot | Medium–High | Default Intel/AMD systems to zero-touch Secure Boot; package NVIDIA support as an explicit profile/sysext with automated first-boot mokutil MOK enrollment guidance and Podman 5.x CDI auto-refresh. |
| trixie-backports Package Drift | Medium | Pin tested package versions in DEB822 preferences/lockfiles and gate version bumps behind automated QEMU screendump and boot smoke tests before merging. |
| Glassmorphic UI Polish & Micro-Interactions | Medium | Use virtiofsd live mounts into QEMU for sub-2-second QML hot-reloading and pair automated screendump checks with human visual review of easing curves, typography, and contrast. |