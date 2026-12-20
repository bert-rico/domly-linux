# Rust Security Rules

> Path-scoped rule: applies to `crates/**/*.rs` and `Cargo.toml`.

## Allocation strategy (ADR-002)

Rust is deployed across the **control plane, privilege boundaries, secret
brokers, and file-inspection workers** — not GPU compositors or tensor math
kernels.

**Rust workspace crates:**
- `domlyctl` — CLI & Config Compiler.
- `ai-supervisor` — Inference Proxy.
- `os-mcp-server` — Agent & Data Bridge.
- `data-quicklook` — Columnar Inspector.
- `first-boot` — Onboarding Wizard.

## Safety invariants

- `#![forbid(unsafe_code)]` outside audited FFI crates.
- No `unsafe` blocks without explicit audit and justification.
- Memory-safe by construction: no raw pointers, no `transmute`, no `union`
  without audited FFI.

## Security by design

- **Least privilege** — all services run in confined slices.
- **Encryption in transit** — TLS 1.2+ for all network traffic.
- **Encryption at rest** — LUKS2 for `/etc`, `@var`, `@home`.
- **Secret manager** — SOPS + age in-memory injection, never plaintext on disk.
- **MFA for administrators** — polkit rules with explicit action prompts.

## Network confinement

- **nftables:** default-deny inbound traffic on external interfaces.
- **llama-server:** `IPAddressDeny=any`, `IPAddressAllow=127.0.0.1 ::1`.
- **ai-supervisor:** loopback/Unix socket only, <8 MB target idle RSS.

## systemd sandboxing

Custom units shall enable:
- `ProtectSystem=strict`
- `ProtectHome=read-only` (or `true`)
- `NoNewPrivileges=yes`
- `PrivateTmp=yes`
- `ProtectKernelTunables=yes`
- `SystemCallFilter=@system-service`

## Verification

- `cargo clippy --workspace -- -D warnings` (CI gate).
- `cargo test --workspace` (CI gate).
- Custom daemon hardening score ≤ 2.0 numeric exposure score per custom
  service (`systemd-analyze security <unit>` automated CI threshold gate).