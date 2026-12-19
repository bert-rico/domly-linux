# Contributing to DomlyOS

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

Thank you for your interest in contributing to DomlyOS! This document
provides guidelines for contributing to the project.

---

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [How to Contribute](#how-to-contribute)
- [Development Setup](#development-setup)
- [Code Standards](#code-standards)
- [Testing Requirements](#testing-requirements)
- [Pull Request Process](#pull-request-process)
- [Commit Message Guidelines](#commit-message-guidelines)
- [Security Review](#security-review)
- [Community](#community)

---

## Code of Conduct

This project adheres to the [Contributor Covenant](https://www.contributor-covenant.org/).
By participating, you are expected to uphold this code. Please report
unacceptable behavior to [conduct@domlyos.org](mailto:conduct@domlyos.org).

### Our Pledge

We as members, contributors, and leaders pledge to make participation in our
community a harassment-free experience for everyone, regardless of age, body
size, visible or invisible disability, ethnicity, sex characteristics, gender
identity and expression, level of experience, education, socio-economic status,
nationality, personal appearance, race, religion, or sexual identity and
orientation.

---

## Getting Started

1. Fork the repository on GitHub.
2. Clone your fork locally:
   ```bash
   git clone https://github.com/YOUR_USERNAME/domlyos.git
   cd domlyos
   ```
3. Add the upstream remote:
   ```bash
   git remote add upstream https://github.com/domlyos/domlyos.git
   ```
4. Create a branch for your work:
   ```bash
   git checkout -b feature/your-feature-name
   ```

---

## How to Contribute

### Reporting Bugs

Before creating a bug report:

1. **Check the documentation** — look in the `docs/` directory.
2. **Search existing issues** — someone may have already reported it.
3. **Collect information** — gather the following:
   - DomlyOS version.
   - Hardware specifications.
   - Error messages and logs.
   - Steps to reproduce.

To create a bug report, open a new issue on the GitHub issue tracker. Include:

- A clear, descriptive title.
- A detailed description of the problem.
- Steps to reproduce.
- Expected behavior.
- Actual behavior.
- Screenshots (if applicable).

### Suggesting Features

Before suggesting a feature:

1. **Check the documentation** — see if it already exists.
2. **Search existing issues** — someone may have already suggested it.

To suggest a feature, open a new issue on the GitHub issue tracker. Include:

- A clear, descriptive title.
- A detailed description of the proposed feature.
- Explanation of why it would be useful.
- Any possible drawbacks or alternatives.

### Pull Requests

Pull requests are the primary way to contribute code. Before submitting:

1. **Create a branch** — branch from `main`.
2. **Write tests** — your PR should include tests.
3. **Update documentation** — update `docs/` if needed.
4. **Follow code standards** — see [Code Standards](#code-standards).
5. **Pass all tests** — ensure CI passes.

---

## Development Setup

### Prerequisites

- **Debian 13** or **Ubuntu 24.04** host (for mkosi).
- **Docker** or **Podman** (for containerized builds).
- **QEMU** (for headless VM testing).
- **rustup** (for Rust toolchain).
- **just** (command runner, optional).

### Initial Setup

```bash
# Clone the repository
git clone https://github.com/domlyos/domlyos.git
cd domlyos

# Initialize the build environment
mkosi virtualize --clean

# Enter the chroot
mkosi chroot
```

### Build the Project

```bash
# Build all crates
cargo build --workspace

# Build specific crate
cargo build -p domlyctl

# Build with optimizations
cargo build --workspace --release
```

### Run Tests

```bash
# Run all tests
cargo test --workspace

# Run specific test
cargo test -p domlyctl --test integration_test
```

---

## Code Standards

### Rust

- **Edition:** Rust 2021.
- **Unsafe code:** `#![forbid(unsafe_code)]` outside audited FFI crates.
- **Formatting:** `rustfmt` with `rustfmt.toml`.
- **Linting:** `clippy` with `-D warnings`.

```bash
# Format code
cargo fmt --all

# Lint code
cargo clippy --workspace -- -D warnings
```

### QML (Quickshell)

- **Version:** Quickshell 0.3.0+.
- **Formatting:** `qmllint` for syntax checking.
- **Style:** Use 2-space indentation.

```bash
# Lint QML
qmllint config/quickshell/
```

### Lua (Hyprland)

- **Version:** Lua 5.1+ (LuaJIT).
- **Formatting:** `lua-format` with `.luaurc`.

```bash
# Lint Lua
lua-format --check config/hypr/
```

### TOML/JSON

- **Formatting:** 2-space indentation, trailing commas.
- **Validation:** `toml-validate` for TOML files.

```bash
# Validate TOML
toml-validate config/themes/
```

---

## Testing Requirements

### Unit Tests

- Each crate should have unit tests (`#[cfg(test)]` modules).
- Run tests with `cargo test`.

### Integration Tests

- Integration tests live in `tests/` directories.
- Test cross-crate functionality.

### QEMU Verification

- All changes must pass QEMU verification.
- Run `tests/run-vm-qa.sh` before submitting.

```bash
# Run QEMU verification suite
tests/run-vm-qa.sh
```

### Security Audit

- All PRs undergo security review.
- Monthly security audits generate a report.

```bash
# Run security audit
./scripts/security-audit.sh
```

---

## Pull Request Process

1. **Update your fork** — keep your fork in sync with `main`.
2. **Create a branch** — branch from `main`.
3. **Make changes** — make your changes in the appropriate files.
4. **Write tests** — add tests for new functionality.
5. **Update documentation** — update `docs/` if needed.
6. **Run tests** — ensure all tests pass.
7. **Check formatting** — run `cargo fmt` and `qmllint`.
8. **Commit** — use conventional commits format.
9. **Push** — push to your fork.
10. **Open a PR** — open a PR against `main`.

### PR Title Format

PR titles must follow the conventional commits format:

```
type(scope): description
```

**Types:** `feat`, `fix`, `chore`, `docs`, `test`, `refactor`, `perf`, `ci`

**Examples:**

- `feat(domlyctl): add new theme compiler`
- `fix(quickshell): resolve crash on startup`
- `docs: update getting started guide`

### PR Description

PR descriptions should include:

- **Summary** — what does this PR do?
- **Motivation** — why is this change needed?
- **Related issues** — link to related issues.
- **Testing** — how has this been tested?
- **Screenshots** — if applicable.

---

## Commit Message Guidelines

Commit messages must follow the [conventional commits](https://www.conventionalcommits.org/) specification.

### Format

```
type(scope): description

[optional body]

[optional footer]
```

### Types

| Type | Description |
|---|---|
| `feat` | New feature |
| `fix` | Bug fix |
| `chore` | Maintenance task |
| `docs` | Documentation changes |
| `test` | Test additions or changes |
| `refactor` | Code refactoring |
| `perf` | Performance improvements |
| `ci` | CI/CD changes |

### Scope

The scope should be the crate or component affected:

- `domlyctl` — CLI and config compiler.
- `ai-supervisor` — Inference proxy.
- `os-mcp-server` — Agent and data bridge.
- `data-quicklook` — Columnar inspector.
- `first-boot` — Onboarding wizard.

### Examples

```
feat(domlyctl): add theme compiler

- Implement TOML/JSON token validation
- Add atomic theme apply function
- Close #123
```

```
fix(quickshell): resolve crash on startup

- Add null check for config loading
- Fix #456
```

---

## Security Review

All PRs undergo security review before merging. Reviewers check:

- [ ] No hardcoded secrets or credentials.
- [ ] No SQL injection or command injection risks.
- [ ] Input validation on all user inputs.
- [ ] Output encoding on all rendered data.
- [ ] AppArmor profiles updated for new functionality.
- [ ] Systemd sandboxing maintained.
- [ ] polkit rules updated for new actions.
- [ ] No privileged code without clear justification.
- [ ] Network access minimized.
- [ ] Memory safety (Rust ownership, no unsafe code).

### Security Audit Process

Monthly security audits generate:

- Compliant / non-compliant checklist.
- Security waiver requests.
- Data-flow traces.
- Vulnerability scans.
- Security timeline.
- Risk matrix.

See `docs/security/` for the full audit schedule and reports.

---

## Community

### Communication Channels

| Channel | Purpose |
|---|---|
| [GitHub Issues](https://github.com/domlyos/domlyos/issues) | Bug reports and feature requests |
| [GitHub Discussions](https://github.com/domlyos/domlyos/discussions) | General discussion |
| [Discord](https://discord.gg/domlyos) | Real-time chat |
| [Twitter/X](https://twitter.com/domlyos) | Announcements |

### Getting Help

- **Documentation:** `docs/` directory
- **Community:** GitHub Discussions
- **Email:** [community@domlyos.org](mailto:community@domlyos.org)

---

## Recognition

Contributors are recognized in:

- **RELEASE NOTES** — for significant contributions.
- **README** — for core team members.
- **CONTRIBUTORS.md** — for all contributors.

### Recognition Criteria

Recognition goes to contributors who:

- Implement significant features or fixes.
- Improve documentation.
- Help with code reviews.
- Provide feedback on issues and PRs.

---

## License

By contributing to DomlyOS, you agree that your contributions will be licensed
under the MIT License. See [LICENSE](LICENSE) for the full text.

---

## Resources

- **DomlyOS Documentation:** https://docs.domlyos.org
- **Community:** https://discussions.domlyos.org
- **Issue tracker:** https://github.com/domlyos/domlyos/issues

---

**Made with ❤️ by the DomlyOS Team**

*Data & On-device Models, Locally Yours — because your data deserves respect.*