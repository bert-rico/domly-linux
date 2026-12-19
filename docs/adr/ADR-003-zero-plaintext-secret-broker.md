# ADR-003: Zero-Plaintext Secret Broker

## Context

DomlyOS must handle sensitive credentials (database passwords, API keys, cloud
tokens) without exposing them as plaintext on disk. Traditional approaches
(e.g., `.env` files, plaintext secrets in MCP configs) create attack vectors:

- **Accidental commits** — secrets in git history.
- **Process inspection** — secrets visible in `/proc/*/environ`.
- **Backup exposure** — secrets in backup archives.
- **Agent access** — AI agents reading plaintext secrets.

## Decision

DomlyOS enforces a **Zero-Plaintext Secret Broker** using **SOPS + age**:

### 1. SOPS + age Encryption

- **SOPS** (Secrets OPerationS) encrypts secret files with age keys.
- **age** (Advanced Encryption Engine) provides modern encryption.
- Secrets are stored encrypted in `.sops.yaml` or `.sops.json`.

### 2. In-Memory Injection

```bash
# Execute command with secrets (injected into environment)
domlyctl secret exec -- <command>
```

**Flow:**
```mermaid
sequenceDiagram
    participant U as User / Agent
    participant D as domlyctl
    participant S as SOPS + age
    participant P as Child Process

    U->>D: domlyctl secret exec -- <cmd>
    D->>S: decrypt .sops.yaml (in memory)
    S-->>D: plaintext secrets (memory only)
    D->>P: spawn with env vars injected
    Note over P: No .env written to disk
    P-->>U: execute with secrets
```

**Key properties:**
- Secrets never touch disk as plaintext.
- Child process receives secrets via environment variables.
- Secrets are cleared from memory when process exits.

### 3. Secret Detection

Global Git pre-commit hooks and Claude Code edit hooks scan for and block
plaintext cloud tokens, API keys, and database DSNs:

```bash
# Pre-commit hook
./scripts/secret-scan.sh

# Claude Code edit hook
.claude/hooks/secret-scan.sh
```

### 4. Secret Rotation

```bash
# Rotate database password
domlyctl secret rotate --service postgres
```

## Consequences

### Positive

- **Security:** Secrets never exposed as plaintext on disk.
- **Compliance:** Meets security best practices (SOC 2, HIPAA, PCI DSS).
- **Audit:** All secret access is logged.
- **Revocation:** Secrets can be rotated without downtime.

### Negative

- **Complexity:** Requires SOPS + age setup.
- **Learning curve:** Users must understand SOPS + age.
- **Tooling:** Limited tooling for SOPS + age.

### Neutral

- **Performance:** Decryption is fast (in-memory).
- **Storage:** Encrypted secrets are smaller than plaintext.

## Alternatives Considered

### Alternative 1: Plaintext .env Files

**Description:** Store secrets in `.env` files.

**Reasons not adopted:**
- Secrets exposed as plaintext on disk.
- Accidental commits to git.
- No access control.

### Alternative 2: HashiCorp Vault

**Description:** Use HashiCorp Vault for secret management.

**Reasons not adopted:**
- Additional infrastructure (Vault server).
- Complex setup and configuration.
- Single point of failure.

### Alternative 3: AWS Secrets Manager

**Description:** Use AWS Secrets Manager.

**Reasons not adopted:**
- Cloud dependency (not local-first).
- Network latency for secret access.
- Cost per API call.

## References

- [SOPS](https://github.com/getsops/sops)
- [age](https://github.com/FiloSottile/age)
- [DomlyOS Security](../security/README.md)

## Audit

- **Date:** 2026-12-19
- **Auditor:** AI systems-architect
- **Findings:** Architecture sound, isolation complete.