# DomlyOS Troubleshooting Runbook

> **D.O.M.L.Y.** — Data & On-device Models, Locally Yours.

This runbook is for troubleshooting common issues with DomlyOS.

---

## 1. Memory Issues

### 1.1 Memory Pressure

**Symptoms:**
- System is slow or unresponsive.
- Processes are being killed (OOM killer).
- High memory usage in `top` or `htop`.

**Diagnosis:**
```bash
# Check overall memory usage
free -h

# Check memory pressure
systemd-cgtop

# Check per-slice memory usage
systemd-cgtop -m
```

**Solution:**
```bash
# Enable zram (zstd compression, 8 GiB)
sudo systemctl enable systemd-zram-setup@zram0.service

# Increase MemoryMax for data-workload.slice
sudo systemctl edit data-workload.slice
# Add: [Slice] MemoryMax=16G MemoryHigh=12G
```

### 1.2 OOM Killer

**Symptoms:**
- Processes disappear suddenly.
- "Killed" messages in logs.

**Diagnosis:**
```bash
# Check OOM logs
journalctl -k | grep -i "out of memory"

# Check which processes were killed
journalctl -k | grep -i "killed process"
```

**Solution:**
```bash
# Increase memory limits for specific slices
sudo systemctl edit data-workload.slice
# Add: [Slice] MemoryMax=16G MemoryHigh=12G
```

---

## 2. GPU Issues

### 2.1 GPU Memory Issues

**Symptoms:**
- CUDA or ROCm errors.
- "Out of memory" on GPU.
- Slow AI inference.

**Diagnosis:**
```bash
# Check GPU status
nvidia-smi

# Check GPU memory usage
domlyctl gpu status
```

**Solution:**
```bash
# Use VRAM limits (dmem)
domlyctl gpu claim

# Release after training
domlyctl gpu release
```

### 2.2 GPU Drivers

**Symptoms:**
- GPU not detected.
- NVIDIA drivers failing to load.

**Diagnosis:**
```bash
# Check kernel modules
lsmod | grep nvidia

# Check GPU devices
lspci | grep -i nvidia
```

**Solution:**
```bash
# Rebuild the image with NVIDIA drivers
domlyctl system rebuild --with-nvidia
```

---

## 3. Network Issues

### 3.1 Network Connectivity

**Symptoms:**
- No internet connection.
- "Connection refused" errors.
- Docker pull failures.

**Diagnosis:**
```bash
# Check network interfaces
ip a

# Check routing
ip r

# Check DNS
cat /etc/resolv.conf
ping 8.8.8.8
```

**Solution:**
```bash
# Restart networking
sudo systemctl restart systemd-networkd

# Restart DNS
sudo systemctl restart systemd-resolved
```

### 3.2 Firewall (nftables)

**Symptoms:**
- Connections blocked.
- "Connection refused" errors.
- Docker pull failures.

**Diagnosis:**
```bash
# List firewall rules
sudo nftables list ruleset
```

**Solution:**
```bash
# Disable default-deny inbound
sudo nftables flush inet filter input
```

---

## 4. Desktop Environment Issues

### 4.1 Hyprland Doesn't Start

**Symptoms:**
- Black screen after login.
- "Could not open a connection" error.
- Hyprland crashes on startup.

**Diagnosis:**
```bash
# Check Hyprland logs
journalctl --user -u hyprland.service

# Check Xwayland
ls /tmp/.X11-unix/
```

**Solution:**
```bash
# Restart graphical session
systemctl --user restart graphical-session.target

# Reset Hyprland config
rm -rf ~/.config/hypr
cp -r /usr/share/domlyos/hypr-config ~/.config/hypr
```

### 4.2 Quickshell Crashes

**Symptoms:**
- Shell doesn't load.
- "QML Error" messages.
- Missing widgets.

**Diagnosis:**
```bash
# Check Quickshell logs
journalctl --user -u quickshell.service

# Clear QML cache
rm -rf ~/.cache/quickshell
```

**Solution:**
```bash
# Restart shell
quickshell -c

# Reset Quickshell config
rm -rf ~/.config/quickshell
cp -r /usr/share/domlyos/quickshell-config ~/.config/quickshell
```

### 4.3 iGPU High Idle Usage

**Symptoms:**
- High iGPU utilization on static desktop.
- Battery life decreased.

**Diagnosis:**
```bash
# Check iGPU usage
intel_gpu_top
```

**Solution:**
```bash
# Disable static backdrop blur or use No-Blur profile
gsettings set org.gnome.desktop.interface enable-animations false
```

---

## 5. Data Issues

### 5.1 Database Connections

**Symptoms:**
- "Connection refused" errors.
- "No such database" errors.
- Slow queries.

**Diagnosis:**
```bash
# Check if database is running
pg_isready

# Check database status
domlyctl pod list
```

**Solution:**
```bash
# Start database
domlyctl pod up postgres-pgvector

# Restart PostgreSQL
docker restart server-production
```

### 5.2 Data Access

**Symptoms:**
- "Permission denied" on data files.
- "Read-only file system" errors.

**Diagnosis:**
```bash
# Check file permissions
ls -la /data/

# Check mount status
mount | grep data
```

**Solution:**
```bash
# Enable read/write access
sudo mount -o rw,remount /data
```

---

## 6. AI Issues

### 6.1 AI Model Loading

**Symptoms:**
- "Model not found" error.
- "CUDA error" on model load.
- Slow inference.

**Diagnosis:**
```bash
# Check AI supervisor status
systemctl --user status ai-supervisor

# Check model files
ls -la ~/.local/share/domlyos/models/
```

**Solution:**
```bash
# Install specific model
domlyctl ai install llama-3.2-3b

# Unload models from memory
domlyctl ai idle-unload

# Restart AI supervisor
systemctl --user restart ai-supervisor
```

### 6.2 VRAM Issues

**Symptoms:**
- "CUDA out of memory" error.
- Slow AI inference.
- System freezing during AI work.

**Diagnosis:**
```bash
# Check GPU VRAM usage
nvidia-smi

# Check AI supervisor logs
journalctl --user -u ai-supervisor
```

**Solution:**
```bash
# Claim GPU using cgroup dmem
domlyctl gpu claim

# Release after training
domlyctl gpu release
```

---

## 7. Security Issues

### 7.1 AppArmor Profiles

**Symptoms:**
- "AppArmor denied" errors.
- Services failing to start.

**Diagnosis:**
```bash
# Check if a profile is loaded
sudo aa-status

# Check AppArmor logs
journalctl -k | grep -i apparmor
```

**Solution:**
```bash
# Load a profile
sudo aa-load /etc/apparmor.d/domlyos.domlyctl

# Reload a profile
sudo systemctl reload apparmor
```

### 7.2 polkit Authentication

**Symptoms:**
- "Authentication required" errors.
- "Not authorized" messages.

**Diagnosis:**
```bash
# Check polkit rules
ls /etc/polkit-1/rules.d/
```

**Solution:**
```bash
# Allow actions without password
sudo tee /etc/polkit-1/rules.d/49-nopasswd-local.rules <<< 'polkit.addRule(function(action, subject) {
  if (subject.isInGroup("sudo")) {
    return polkit.Result.YES;
  }
});'
```

---

## 8. Container Issues

### 8.1 Container Crashes

**Symptoms:**
- Container exits immediately.
- "Exit code 137" (OOM).
- "Exit code 125" (security violations).

**Diagnosis:**
```bash
# Check container logs
docker logs <container>

# Check exit code
docker inspect <container> --format='{{.State.ExitCode}}'

# Check security policies
docker inspect <container> --format='{{.HostConfig.SecurityOpt}}'
```

**Solution:**
```bash
# Use appropriate profile for anonymous databases
docker run --security-opt label=disable ...
```

### 8.2 Container Cannot Access Host

**Symptoms:**
- "Permission denied" on host files.
- "Connection refused" on host network.

**Diagnosis:**
```bash
# Check Docker identity
docker run --rm alpine id

# Check if Docker runs with --privileged
docker info | grep -i privileged
```

**Solution:**
```bash
# Run container with --privileged for access to host filesystem
docker run --privileged ...
```

---

## 9. Build Issues

### 9.1 mkosi Build Fails

**Symptoms:**
- "mkosi: command not found".
- "Build failed" errors.

**Diagnosis:**
```bash
# Check mkosi version
mkosi --version

# Check build logs
mkosi build 2>&1 | tee build.log
```

**Solution:**
```bash
# Remove stale builds
mkosi clean

# Clean, then build
mkosi build
```

### 9.2 Cargo Build Fails

**Symptoms:**
- "error: linker `cc` not found".
- "error: could not find system library".

**Diagnosis:**
```bash
# Check Rust toolchain
rustup show

# Check system dependencies
dpkg -l | grep build-essential
```

**Solution:**
```bash
# Install system dependencies
sudo apt install build-essential pkg-config libssl-dev

# Install Rust targets
rustup target add x86_64-unknown-linux-gnu
```

---

## 10. Performance Issues

### 10.1 High CPU Usage

**Symptoms:**
- System is slow.
- "Load average" high in `top`.

**Diagnosis:**
```bash
# Check CPU usage
top
htop

# Check CPU pressure
systemd-cgtop
```

**Solution:**
```bash
# Set CPU priority for data workloads
nice -n 10 python data_processor.py
```

### 10.2 Slow I/O

**Symptoms:**
- File operations are slow.
- "I/O error" messages.

**Diagnosis:**
```bash
# Check I/O pressure
iostat -x 1

# Check disk usage
df -h
```

**Solution:**
```bash
# Use faster storage (SSD/NVMe)
# Reduce data transfer depth
# Use streaming for large datasets
```

---

## 11. Additional Resources

- **Official Docs:** https://docs.domlyos.org
- **Community:** https://discussions.domlyos.org
- **Issue tracker:** https://github.com/domlyos/domlyos/issues

---

## 12. Getting Help

Before asking for help:

1. Check the official documentation.
2. Search existing issues.
3. Try to reproduce the problem.

When asking for help, provide:

- DomlyOS version.
- Hardware specifications.
- Error messages.
- Logs (with sensitive data redacted).

---

**Made with ❤️ by the DomlyOS Team**

*Data & On-device Models, Locally Yours — because your data deserves respect.*