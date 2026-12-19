# ADR-002: Hybrid Rust Allocation Strategy

## Context

DomlyOS needs to balance:

- **High-velocity interactive graphics** — responsive desktop experience.
- **Untrusted data parsing** — Parquet, Arrow, DuckDB, Iceberg files.
- **Local LLM inference** — GGUF models on-device.
- **Immutable OS verification** — verified boot, dm-verity, LUKS2.

These workloads have different security requirements and resource needs. They
must run in isolated failure domains to prevent one workload from affecting others.

## Decision

DomlyOS deploys Rust across the **control plane, privilege boundaries, secret
brokers, and file-inspection workers** — not GPU compositors or tensor math
kernels.

### Rust Workspace Crates

| Crate | Primary Dependencies | Architectural Responsibility & Security Value |
|---|---|---|
| **domlyctl** (CLI & Config Compiler) | clap, serde, toml, nix, age | Validates and compiles data-only TOML/JSON themes atomically across apps; orchestrates Btrfs snapshots, GPU VRAM claims, disposable Podman lakehouse templates, and SOPS/age in-memory secret injection. |
| **ai-supervisor** (Inference Proxy) | tokio, hyper/axum, sysinfo, zbus | Listens on loopback/Unix socket (<8 MB target idle RSS), lazily spawns llama-server in `ai-inference.slice`, queues concurrent requests during HTTP 503 weight loading, enforces idle unload, and manages dmem/VRAM release. |
| **os-mcp-server** (Agent & Data Bridge) | tokio, serde_json, duckdb, zbus | Exposes typed read-only OS diagnostics, enforces the SCHEMA_ONLY Data Privacy Firewall on local datasets and databases, and routes config patch diffs through interactive polkit authorization. |
| **data-quicklook** (Columnar Inspector) | duckdb (2.0.0), arrow, serde_json | AppArmor-confined read-only worker invoked by Quickshell on Space-bar preview to extract schema, row counts, zone-map bounds, null ratios, and a 50-row slice from Parquet, Arrow, DuckDB, DuckLake, and Iceberg files. |
| **first-boot** (Onboarding Wizard) | ratatui / QML bridge, nix | Guides LUKS2/TPM2 enrollment, Secure Boot MOK enrollment (when NVIDIA sysext is selected), keyboard/layout selection (tiling vs. floating default), and hardware-fitted GGUF model selection. |

## Consequences

### Positive

- **Memory safety:** Rust prevents buffer overflows, use-after-free, and other
  common vulnerabilities.
- **Performance:** Static single-binary compilation removes Python/Node runtime
  overhead in RAM.
- **Security:** Memory-safety enforcement mitigates parser and D-Bus/polkit bugs.
- **Maintainability:** Type system catches errors at compile time.

### Negative

- **Learning curve:** Rust has a steeper learning curve than Python or JavaScript.
- **Compilation time:** Rust compilation is slower than interpreted languages.
- **Development overhead:** More verbose syntax for some operations.

### Neutral

- **Ecosystem:** Rust ecosystem is growing rapidly.
- **Adoption:** Increasing number of companies use Rust in production.

## Alternatives Considered

### Alternative 1: Python for Control Plane

**Description:** Use Python for control-plane services.

**Reasons not adopted:**
- Python has runtime overhead (interpreter, garbage collector).
- Memory safety not guaranteed.
- Slower startup times.

### Alternative 2: Go for Control Plane

**Description:** Use Go for control-plane services.

**Reasons not adopted:**
- Go has garbage collector (less predictable latency).
- Lower memory safety guarantees (no ownership model).
- Runtime overhead (goroutine scheduler).

### Alternative 3: C++ for Control Plane

**Description:** Use C++ for control-plane services.

**Reasons not adopted:**
- Manual memory management (error-prone).
- Slow compilation times.
- Complex build system.

## References

- [The Rust Book](https://doc.rust-lang.org/book/)
- [DomlyOS Architecture](../architecture/architecture.md)

## Audit

- **Date:** 2026-12-19
- **Auditor:** AI systems-architect
- **Findings:** Architecture sound, isolation complete.