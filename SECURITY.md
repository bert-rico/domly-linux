# Security Policy

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

DomlyOS is a security-first distribution with defense-in-depth architecture.
This document describes the security features, vulnerability reporting process,
and security audit procedures.

---

## Supported Versions

| Version | Status | Supported |
|---|---|---|
| 1.0.x ("Prism") | Current | ✅ |
| 0.9.x ("Obsidian") | Previous | ⚠️ (security fixes only) |

---

## Security Architecture

DomlyOS implements a **defense-in-depth** strategy with multiple layers of
security:

### 1. Hardware & Boot Security

- **UEFI Secure Boot** — signed UKI (Unified Kernel Images)
- **dm-verity** — read-only /usr partition with integrity verification
- **LUKS2 encryption** — /etc, @var, @home encrypted at rest
- **TPM 2.0** — optional PCR sealing for disk decryption

### 2. Network Security

- **nftables** — default-deny inbound firewall
- **Loopback-only AI** — llama-server confined to 127.0.0.1
- **No external egress** — AI inference has no network access

### 3. Process Sandboxing

- **AppArmor** — mandatory access control for all services
- **systemd sandboxing** — ProtectSystem=strict, NoNewPrivileges=yes
- **cgroup slices** — isolated memory/CPU per workload class

### 4. Secret Management

- **SOPS + age** — in-memory secret injection, never on disk
- **Git pre-commit hooks** — secret detection and blocking
- **Claude Code hooks** — scan for hardcoded secrets

### 5. Data Privacy

- **Schema-Only MCP Firewall** — block raw data access by default
- **polkit** — explicit authorization for system changes
- **Audit logging** — all system changes logged

---

## Security Best Practices

For DomlyOS users:

1. **Keep system updated** — install security patches regularly.
2. **Use disk encryption** — enable LUKS2 during installation.
3. **Configure firewall** — maintain default-deny inbound rules.
4. **Manage secrets carefully** — never commit secrets to git.
5. **Use SOPS + age** — for all secret management.
6. **Review audit logs** — monitor system logs regularly.
7. **Lock your screen** — set a short timeout.
8. **Use AppArmor** — don't disable profiles.
9. **Backup regularly** — maintain system backups.
10. **Verify signatures** — check DMG/GPG signatures before installing.

---

## Vulnerability Reporting

### Supported Scopes

The following vulnerability types are within scope:

- **Code execution** — remote code execution vulnerabilities.
- **Privilege escalation** — local privilege escalation.
- **Memory safety** — buffer overflows, use-after-free.
- **Injection** — SQL injection, command injection.
- **Authentication** — authentication bypasses.
- **Authorization** — authorization bypasses.
- **Secret exposure** — hardcoded secrets in code.

### Out of Scope

The following are out of scope:

- Vulnerabilities in third-party software.
- Social engineering attacks.
- Physical access attacks.
- Denial of service attacks.
- Hardware side-channel attacks.

### Reporting a Vulnerability

To report a security vulnerability:

1. **Email** — [security@domlyos.org](mailto:security@domlyos.org)
2. **GitHub** — Use GitHub's private vulnerability reporting feature.
3. **Discussions** — For security discussions, use the private repository.

**Do not** open public GitHub issues for security vulnerabilities.

### When to Report

Report security vulnerabilities when:

- A zero-day vulnerability is discovered.
- A dependency is compromised.
- You find a secret in the codebase.
- You discover a misconfiguration.

---

## Security Audit Process

DomlyOS implements a monthly security audit:

### Monthly Audit

Each month, the security cluster generates:

1. **Compliance checklist** — against security best practices.
2. **Rationale for waiver requests** — justifying any deviations.
3. **Data-flow traces** — map data movement for audit.
4. **Security timeline** — track audit time.
5. **Risk matrix** — rate severity and likelihood.
6. **Vulnerability scan** — run security scans.
7. **Security timeline** — track audit time.

### Database Security Audit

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

### Storage Audit

```bash
# Run storage security audit
./scripts/security-audit.sh storage
```

**Checklist:**

- ACLs are configured.
- Audit logging is on.
- Buckets are private.
- Encryption is enabled.
- Versioning is configured.

### Network Audit

```bash
# Run network security audit
./scripts/security-audit.sh network
```

**Checklist:**

- Firewall rules are reviewed.
- Ports are closed.
- TLS is configured.
- Network policies are defined.

### Secret Management Audit

```bash
# Run secret management audit
./scripts/security-audit.sh secrets
```

**Checklist:**

- SOPS is used.
- age encryption is used.
- .env files are blocked.
- Secrets are reviewed.

---

## Security Waivers

Security waivers are requested when:

1. **Third-party dependencies** — upstream code has known issues.
2. **Emergency patches** — time-sensitive fixes.
3. **False positives** — detected issues are not actual vulnerabilities.
4. **Reasonable risk** — vulnerability impact is low.

### Waiver Request

To request a waiver:

1. Create a `SECURITY_WAIVER_<ID>.md` file.
2. Document the vulnerability.
3. Describe the justification.
4. Submit to the security cluster for review.

### Waiver Approval

Waivers require:

- **Security team** approval.
- **Design partner** sign-off.
- **Expiry date** — set for one year.

---

## Security Updates

Security updates are released as needed. Each security update includes:

- Security fix description.
- CVE reference (if applicable).
- Impact assessment.
- Migration guide.

### Update Strategy

> **NOTE** — DomlyOS updates are atomic and automated.

When an update is released:

1. **Orchestrator** runs on the affected host.
2. **Downloads** — new image is downloaded.
3. **Verifies** — checks SHA checksum.
4. **Switches** — atomic update.
5. **Reboots** — installs updates.
6. **Completes** — rollback on failure.

---

## Security Framework

DomlyOS implements a comprehensive security framework:

| Domain | Status |
|---|---|
| **Boot Chain** | ✅ Verified (dm-verity, LUKS2, Secure Boot) |
| **Network** | ✅ Secured (default-deny nftables) |
| **Process** | ✅ Sandboxed (AppArmor, systemd) |
| **Secrets** | ✅ Encrypted (SOPS + age) |
| **Data** | ✅ Protected (Schema-Only firewall) |
| **Audit** | ✅ Active (journalctl, systemd) |

---

## Compliance

### Compliance Standards

- **SOC 2 Type II** — achieve by Q4 2026.
- **ISO 27001** — achieve by Q4 2026.
- **GDPR** — achieve by Q1 2026.
- **HIPAA** — achieve by Q3 2026.

### Security Controls

| Control | Implementation | Status |
|---|---|---|
| **RBAC** | Role-based access control | ✅ Implemented |
| **Audit** | Audit logging | ✅ Implemented |
| **Encryption** | TLS 1.3 in transit, AES-256 at rest | ✅ Implemented |
| **Network** | Default-deny firewall | ✅ Implemented |
| **Secrets** | SOPS + age encryption | ✅ Implemented |
| **Patch Management** | Monthly updates | ✅ In progress |
| **Incident Response** | Incident response plan | ✅ In progress |

---

## Security Resources

### DomlyOS Security Documentation

- [Security architecture](docs/architecture/security.md)
- [Security audit](docs/security/audit.md)
- [Security best practices](docs/security/best-practices/)
- [Security roadmap](docs/security/roadmap.md)

### External Resources

- [Debian Security](https://www.debian.org/security/)
- [NVD (National Vulnerability Database)](https://nvd.nist.gov/)
- [OWASP](https://owasp.org/)
- [Wayland Security](https://wayland.freedesktop.org/security.html)

### Internal Security

- **Security audit:** `docs/security/audit/`
- **Vulnerability reports:** In the private `<repo>/security` directory.
- **Waiver requests:** In the `security-waivers/` directory.

---

## News & Announcements

We periodically update about security issues:

- **Security mailings** — announce new security patches.
- **Release notes** — announce security features.
- **Blog** — post security explanations.

---

## Active Security Exploits

The DomlyOS users:

- [Debian Security Advisories](https://www.debian.org/security/)

---

## Security Contact

For security issues:

- **Email:** [security@domlyos.org](mailto:security@domlyos.org)
- **Slack:** #domlyos-security (in the DomlyOS community)

---

**Compiled with ☕ and Overfitted to Perfection By Bert Rico**

*Data & On-device Models, Locally Yours — because your data deserves respect.*