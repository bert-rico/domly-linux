# AGENTS.md — DomlyOS Agent Instructions

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

This file is the permanent instruction set for AI coding agents working on
DomlyOS. Read it before touching any code.

---

## 1. Project Identity

**DomlyOS** is a secure, local-first data engineering and analytics OS built on
Debian 13 ("trixie") + trixie-backports. It is named after **Dom**inik and
**Lyl**ah, following the tradition of Debian (Debra + Ian).

**Naming heritage:**
- `domlyctl` — The Rust control-plane CLI.
- `.domly.toml` — The declarative per-repo data workspace manifest.
- **Domly Lens** (or **Lylight**) — The Quick Look inspector for columnar files.
- **DomGate** — The polkit-gated Schema-Only MCP Data Firewall.

**Release codenames:** DomlyOS 1.0 "Prism", 1.1 "Quartz", etc.

---

## 2. Architecture Principles

### 2.1 Four-Plane Privilege & Resource Model

DomlyOS partitions execution across four isolated failure domains:

| Plane | Slice | Purpose |
|---|---|---|
| **Interactive Graphics** | `session-shell.slice` | Hyprland, Quickshell, terminal |
| **Untrusted Data Parsing** | `data-workload.slice` | Notebooks, DuckDB, Podman |
| **Local LLM Inference** | `ai-inference.slice` | llama-server |
| **Immutable OS Verification** | (boot chain) | mkosi, dm-verity, LUKS2, A/B |

### 2.2 Hybrid Rust Allocation Strategy

Rust is deployed across the **control plane, privilege boundaries, secret
brokers, and file-inspection workers** — not GPU compositors or tensor math
kernels.

**Rust workspace crates:**
- `domlyctl` — CLI & Config Compiler.
- `ai-supervisor` — Inference Proxy.
- `os-mcp-server` — Agent & Data Bridge.
- `data-quicklook` — Columnar Inspector.
- `first-boot` — Onboarding Wizard.

### 2.3 Security by Design

- **Least privilege** — all services run in confined slices.
- **Encryption in transit** — TLS 1.2+ for all network traffic.
- **Encryption at rest** — LUKS2 for `/etc`, `@var`, `@home`.
- **Secret manager** — SOPS + age in-memory injection, never plaintext on disk.
- **MFA for administrators** — polkit rules with explicit action prompts.

### 2.4 Data Classification

Tag each field as one of: **Public**, **Internal**, **Confidential**, **PII**, **PHI**.
Each class sets its controls.

### 2.5 Audit

Record who did what, when, to which tenant data. Make the audit log append-only.

### 2.6 Observability

Structured logs, metrics, traces, and alerts on SLOs.

### 2.7 Infrastructure as Code

Use version control for all infrastructure.

---

## 3. Build & Development

### 3.1 Base Image

- **Debian 13 ("trixie")** + trixie-backports.
- **Linux 7.0+ backports kernel** (for dmem cgroup v2 controller).
- **Hyprland 0.55.2+** (Lua configuration).
- **Quickshell 0.3.0+** (single-process QML).

### 3.2 Rust Workspace

```bash
# Build all crates
cargo build --workspace

# Run tests
cargo test --workspace

# Lint (CI gate)
cargo clippy --workspace -- -D warnings
```

**Enforce:** `#![forbid(unsafe_code)]` outside audited FFI crates.

### 3.3 mkosi Build

```bash
# Build the OS image
mkosi build

# Build with QEMU for testing
mkosi qemu

# Clean build cache
mkosi clean
```

### 3.4 QEMU Verification Suite

```bash
# Run headless QEMU QA
tests/run-vm-qa.sh
```

**Verify:**
1. Zero failed systemd units and no duplicate session daemons.
2. Enforced AppArmor profiles, default-deny nftables, loopback AI confinement.
3. Survival of Hyprland/Quickshell during synthetic OOM allocation.
4. Schema-Only MCP rejection of mock PII row queries.
5. Clean QEMU screendump renders without QML errors.

---

## 4. Security Invariants

### 4.1 Network Confinement

- **nftables:** default-deny inbound traffic on external interfaces.
- **llama-server:** `IPAddressDeny=any`, `IPAddressAllow=127.0.0.1 ::1`.
- **ai-supervisor:** loopback/Unix socket only, <8 MB target idle RSS.

### 4.2 AppArmor Profiles

Enforced profiles for:
- `llama-server`
- `ai-supervisor`
- `os-mcp-server`
- `data-quicklook` (read-only file descriptors only)

### 4.3 systemd Sandboxing

Custom units shall enable:
- `ProtectSystem=strict`
- `ProtectHome=read-only` (or `true`)
- `NoNewPrivileges=yes`
- `PrivateTmp=yes`
- `ProtectKernelTunables=yes`
- `SystemCallFilter=@system-service`

### 4.4 Secret Broker

- **SOPS + age** ship in the base image.
- `domlyctl secret exec -- <cmd>` decrypts into child-process environment memory.
- **Never write `.env` files to disk.**
- Global Git pre-commit hooks and Claude Code edit hooks scan for and block
  plaintext cloud tokens, API keys, and database DSNs.

### 4.5 Schema-Only MCP Data Firewall (DomGate)

`os-mcp-server` enforces **SCHEMA_ONLY** mode by default:

| Allowed (Schema-Only) | Blocked (Requires Consent) |
|---|---|
| Table names | Raw SELECT row queries |
| Column data types | PII literal extraction |
| Row counts | Full table scans |
| Null ratios | Cross-database joins |
| Structural EXPLAIN plans | Time-bounded sampling |

Agents may inspect metadata, but raw data access requires the user to grant
time-bounded table/file consent via polkit.

---

## 5. Subagent Structure

Five specialist subagents:

| Subagent | Responsibility |
|---|---|
| **os-builder** | mkosi configuration, boot chain, partitions |
| **glass-ui** | Quickshell QML, Hyprland Lua, theming |
| **rust-core** | Control-plane crates, security invariants |
| **sec-auditor** | AppArmor, nftables, polkit, SOPS |
| **vm-qa** | QEMU verification, screendump tests |

---

## 6. Code Quality Gates

### 6.1 Deterministic Hooks

`.claude/settings.json` hooks run on edits:
- `cargo clippy -- -D warnings`
- `qmllint`
- `shellcheck`
- Secret scanners

### 6.2 Key-Path Block

Hooks block agent read/write access to Secure Boot signing keys.

---

## 7. Non-Negotiable Design Defaults

1. **Security by design** — least privilege, encryption in transit/at rest,
   secret manager, MFA for administrators.
2. **Tenant isolation** — put a tenant key on each tenant-owned row. Enforce
   isolation in the data layer, not only in application code.
3. **Entitlements as data** — store tier features and limits as configuration.
4. **Data classification** — tag each field (Public, Internal, Confidential,
   PII, PHI).
5. **Audit** — record who did what, when, to which tenant data. Append-only.
6. **Observability** — structured logs, metrics, traces, alerts on SLOs.
7. **Infrastructure as code** — version control for all infrastructure.

---

## 8. Common Mistakes to Avoid

| Mistake | Correction |
|---|---|
| Writing code before spec approval | Stop. Go back to the earliest incomplete gate. |
| Using plaintext `.env` files | Use `domlyctl secret exec` with SOPS + age. |
| Exposing AI inference to network | Use loopback confinement only. |
| Skipping AppArmor profiles | Enforce profiles for all custom services. |
| Hard-coding entitlements | Store as configuration data. |
| Ignoring OOM slices | Use `session-shell.slice`, `data-workload.slice`, `ai-inference.slice`. |

---

## 9. Reference Documentation

- **Requirements:** `docs/requirements/requirements.md`
- **Architecture:** `docs/architecture/architecture.md`
- **Guides:** `docs/guides/`
- **Runbooks:** `docs/runbooks/`
- **ADRs:** `docs/adr/`

---

## 10. Naming & Branding

**D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

The name honors **Dom**inik and **Lyl**ah, following the tradition of Debian
(Debra + Ian). The acronym maps onto the architecture:

- **Data** — DuckDB/Parquet analytics stack.
- **On-device Models** — hardware-fitted llama.cpp runtime.
- **Locally Yours** — loopback-confined, SOPS + age privacy architecture.

**Domus** (Latin for "home") ties the name to **Data Domains** in data mesh
and lakehouse design.