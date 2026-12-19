# DomlyOS Documentation

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

Welcome to the DomlyOS documentation. This directory contains all official
documentation for DomlyOS.

---

## Documentation Structure

```
docs/
├── README.md                 # This file
├── requirements/              # Requirements specifications
│   └── requirements.md
├── architecture/              # Architecture specifications
│   └── architecture.md
├── guides/                    # User and developer guides
│   ├── getting-started.md
│   ├── user-guide.md
│   └── developer-guide.md
├── runbooks/                  # Operational runbooks
│   ├── operations.md
│   └── troubleshooting.md
└── adr/                     # Architecture Decision Records
    ├── README.md
    ├── ADR-001-four-plane-architecture.md
    ├── ADR-002-hybrid-rust-allocation.md
    ├── ADR-003-zero-plaintext-secret-broker.md
    └── ADR-004-010-advanced-architecture.md
```

---

## Quick Start

**New to DomlyOS?** Start here:

1. **[Getting Started](./guides/getting-started.md)** — Installation and first steps.
2. **[User Guide](./guides/user-guide.md)** — Daily use and workflows.
3. **[Architecture](./architecture/architecture.md)** — System design and principles.

**Developer?** Start here:

1. **[Developer Guide](./guides/developer-guide.md)** — Building on or extending DomlyOS.
2. **[Architecture](./architecture/architecture.md)** — System design and principles.
3. **[ADRs](./adr/README.md)** — Architecture decisions.

**Operator?** Start here:

1. **[Operations Runbook](./runbooks/operations.md)** — Daily operations.
2. **[Troubleshooting Runbook](./runbooks/troubleshooting.md)** — Common issues.

---

## Documentation Standards

All documentation must:

- **Be declarative** — describe what is, not how to do it.
- **Be verified** — test all code before publishing.
- **Be versioned** — follow semver for breaking changes.
- **Be accessible** — use plain language, avoid jargon.
- **Be consistent** — use standard terminology.

---

## Versioning

Each document has a version in its header:

```markdown
# Document Title

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

Status: **v2.0 — Validated Architectural Baseline**
Date: December 19, 2026
```

---

## Contributing

To contribute to documentation:

1. Fork the repo.
2. Create a branch.
3. Write your changes.
4. Submit a PR.

---

## Resources

- **GitHub:** https://github.com/domlyos/domlyos
- **Issue tracker:** https://github.com/domlyos/domlyos/issues
- **Discussions:** https://discussions.domlyos.org

---

**Made with ❤️ by the DomlyOS Team**

*Data & On-device Models, Locally Yours — because your data deserves respect.*