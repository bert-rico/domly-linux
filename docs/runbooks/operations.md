# DomlyOS Operations Runbook

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

This runbook is for operators running DomlyOS in production.

---

## 1. System Overview

### 1.1 Architecture

DomlyOS partitions execution across **four privilege and resource planes**:

| Plane | Slice | Purpose |
|---|---|---|
| **Interactive Graphics** | `session-shell.slice` | Hyprland, Quickshell, terminal |
| **Untrusted Data Parsing** | `data-workload.slice` | Notebooks, DuckDB, Podman |
| **Local LLM Inference** | `ai-inference.slice` | llama-server |
| **Immutable OS Verification** | (boot chain) | mkosi, dm-verity, LUKS2, A/B |

### 1.2 Key Components

| Component | Purpose |
|---|---|
| **domlyctl** | CLI, theme compiler, secret broker, GPU VRAM management |
| **ai-supervisor** | Inference proxy, lazy-load llama-server, queue requests |
| **os-mcp-server** | MCP tools, Schema-Only firewall, polkit integration |
| **data-quicklook** | Columnar inspection, DuckDB integration, read-only worker |
| **first-boot** | Onboarding wizard, LUKS2/TPM2 enrollment, model selection |

---

## 2. Operational Tasks

### 2.1 Daily Operations

**Check system status:**
```bash
# Check overall memory pressure
free -h

# Check GPU VRAM allocation
domlyctl gpu status

# Check AI model status
domlyctl ai list

# Check running processes
systemd-cgtop
```

**Start/stop services:**
```bash
# Start ai-supervisor
domlyctl ai start

# Stop ai-supervisor
domlyctl ai stop

# Restart graphical session
systemctl --user restart graphical-session.target
```

**Monitor logs:**
```bash
# View system logs
journalctl -u domlyctl -f

# View AI supervisor logs
journalctl -u ai-supervisor -f

# View kernel logs (GPU errors)
dmesg | grep -i nvidia
```

### 2.2 Server Management

**Start/remove servers:**
```bash
# Start standalone server
docker run -d --name server-example \
  -e POSTGRES_PASSWORD=${POSTGRES_PASSWORD} \
  -v $(pwd)/data:/var/lib/postgresql \
  -p 5432:5432 \
  postgres:18

# Remove server
docker stop server-example
docker rm server-example
```

**See more:**
- [DEPLOYMENT.md](./DEPLOYMENT.md) — starting/stopping userspace servers
- [Docker-Context-of-DomlyOS.md](./Docker-Context-of-DomlyOS.md) — developing with the local Docker ecosystem.

---

## 3. Maintenance

### 3.1 System Updates

```bash
# Update Docker images
docker pull postgres:18

# Update Python dependencies
cd ~/code/myproject
uv sync

# Rebuild DomlyOS image
mkosi build
```

### 3.2 Backup & Restore

**Backup data:**
```bash
# Backup with Docker volume
docker run --rm -v graphql-server-data:/data \
  -v $(pwd):/backup \
  alpine tar czf /backup/data.tar.gz /data
```

**Restore data:**
```bash
# Restore from backup
docker run --rm -v graphql-server-data:/data \
  -v $(pwd):/backup \
  alpine tar xzf /backup/data.tar.gz -C /
```

### 3.3 zram Swap

```bash
# Enable zram (zstd compression, 8 GiB)
sudo systemctl enable systemd-zram-setup@zram0.service
```

**Note:** zram is capped at 8 GiB with zstd compression, then encrypted disk swap.

---

## 4. Security Operations

### 4.1 Rotate Secrets

```bash
# Rotate database password
docker exec server-production \
  psql -U admin -d main_prod \
  -c "ALTER USER admin WITH PASSWORD 'new_password';"
```

**See also:**
- [Rationale for SOPS age usage](../guides/README.md#rationale-for-sops-age-usage)

### 4.2 AppArmor Profile

```bash
# Check if a profile is loaded
sudo aa-status

# Load a profile
sudo aa-load /etc/apparmor.d/domlyos.domlyctl

# Reload a profile
sudo systemctl reload apparmor
```

### 4.3 Network Firewall

```bash
# List firewall rules
sudo nftables list ruleset

# Disable default-deny inbound
sudo nftables flush inet filter input
```

---

## 5. Monitoring

### 5.1 Health Checks

```bash
# Check system health
domlyctl system health

# Check service status
systemctl --user status domlyctl

# Check resource usage
systemd-cgtop
```

### 5.2 Alerts

| Alert | Condition | Action |
|---|---|---|
| **High Memory** | > 90% RAM usage | Check processes, increase swap or memory |
| **High GPU VRAM** | > 90% VRAM usage | Check processes, increase GPU memory or reduce model size |
| **High iGPU** | > 2% on static desktop | Disable static backdrop blur or use No-Blur profile |
| **OOM** | OOM killer triggered | Check slice pressure, increase limits |
| **Failed Units** | systemd unit failed | Check logs with `journalctl -u <unit>` |

---

## 6. Emergency Response

### 6.1 OOM situations

```bash
# Check slice pressure
systemd-cgtop

# Increase MemoryMax for data-workload.slice
sudo systemctl edit data-workload.slice
# Add: [Slice] MemoryMax=16G MemoryHigh=12G
```

### 6.2 Freeze scenarios

```bash
# Force kill runaway process
pkill -9 <process>

# Restart graphical session
systemctl --user restart graphical-session.target
```

### 6.3 Failed units

```bash
# Check unit status
systemctl --user status <unit>

# View unit logs
journalctl -u <unit> -f

# Restart unit
systemctl --user restart <unit>
```

---

## 7. Incident Response

### 7.1 Common incidents

| Incident | Recovery time | Actions |
|---|---|---|
| **OOM** | 5-15 min | Check slice pressure, increase limits, restart units |
| **Freeze** | 5-15 min | Force kill runaway process, restart graphical session |
| **Failed units** | 10-30 min | Check logs with `journalctl`, fix configuration, restart |

### 7.2 Post-incident

```bash
# Save incident notes
mkdir -p incident-$(date +%Y-%m-%d)
echo "Incident description" >> incident-$(date +%Y-%m-%d)/notes.md
echo "Root cause" >> incident-$(date +%Y-%m-%d)/notes.md
echo "Recovery actions" >> incident-$(date +%Y-%m-%d)/notes.md
```

---

## 8. Performance Tuning

### 8.1 Memory

```bash
# Enable zram (zstd compression, 8 GiB)
sudo systemctl enable systemd-zram-setup@zram0.service
```

### 8.2 GPU

```bash
# Claim GPU for training
domlyctl gpu claim

# Release GPU after training
domlyctl gpu release
```

### 8.3 CPU

```bash
# Set CPU priority for data workloads
nice -n 10 python data_processor.py
```

---

## 9. Additional Resources

- **Official Docs:** https://docs.domlyos.org
- **Community:** https://discussions.domlyos.org
- **Issue tracker:** https://github.com/domlyos/domlyos/issues

---

## 10. Technical Support

For technical support:

1. Check the official documentation.
2. Search existing issues.
3. Ask in the community discussions.

---

**Made with ❤️ by the DomlyOS Team**

*Data & On-device Models, Locally Yours — because your data deserves respect.*