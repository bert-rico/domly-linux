---
name: test-vm
description: Run the headless QEMU verification suite against the built DomlyOS image.
---

# /test-vm — QEMU Verification Suite

> Workflow skill: runs the headless QEMU verification suite against the built
> DomlyOS image.

## Usage

```
/test-vm [--arch x86_64|arm64] [--screendump]
```

## Steps

1. **Boot the image** in a headless QEMU VM.
   - x86_64: `qemu-system-x86_64` with KVM if available, else TCG.
   - arm64: `qemu-system-aarch64` with TCG.

2. **Run the verification suite** (`tests/run-vm-qa.sh`):
   - Zero failed systemd units and no duplicate session daemons.
   - Enforced AppArmor profiles, default-deny nftables, loopback AI confinement.
   - Survival of Hyprland/Quickshell during synthetic OOM allocation.
   - Schema-Only MCP rejection of mock PII row queries.
   - Clean QEMU screendump renders without QML errors.

3. **Capture NFR measurements**:
   - Boot time: `systemd-analyze time` capture on each QEMU boot.
   - Idle RAM: 60-second post-login RSS sampling via `free -m` & `systemd-cgtop`.
   - Idle iGPU: 60-second sampling via `intel_gpu_top` / `amdgpu_top`.

4. **Verify incremental iteration latency**:
   - < 2 s live QML/Lua via virtiofsd.
   - < 30 s cached mkosi repack.

## Exit criteria

- All QEMU verification checks pass.
- Zero failed systemd units.
- No duplicate session daemons.