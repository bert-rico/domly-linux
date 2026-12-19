# DomlyOS Developer Guide

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

This guide is for developers building on or extending DomlyOS.

---

## 1. Development Environment

### 1.1 Prerequisites

- **Debian 13** or **Ubuntu 24.04** host (for mkosi).
- **Docker** or **Podman** (for containerized builds).
- **QEMU** (for headless VM testing).
- **rustup** (for Rust toolchain).
- **just** (command runner, optional).

### 1.2 Initial Setup

```bash
# Clone the monorepo
git clone https://github.com/domlyos/domlyos
cd domlyos

# Initialize the build environment
mkosi virtualize --clean

# Enter the chroot
mkosi chroot
```

---

## 2. Project Structure

```
domlyos/
├── AGENTS.md                          # Agent instructions (this file's sibling)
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

---

## 3. Build System

### 3.1 mkosi Configuration

The build system uses `mkosi` with Debian 13 + trixie-backports:

```ini
# mkosi/mkosi.conf
[Distribution]
Distribution=debian
Version=trixie
Components=main,contrib,non-free
Components=trixie-backports
```

**Key packages:**
- `linux-image-amd64` (7.0+ from backports)
- `hyprland` (0.55.2+)
- `quickshell` (0.3.0+)
- `duckdb` (2.0.0)
- `podman` (5.x)
- `llama.cpp` (from source)

### 3.2 Partition Layout

```
# mkosi/mkosi.repart/
[Partition]
Type=esp
Size=512M
MountPoint=/efi

[Partition]
Type=xboot.data
Size=128M
MountPoint=/boot

[Partition]
Type=root
Size=20G
MinSize=8G
Format=btrfs
MountPoint=/
```

**Security features:**
- **dm-verity** — protected /usr partition.
- **LUKS2** — encrypted /etc, @var, @home.
- **A/B** — atomic updates with single-reboot rollback.

### 3.3 Build Commands

```bash
# Build the image
mkosi build

# Build with caching
mkosi build --cache

# Build without caching
mkosi build --clean

# Enter the chroot
mkosi chroot

# Run in QEMU
mkosi qemu
```

---

## 4. Rust Workspace

### 4.1 Workspace Structure

```toml
# Cargo.toml
[workspace]
members = [
  "crates/domlyctl",
  "crates/ai-supervisor",
  "crates/os-mcp-server",
  "crates/data-quicklook",
  "crates/first-boot",
]
resolver = "2"

[workspace.dependencies]
anyhow = "1.0"
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1.0", features = ["full"] }
```

### 4.2 Crate Responsibilities

| Crate | Responsibility |
|---|---|
| **domlyctl** | CLI, theme compiler, secret broker, GPU VRAM management |
| **ai-supervisor** | Inference proxy, lazy-load llama-server, queue requests |
| **os-mcp-server** | MCP tools, Schema-Only firewall, polkit integration |
| **data-quicklook** | Columnar inspection, DuckDB integration, read-only worker |
| **first-boot** | Onboarding wizard, LUKS2/TPM2 enrollment, model selection |

### 4.3 Building Rust Crates

```bash
# Build all crates
cargo build --workspace

# Build specific crate
cargo build -p domlyctl

# Build with optimizations
cargo build --workspace --release

# Run tests
cargo test --workspace

# Run specific test
cargo test -p domlyctl --test integration_test

# Lint
cargo clippy --workspace -- -D warnings
```

### 4.4 Enforcing rust forb (unsafe_code)]

```toml
# Cargo.toml
[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
all = "deny"
pedantic = "deny"
```

---

## 5. Security Invariants

### 5.1 AppArmor Profiles

Each crate has an AppArmor profile:

```
# security/apparmor/domlyctl.profile
#/usr/bin/domlyctl {
  # Allow access to config files
  /etc/domly/** r,
  /usr/share/domly/** r,
  ~/.config/domly/** rw,

  # Allow access to secrets
  /usr/bin/sops r,
  /usr/bin/age r,

  # Network access (loopback only)
  network inet,
  network inet6,
}
```

### 5.2 systemd Sandbox

```ini
# security/systemd/domlyctl.service
[Unit]
Description=DomlyOS control plane
After=network.target

[Service]
Type=notify
ExecStart=/usr/bin/domlyctl daemon
User=domly
Group=domly
CacheDirectory=domly
Environment=HOME=%h/.local/share/domly

# Security invariants
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=read-only
ReadWritePaths=%h/.local/share/domly
PrivateTmp=true
ProtectKernelTunables=true
ProtectControlGroups=true
RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6
RestrictNamespaces=true
LockPersonality=true
MemoryDenyWriteExecute=true
RestrictRealtime=true
RestrictSUIDSGID=true
SystemCallArchitectures=native
SystemCallFilter=@system-service
SystemCallFilter=~@privileged @resources

[Install]
WantedBy=multi-user.target
```

### 5.3 polkit Rules

```javascript
# security/polkit/org.domlyos.policy1
polkit.addRule(function(action, subject) {
  if (action.id == "org.domlyos.control-plane.restart" &&
      subject.isInGroup("sudo")) {
    return polkit.Result.YES;
  }
});
```

---

## 6. Testing

### 6.1 Unit Tests

```bash
# Run all tests
cargo test --workspace

# Run tests with coverage
cargo test --workspace --coverage

# Run specific test
cargo test -p domlyctl --test config_compiler
```

### 6.2 Integration Tests

```bash
# Run integration tests
cargo test --workspace --test integration_test
```

### 6.3 QEMU Verification

```bash
# Run QEMU verification suite
tests/run-vm-qa.sh
```

**Verification checklist:**
- Zero failed systemd units.
- Enforced AppArmor profiles.
- Active dm-verity.
- No duplicate session daemons.
- Synthetic OOM test passes.
- Screendump visual tests pass.

---

## 7. Contributing

### 7.1 Code Standards

- **Language:** Rust (2021 edition, with `unsafe_code` forbidden).
- **Formatting:** `rustfmt` with `rustfmt.toml`.
- **Linting:** `clippy` with `-D warnings`.
- **Testing:** TDD (test-first, always).
- **Security:** Every PR runs security audit.

### 7.2 PR Process

1. **Create a branch** — from `main`.
2. **Write tests** — red → green → refactor.
3. **Run tests** — `cargo test --workspace`.
4. **Run lints** — `cargo clippy --workspace -- -D warnings`.
5. **Commit** — conventional commits format.
6. **Push** — `git push -u origin feature-name`.
7. **Open PR** — link to issue, describe changes.

### 7.3 Commit Message Format

```
type(scope): description

[optional body]

[optional footer]
```

**Types:** `feat`, `fix`, `chore`, `docs`, `test`, `refactor`, `perf`, `ci`

**Example:**
```
feat(domlyctl): add theme compiler

- Implement TOML/JSON token validation
- Add atomic theme apply function
- Close #123
```

---

## 8. API Reference

### 8.1 domlyctl CLI

```bash
# Initialize new project
domlyctl init <directory>

# Apply theme
domlyctl theme apply <theme-file>

# Manage secrets
domlyctl secret init
domlyctl secret exec -- <command>
domlyctl secret list

# Manage GPU
domlyctl gpu claim
domlyctl gpu release
domlyctl gpu status

# Manage AI models
domlyctl ai install <model>
domlyctl ai list
domlyctl ai recommend

# Manage pods
domlyctl pod up <template>
domlyctl pod down <template>
domlyctl pod list
```

### 8.2 os-mcp-server MCP

| Tool | Description |
|---|---|
| `get_journal_errors` | Read recent journal errors |
| `inspect_coredump` | Parse coredump for diagnostics |
| `get_resource_pressure` | Check CPU/memory/I/O pressure |
| `search_os_manual` | Search DomlyOS documentation |
| `list_themes` | List available themes |
| `propose_config_patch` | Propose config changes (polkit-gated) |
| `switch_theme` | Switch active theme (polkit-gated) |
| `manage_pod` | Manage lakehouse pods (polkit-gated) |

---

## 9. Architecture Decision Records

See `docs/adr/` for existing ADRs.

### 9.1 When to Write an ADR

**Write an ADR when:**
- Making a significant architectural change.
- Changing security posture.
- Adding/removing major dependencies.
- Changing the public API.
- Improving performance (or introducing breaking changes).

**What counts as "significant"?**
- Changes affecting 2+ teams or 3+ weeks.
- Changes requiring migration or rollback strategy.
- Changes to security or privacy.
- Changes that slightly exist but improve significantly.
- Changes that are simple but might need clarification later.

### 9.2 ADR Template

```markdown
# ADR-N: Title

## Context
What is the issue that we're seeing that is motivating this decision or change?

## Decision
What is the change that we're proposing and/or doing?

## Consequences
What becomes easier or more difficult to do because of this change?
```

---

## 10. Security Audit

### 10.1 Monthly Audit

The security cluster generates a monthly report:

- Compliant / non-compliant checklist.
- Security waiver requests.
- Data-flow traces.
- Vulnerability scans.
- Security timeline.
- Risk matrix.

### 10.2 Database Security Audit

```bash
# Run database security audit
./scripts/security-audit.sh database
```

**Checklist:**
- Row-level security is enabled.
- PII tags are present.
- Indexes exist.
- PostgreSQL 18 compliant.
- RLS policies enforced.

---

## 11. Resources

- **Documentation:** https://docs.domlyos.org
- **Issue tracker:** https://github.com/domlyos/domlyos/issues
- **Community:** https://discussions.domlyos.org
- **Email:** [email protected]

---

**Made with ❤️ by the DomlyOS Team**

*Data & On-device Models, Locally Yours — because your data deserves respect.*