<div align="center">

# DomlyOS

**Data & On-device Models, Locally Yours**

*An ultra-lightweight, cryptographically hardened, glassmorphic & local-AI-native
Debian 13 distribution engineered for data engineering, data science, and
agentic development.*

[![Debian 13](https://img.shields.io/badge/Debian-13%20(trixie)-A81D33?style=flat&logo=debian&logoColor=white)](https://www.debian.org/)
[![Rust](https://img.shields.io/badge/Rust-2021%20edition-000000?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

</div>

---

## What is DomlyOS?

Most Linux distributions treat analytical engineering and local AI workflows as
user-space afterthoughts. They ship a generic desktop session and leave
practitioners to reconcile Python dependency drift, broken rootless GPU
containers, desktop-freezing out-of-memory events, and plaintext database
credentials exposed to coding agents.

**DomlyOS** brings a cohesive, single-process glassmorphic experience to a
hardened, cryptographically verified Debian 13 foundation. It delivers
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

## Why "Domly"?

The name honors two people: **Dom**inik and **Lyl**ah.

This follows the exact naming heritage of its base operating system. In 1993,
Ian Murdock named Debian by combining **De**bra (his then-girlfriend, later
wife) and **Ian**. Building a next-generation Debian distribution named Domly
carries that exact open-source tradition forward while giving a punchy,
two-syllable, five-letter name that feels right alongside Omarchy, Marimo, and
Polars.

### The D.O.M.L.Y. Acronym

**D.O.M.L.Y.** maps naturally onto the architecture:

> **Data & On-device Models, Locally Yours**

That single line captures the DuckDB/Parquet analytics stack (**Data**), the
hardware-fitted llama.cpp runtime (**On-device Models**), and the loopback-
confined, SOPS + age privacy architecture (**Locally Yours**).

### The Domus & "Data Domain" Philosophy

In data engineering (especially data mesh and lakehouse design), everything
revolves around **Data Domains** — and both *domain* and *domestic* come from
the Latin *domus* ("home"). DomlyOS is positioned around "keeping your data
domains at home":

- **Warehouse credentials stay encrypted at home** via SOPS + age rather than
  leaking into `.env` or MCP files.
- **Raw PII rows stay behind the Schema-Only MCP Data Firewall** on 127.0.0.1.
- **Heavy Parquet, DuckDB, and Iceberg tables are inspected locally** on your own
  silicon in milliseconds.

---

## The Goal

**Build the world's best and secure data engineering and data analytics OS.**

DomlyOS aims to be the definitive local-first platform for data professionals
who need:

- **Reproducible** — every package pin, partition table, AppArmor profile,
  systemd slice, QML component, and Rust daemon resides in a single declarative
  repository.
- **Secure** — signed UEFI Secure Boot UKIs, read-only dm-verity `/usr`
  partitions, loopback-confined inference daemons, AppArmor enforcement, and
  polkit confirmation dialogs.
- **Fast** — sub-second data inspection, <1s SQL TUI startup, and hardware-
  fitted local AI inference.
- **Private** — SOPS + age secret injection, Schema-Only MCP Data Firewall, and
  loopback-only AI inference with no external network egress.

---

## Key Subsystems

### domlyctl

The Rust control-plane CLI. Orchestrates the entire DomlyOS experience:

```bash
domlyctl data init          # Scaffold a data workspace
domlyctl secret exec -- ... # Execute with secrets (in-memory)
domlyctl gpu claim          # Claim GPU for training
domlyctl pod up <template>  # Launch lakehouse pods
domlyctl theme apply        # Apply declarative theme
```

### .domly.toml

The declarative per-repo data workspace manifest defining:

- Locked uv environment.
- Disposable local Podman lakehouse pods (Postgres, MinIO, Iceberg REST).
- Required SOPS secret keys.

### Domly Lens (or Lylight)

The frosted-glass Quickshell Space-bar Quick Look inspector for `.parquet`,
`.arrow`, `.duckdb`, and Iceberg metadata files. Press **Space** on any
columnar file to render:

- Schema types and column data types.
- Row counts and row-group/file sizes.
- Null percentages and min/max zone-map bounds.
- Virtualized 50-row table preview.

### DomGate

The polkit-gated Schema-Only MCP Data Firewall. Enforces that agents and local
LLMs may inspect metadata (table names, column types, row counts) but cannot
access raw data without explicit user consent.

---

## Architecture

DomlyOS partitions execution across **four privilege and resource planes** so
that high-velocity interactive graphics, untrusted data parsing, local LLM
inference, and immutable operating system verification operate within isolated
failure domains.

| Plane | Slice | Purpose |
|---|---|---|
| **Interactive Graphics** | `session-shell.slice` | Hyprland, Quickshell, terminal |
| **Untrusted Data Parsing** | `data-workload.slice` | Notebooks, DuckDB, Podman |
| **Local LLM Inference** | `ai-inference.slice` | llama-server |
| **Immutable OS Verification** | (boot chain) | mkosi, dm-verity, LUKS2, A/B |

See [Architecture](docs/architecture/architecture.md) for the complete system design.

---

## Naming System

DomlyOS uses a cohesive data-native naming system that echoes the **Dom** and
**Lyl** roots across all subsystems:

| Component | Name | Role |
|---|---|---|
| Control-plane CLI | `domlyctl` | The Rust control-plane CLI |
| Workspace manifest | `.domly.toml` | Declarative per-repo data workspace manifest |
| Quick Look inspector | **Domly Lens** (or **Lylight**) | Frosted-glass Quick Look inspector |
| MCP Data Firewall | **DomGate** | polkit-gated Schema-Only MCP Data Firewall |

### Release Naming Tradition

Just as Debian names releases after Toy Story characters (trixie, forky),
DomlyOS pairs its personal name with data, optics, or crystal release codenames:

- **DomlyOS 1.0 "Prism"**
- **DomlyOS 1.1 "Quartz"**

...bridging the glassmorphic desktop with transparent data inspection.

---

## Installation

### System Requirements

| Component | Minimum | Recommended |
|---|---|---|
| **CPU** | 4-core/8-thread x86_64 | 8-core/16-thread x86_64 or ARM64 |
| **RAM** | 8 GB | 16–32 GB |
| **Storage** | 32 GB NVMe | 64 GB+ NVMe |
| **GPU** | Integrated (Intel/AMD) | Discrete (NVIDIA/AMD) with 8 GB+ VRAM |

### Quick Start

```bash
# Download the ISO
wget https://github.com/domlyos/domlyos/releases/download/v1.0/domlyos-1.0-prism.iso

# Write to USB
dd if=domlyos-1.0-prism.iso of=/dev/sdX bs=4M status=progress

# Boot from USB and follow the first-boot wizard
```

See [Getting Started](docs/guides/getting-started.md) for the complete installation guide.

---

## Documentation

| Document | Purpose |
|---|---|
| [Requirements](docs/requirements/requirements.md) | Complete requirements specification |
| [Architecture](docs/architecture/architecture.md) | System design and principles |
| [Getting Started](docs/guides/getting-started.md) | Installation and first steps |
| [User Guide](docs/guides/user-guide.md) | Daily use and workflows |
| [Developer Guide](docs/guides/developer-guide.md) | Building on or extending DomlyOS |
| [Operations Runbook](docs/runbooks/operations.md) | Daily operations |
| [Troubleshooting Runbook](docs/runbooks/troubleshooting.md) | Common issues |
| [ADRs](docs/adr/README.md) | Architecture decisions |

---

## Development

```bash
# Build all crates
cargo build --workspace

# Run tests
cargo test --workspace

# Lint (CI gate)
cargo clippy --workspace -- -D warnings

# Build the OS image
mkosi build

# Run in QEMU
mkosi qemu
```

See [Developer Guide](docs/guides/developer-guide.md) for the complete development workflow.

---

## Resources

- **Documentation:** https://docs.domlyos.org
- **Community:** https://discussions.domlyos.org
- **Issue tracker:** https://github.com/domlyos/domlyos/issues

---

<div align="center">

**Made with ❤️ by the DomlyOS Team**

*Data & On-device Models, Locally Yours — because your data deserves respect.*

</div>