# Security Best Practices

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

This directory contains security best practices for DomlyOS users and developers.

---

## Overview

Security is a fundamental principle of DomlyOS. This directory covers:

- **Secret management** — SOPS + age encryption.
- **Network security** — nftables firewall.
- **Process isolation** — AppArmor and systemd sandboxing.
- **Data protection** — encryption at rest and in transit.
- **Access control** — polkit and RBAC.

---

## Quick Start

### 1. Secret Management

**Never** commit secrets to git. Use SOPS + age:

```bash
# Initialize SOPS
domlyctl secret init

# Create a secret
echo "my-secret" | domlyctl secret set api_key

# Execute command with secret
domlyctl secret exec -- python script.py
```

### 2. Network Security

DomlyOS uses default-deny inbound:

```bash
# List firewall rules
sudo nftables list ruleset

# Allow a port
sudo nftables add rule inet filter input tcp dport 8080 accept
```

### 3. Process Isolation

All services run in confined slices:

```bash
# Check AppArmor status
sudo aa-status

# Check service sandbox
systemd-analyze security domlyctl.service
```

---

## Best Practices

### Secret Management

- **Never** commit secrets to git.
- **Always** use SOPS + age for encryption.
- **Rotate** secrets regularly.
- **Audit** secret access.
- **Never** log secrets.

### Network Security

- **Default-deny** inbound traffic.
- **Default-allow** outbound traffic.
- **Loopback-only** for local services.
- **TLS 1.3** for external connections.
- **mTLS** for service-to-service.

### Data Protection

- **Encrypt** sensitive data.
- **Hash** passwords (Argon2).
- **Sign** data (JWS).
- **Validate** inputs (SQL injection, XSS).
- **Authorize** access (RBAC).

### API Security

- **Authenticate** clients.
- **Authorize** access.
- **Rate limit** requests.
- **Validate** inputs.
- **Log** requests.

### Infrastructure Security

- **Minimal** images.
- **Read-only** root filesystem.
- **Non-root** containers.
- **Read-only** root filesystem.
- **Drop** capabilities.

---

## Security Controls

### Domain 1: Secret Management

| Control | Implementation |
|---|---|
| **Encryption at rest** | SOPS + age |
| **Encryption in transit** | TLS 1.3 |
| **Key rotation** | Annual |
| **Access control** | polkit |

### Domain 2: Network Security

| Control | Implementation |
|---|---|
| **Firewall** | nftables |
| **VPN** | WireGuard |
| **mTLS** | Internal services |
| **Network policies** | Kubernetes |

### Domain 3: Process Isolation

| Control | Implementation |
|---|---|
| **AppArmor** | Mandatory access control |
| **systemd sandbox** | ProtectSystem=strict |
| **cgroup slices** | Resource limits |
| **seccomp** | API filtering |

### Domain 4: Data Protection

| Control | Implementation |
|---|---|
| **Encryption** | AES-256 |
| **Hashing** | Argon2id |
| **Signing** | Ed25519 |
| **RBAC** | Role-based access |

---

## Security Auditing

### Regular Audits

- **Monthly** — vulnerability scans.
- **Quarterly** — penetration testing.
- **Annual** — compliance audit.

### Compliance Standards

- **SOC 2 Type II** — security, availability, processing integrity.
- **ISO 27001** — information security management.
- **GDPR** — data privacy.
- **HIPAA** — health information.

---

## Security Resources

- **OWASP** — https://owasp.org/
- **NIST** — https://www.nist.gov/cyberframework
- **Debian Security** — https://www.debian.org/security/
- **CIS Controls** — https://www.cisecurity.org/controls/

---

## Getting Help

For security questions:

- **Email:** [security@domlyos.org](mailto:security@domlyos.org)
- **Slack:** #domlyos-security (in the DomlyOS community)

---

**Compiled with ☕ and Overfitted to Perfection By Bert Rico**

*Data & On-device Models, Locally Yours — because your data deserves respect.*