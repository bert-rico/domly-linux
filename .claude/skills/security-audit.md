---
name: security-audit
description: Run the DomlyOS security audit (AppArmor, nftables, polkit, sandboxing, audit logging).
---

# /security-audit — Security Audit

> Workflow skill: runs the DomlyOS security audit across all four domains
> (database, storage, network, secrets) per `docs/security/audit.md`.

## Usage

```
/security-audit [--domain database|storage|network|secrets] [--report]
```

## Steps

1. **Run the audit script** (`scripts/security-audit.sh`):
   - Database: tenant isolation, RLS policies, data classification tags.
   - Storage: LUKS2 encryption, dm-verity, append-only audit log.
   - Network: default-deny nftables, loopback AI confinement, TLS 1.2+.
   - Secrets: SOPS + age in-memory injection, no plaintext on disk.

2. **Verify enforced profiles**:
   - AppArmor profiles for `llama-server`, `ai-supervisor`, `os-mcp-server`,
     `data-quicklook` (read-only file descriptors only).
   - systemd sandboxing for all custom units (`ProtectSystem=strict`,
     `ProtectHome=read-only`, `NoNewPrivileges=yes`, `PrivateTmp=yes`,
     `ProtectKernelTunables=yes`, `SystemCallFilter=@system-service`).

3. **Generate the audit report**:
   - Compliant / non-compliant checklist.
   - Security waiver requests.
   - Data-flow traces.
   - Vulnerability scans.
   - Security timeline.
   - Risk matrix.

## Exit criteria

- All security invariants enforced and verified (AppArmor, nftables, polkit,
  sandboxing, audit logging, TLS, tenant isolation, data classification).
- Custom daemon hardening score ≤ 2.0 numeric exposure score per custom
  service (`systemd-analyze security <unit>` automated CI threshold gate).