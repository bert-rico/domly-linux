# Security Roadmap

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

This document outlines the security roadmap for DomlyOS.

---

## Vision

Achieve **world-class security** through:

- **Defense in depth** — multiple layers of security.
- **Zero trust** — verify everything.
- **Privacy by design** — protect user data.
- **Compliance** — meet all regulations.

---

## Current State

### Achieved (v1.0)

- ✅ Four-plane isolation architecture.
- ✅ SOPS + age secret management.
- ✅ AppArmor profiles for all services.
- ✅ systemd sandboxing (ProtectSystem=strict).
- ✅ nftables default-deny firewall.
- ✅ Loopback-only AI inference.
- ✅ Schema-Only MCP firewall.
- ✅ polkit authorization.

### In Progress

- 🔄 SOC 2 Type II certification.
- 🔄 ISO 27001 certification.
- 🔄 Automated security testing.
- 🔄 Continuous compliance monitoring.

---

## Roadmap

### Q1 2026 — Foundation

**Goals:**

1. **Secret management** — SOPS + age integration.
2. **Network security** — default-deny nftables.
3. **Process isolation** — AppArmor profiles.
4. **Audit logging** — journalctl integration.

**Deliverables:**

- [x] SOPS + age secret broker.
- [x] nftables firewall rules.
- [x] AppArmor profiles.
- [x] systemd sandboxing.
- [x] polkit rules.

### Q2 2026 — Hardening

**Goals:**

1. **Compliance** — SOC 2 Type II.
2. **Testing** — automated security testing.
3. **Monitoring** — security alerting.
4. **Documentation** — security best practices.

**Deliverables:**

- [ ] SOC 2 Type II certification.
- [ ] Automated penetration testing.
- [ ] Security alerting.
- [ ] Security documentation.

### Q3 2026 — Advanced

**Goals:**

1. **Zero trust** — verify everything.
2. **Encryption** — end-to-end encryption.
3. **Privacy** — differential privacy.
4. **Compliance** — GDPR, HIPAA.

**Deliverables:**

- [ ] End-to-end encryption.
- [ ] Differential privacy.
- [ ] GDPR compliance.
- [ ] HIPAA compliance.

### Q4 2026 — Continuous

**Goals:**

1. **Automation** — automated security.
2. **Monitoring** — continuous monitoring.
3. **Improvement** — continuous improvement.
4. **Innovation** — new security features.

**Deliverables:**

- [ ] Automated security testing.
- [ ] Continuous monitoring.
- [ ] Security improvements.
- [ ] New security features.

---

## Security Domains

### Domain 1: Secret Management

| Feature | Status | Target |
|---|---|---|
| SOPS + age encryption | ✅ Done | v1.0 |
| Secret rotation | 🔄 In progress | Q2 2026 |
| Secret auditing | 📋 Planned | Q3 2026 |
| Hardware security modules | 📋 Planned | Q4 2026 |

### Domain 2: Network Security

| Feature | Status | Target |
|---|---|---|
| Default-deny firewall | ✅ Done | v1.0 |
| TLS 1.3 | ✅ Done | v1.0 |
| mTLS for internal services | 📋 Planned | Q3 2026 |
| VPN integration | 📋 Planned | Q4 2026 |

### Domain 3: Process Isolation

| Feature | Status | Target |
|---|---|---|
| AppArmor profiles | ✅ Done | v1.0 |
| systemd sandboxing | ✅ Done | v1.0 |
| cgroup slices | ✅ Done | v1.0 |
| seccomp filtering | 📋 Planned | Q3 2026 |

### Domain 4: Data Protection

| Feature | Status | Target |
|---|---|---|
| Encryption at rest | ✅ Done | v1.0 |
| Encryption in transit | ✅ Done | v1.0 |
| End-to-end encryption | 📋 Planned | Q3 2026 |
| Differential privacy | 📋 Planned | Q4 2026 |

### Domain 5: Access Control

| Feature | Status | Target |
|---|---|---|
| polkit integration | ✅ Done | v1.0 |
| RBAC | 📋 Planned | Q3 2026 |
| Audit logging | ✅ Done | v1.0 |
| Session management | 📋 Planned | Q4 2026 |

---

## Compliance Standards

### SOC 2 Type II

**Target:** Q2 2026

**Controls:**

- Access control.
- Encryption.
- Audit logging.
- Incident response.
- Disaster recovery.

### ISO 27001

**Target:** Q3 2026

**Controls:**

- Information security management.
- Risk assessment.
- Security policies.
- Security controls.
- Continuous improvement.

### GDPR

**Target:** Q4 2026

**Controls:**

- Data minimization.
- User consent.
- Right to erasure.
- Data portability.
- Privacy by design.

### HIPAA

**Target:** Q4 2026

**Controls:**

- PHI encryption.
- Access controls.
- Audit logging.
- Incident response.
- Training.

---

## Security Testing

### Automated Testing

- **Unit tests** — security-related code.
- **Integration tests** — security controls.
- **Penetration testing** — external firm.
- **Vulnerability scanning** — automated.

### Manual Testing

- **Code review** — security-focused.
- **Configuration review** — security-focused.
- **Architecture review** — security-focused.
- **Incident response** — table-top exercises.

---

## Security Tools

### Vulnerability Scanning

- **Nessus** — vulnerability scanning.
- **OpenVAS** — open-source vulnerability scanning.
- **Nikto** — web server scanning.
- **Sqlmap** — SQL injection testing.

### Security Auditing

- **Lynis** — system security auditing.
- **ClamAV** — malware scanning.
- **rkhunter** — rootkit detection.
- **Chkrootkit** — rootkit detection.

### Penetration Testing

- **Metasploit** — penetration testing framework.
- **Burp Suite** — web application testing.
- **OWASP ZAP** — web application testing.

---

## Security Training

### For Developers

- **Secure coding** — best practices.
- **Security controls** — implementation.
- **Threat modeling** — risk assessment.
- **Incident response** — handling breaches.

### For Users

- **Security best practices** — user education.
- **Privacy protection** — user awareness.
- **Security features** — user training.
- **Incident reporting** — user procedures.

---

## Security Resources

### DomlyOS Security Documentation

- [Security architecture](../architecture/security.md)
- [Security audit](./audit.md)
- [Security best practices](./best-practices/README.md)
- [Vulnerability reporting](../../SECURITY.md)

### External Resources

- [Debian Security](https://www.debian.org/security/)
- [NVD (National Vulnerability Database)](https://nvd.nist.gov/)
- [OWASP](https://owasp.org/)
- [CIS Controls](https://www.cisecurity.org/controls/)

---

## Getting Help

For security questions:

- **Email:** [security@domlyos.org](mailto:security@domlyos.org)
- **Slack:** #domlyos-security (in the DomlyOS community)

---

**Compiled with ☕ and Overfitted to Perfection By Bert Rico**

*Data & On-device Models, Locally Yours — because your data deserves respect.*