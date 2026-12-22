# Architecture Decision Records (ADRs)

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

This directory contains Architecture Decision Records (ADRs) for DomlyOS.

---

## What is an ADR?

An **Architecture Decision Record (ADR)** is a document that captures a
significant architectural decision. ADRs are:

- **Significant** — affects 2+ teams or 3+ weeks.
- **Impactful** — changes security posture, public API, or architecture.
- **Irreversible** — hard to reverse once implemented.

---

## ADR Template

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

## ADR Index

| ADR | Title | Status | Date |
|---|---|---|---|
| [ADR-001](./ADR-001-four-plane-architecture.md) | Four-Plane Privilege & Resource Model | Accepted | 2026-12-19 |
| [ADR-002](./ADR-002-hybrid-rust-allocation.md) | Hybrid Rust Allocation Strategy | Accepted | 2026-12-19 |
| [ADR-003](./ADR-003-zero-plaintext-secret-broker.md) | Zero-Plaintext Secret Broker | Accepted | 2026-12-19 |
| [ADR-004](./ADR-004-schema-only-mcp-firewall.md) | Schema-Only MCP Data Firewall | Accepted | 2026-12-19 |
| [ADR-005](./ADR-005-oom-resilient-slices.md) | OOM-Resilient cgroup Slices | Accepted | 2026-12-19 |
| [ADR-006](./ADR-006-verified-boot-chain.md) | Verified Boot & Dual A/B dm-verity | Accepted | 2026-12-19 |
| [ADR-007](./ADR-007-rootless-podman-oci.md) | Rootless Podman 5.x & Auto-CDI | Accepted | 2026-12-19 |
| [ADR-008](./ADR-008-adaptive-glass-architecture.md) | Adaptive Glass & iGPU Battery Guard | Accepted | 2026-12-19 |
| [ADR-009](./ADR-009-declarative-monorepo.md) | Declarative Monorepo Layout | Accepted | 2026-12-19 |
| [ADR-010](./ADR-010-headless-qemu-qa.md) | Headless QEMU Verification Suite | Accepted | 2026-12-19 |
| [ADR-011](./ADR-011-vram-aware-model-recommendations.md) | VRAM-Aware Model Recommendations | Accepted | 2026-12-20 |

---

## When to Write an ADR

**Write an ADR when:**
- Making a significant architectural change.
- Changing security posture.
- Adding/removing major dependencies.
- Changing the public API.
- Improving performance (or introducing breaking changes).

**Don't write an ADR when:**
- Making minor bug fixes.
- Changing internal implementation details.
- Updating documentation.

---

## ADR Process

1. **Create a branch** — from `main`.
2. **Write the ADR** — use the template above.
3. **Submit a PR** — for review and discussion.
4. **Get approval** — requires tech lead sign-off.
5. **Merge the ADR** — once approved, the ADR becomes permanent.
6. **Implement the change** — create an implementation task.

---

## ADR Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Draft: Create ADR
    Draft --> Review: Submit PR
    Review --> Approved: Tech lead approves
    Review --> Changes: Feedback requested
    Changes --> Review: Resubmit
    Approved --> Implemented: Create implementation task
    Implemented --> [*]: Done
```

---

## Security Considerations

ADRs are security-sensitive documents. They:

- **Reveal architectural decisions** — which can be exploited.
- **Document security controls** — which may have weaknesses.
- **Show migration paths** — which may be incomplete.

**Recommendations:**
- Keep ADRs in a **private repo** until implementation.
- **Redact sensitive details** (IPs, hostnames, paths).
- **Review ADRs** before sharing externally.

---

## Resources

- **ADR GitHub:** https://adr.github.io/
- **MADR Template:** https://adr.github.io/madr/
- **Why ADRs:** https://documents.dragonfly.dev/tech-architecture/technical-architecture-records/

---

**Compiled with ☕ and Overfitted to Perfection By Bert Rico**

*Data & On-device Models, Locally Yours — because your data deserves respect.*