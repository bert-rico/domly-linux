# DomlyOS User Guide

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

This guide is for end users working with DomlyOS.

---

## 1. Understanding DomlyOS

DomlyOS is a secure, local-first data engineering and analytics OS built on
Debian 13 ("trixie") + trixie-backports. It is named after **Dom**inik and
**Lyl**ah, following the tradition of Debian (Debra + Ian).

**D.O.M.L.Y.** stands for **Data & On-device Models, Locally Yours.**

---

## 2. Installing DomlyOS

### 2.1 System Requirements

| Component | Minimum | Recommended |
|---|---|---|
| **CPU** | 4-core/8-thread x86_64 | 8-core/16-thread x86_64 or ARM64 |
| **RAM** | 8 GB | 16–32 GB |
| **Storage** | 32 GB NVMe | 64 GB+ NVMe |
| **GPU** | Integrated (Intel/AMD) | Discrete (NVIDIA/AMD) with 8 GB+ VRAM |

### 2.2 Boot from USB

1. Download the DomlyOS ISO from the official website.
2. Write it to a USB drive:
   ```bash
   dd if=domlyos-1.0-prism.iso of=/dev/sdX bs=4M status=progress
   ```
3. Boot from the USB drive.
4. Follow the first-boot wizard.

### 2.3 First-Boot Wizard

The first-boot wizard guides you through:

1. **Language and keyboard** selection.
2. **LUKS2/TPM2 enrollment** for disk encryption.
3. **Secure Boot MOK enrollment** (when NVIDIA sysext is selected).
4. **Keyboard/layout selection** (tiling vs. floating default).
5. **Hardware-fitted GGUF model selection** for local AI.

---

## 3. Desktop Environment

### 3.1 Quickstart

DomlyOS uses a single-process QML shell (Quickshell) paired with Hyprland:

- **Super+Space** — Spotlight-style launcher.
- **Super+Shift+F** — Toggle floating/tiling mode.
- **Super+Q** — Close window.
- **Super+M** — Exit.

### 3.2 Top Bar

The top bar displays:
- **Workspaces** — instant toggling.
- **Clock** — time and date.
- **Compute Pill** — RAM pressure, GPU VRAM allocation, active GGUF model status.
- **System tray** — notification center, OSDs, lock screen.

### 3.3 Floating Dock

The floating dock provides app launcher and window management.

### 3.4 Computing Pill

The Compute Pill is a persistent top-bar widget that displays:
- **RAM pressure** — current memory usage.
- **GPU VRAM allocation** — active GPU memory usage.
- **Active GGUF model status** — currently loaded AI model.
- **Evict AI VRAM button** — one-click AI model unload.

---

## 4. Data Engineering Workflow

### 4.1 Quick Look (Domly Lens)

Press **Space** on any columnar file (`.parquet`, `.arrow`, `.duckdb`, etc.)
to render a frosted-glass Quick Look overlay:

- **Schema types** — column data types.
- **Row counts** — total rows in the file.
- **Row-group/file sizes** — physical storage layout.
- **Null percentages** — missing data indicators.
- **Min/max zone-map bounds** — for query pruning.
- **Virtualized 50-row table preview** — virtualized scrollable table.

### 4.2 SQL TUI (Harlequin)

Launch the SQL TUI for interactive DuckDB queries:

```bash
domlyctl data init <dir>
cd <dir>
harlequin
```

### 4.3 Reactive Notebooks (marimo)

Create a reactive notebook workspace:

```bash
domlyctl data init <dir>
cd <dir>
marimo edit
```

### 4.4 Data Science (Jupyter/VS Code)

```bash
# Initialize a data science workspace
domlyctl data init myproject
cd myproject

# Install dependencies
uv sync

# Start Jupyter
jupyter lab
```

---

## 5. Local AI Workflow

### 5.1 Hardware-Fitted Model Selection

```bash
domlyctl ai recommend
```

This inspects system RAM, iGPU shared memory aperture, CPU SIMD flags, and
discrete GPU VRAM to recommend GGUF quantization tiers.

### 5.2 Running Local Inference

```bash
# Start ai-supervisor (lazy-loads llama-server)
domlyctl ai start

# Query the model
curl http://127.0.0.1:11434/v1/completions \
  -H "Content-Type: application/json" \
  -d '{"model": "local-gguf", "prompt": "Hello, world!"}'
```

### 5.3 GPU VRAM Management

```bash
# Claim GPU for training
domlyctl gpu claim

# Release GPU after training
domlyctl gpu release
```

### 5.4 AI Model Storage

```bash
# Install a model
domlyctl ai install <model>

# List installed models
domlyctl ai list

# Remove a model
domlyctl ai remove <model>
```

---

## 6. Security & Secrets

### 6.1 SOPS + Age Secret Management

```bash
# Initialize secret store
domlyctl secret init

# Execute command with secrets (injected into environment)
domlyctl secret exec -- python train.py

# List secrets
domlyctl secret list
```

**Never write `.env` files to disk.** Use `domlyctl secret exec` with SOPS + age.

### 6.2 Schema-Only MCP Data Firewall (DomGate)

`os-mcp-server` enforces SCHEMA_ONLY mode by default:

- Agents may inspect table names, column data types, row counts.
- Raw SELECT row queries or PII literal extraction are blocked.
- Time-bounded table/file consent via polkit.

---

## 7. Development Workflow

### 7.1 Build the OS

```bash
# Clone the monorepo
git clone https://github.com/bert-rico/domly-linux.git
cd domly-linux

# Install build dependencies
sudo apt install -y systemd-repart

# Build the image
mkosi build
```

### 7.2 Test in QEMU

```bash
# Run headless QEMU verification
tests/run-vm-qa.sh
```

### 7.3 Rust Workspace

```bash
# Build all crates
cargo build --workspace

# Run tests
cargo test --workspace

# Lint (CI gate)
cargo clippy --workspace -- -D warnings
```

---

## 8. Troubleshooting

### 8.1 Common Issues

**Hyprland doesn't start after update:**
```bash
# Rebuild the image
mkosi build
# Restart graphical session
systemctl --user restart graphical-session.target
```

**Quickshell crashes on load:**
```bash
# Clear QML cache
rm -rf ~/.cache/quickshell
# Restart shell
quickshell -c
```

**AI inference slow or failing:**
```bash
# Check ai-supervisor status
systemctl --user status ai-supervisor

# Check GPU VRAM allocation
domlyctl gpu status

# Idle-unload AI models
domlyctl ai idle-unload
```

**OOM on large data work:**
```bash
# Check slice pressure
systemd-cgtop

# Increase MemoryMax for data-workload.slice
sudo systemctl edit data-workload.slice
# Add: [Slice] MemoryMax=16G MemoryHigh=12G
```

### 8.2 Getting Help

- **Documentation:** `docs/` directory
- **Issue tracker:** GitHub Issues
- **Discussions:** GitHub Discussions

---

## 9. Best Practices

### 9.1 Data Management

- **Always use schemas** — don't write arbitrary data to disk.
- **Encrypt datasets** — use SOPS + age for at-rest encryption.
- **Backup regularly** — use Btrfs snapshots with rclone for remote storage.
- **Test on VMs** — before deploying to production.

### 9.2 Security

- **Use least privilege** — run services as non-root.
- **Enforce AppArmor** — don't disable profiles.
- **Monitor logs** — check `journalctl` regularly.
- **Keep secrets in memory** — never on disk.

### 9.3 Performance

- **Use VRAM limits** — use `domlyctl gpu claim` for GPU work.
- **Use zram** — for memory-intensive tasks.
- **Separate slices** — keep AI workloads in `ai-inference.slice`.
- **Control OOM** — use `MemoryMax` to prevent freezes.

---

## 10. Resources

- **GitHub:** https://github.com/bert-rico/domly-linux

---

## 11. Changelog

- **v2.0** — Major architecture review and visibility overhaul.
- **v1.0** — General availability.

---

**Compiled with ☕ and Overfitted to Perfection By Bert Rico**

*Data & On-device Models, Locally Yours — because your data deserves respect.*