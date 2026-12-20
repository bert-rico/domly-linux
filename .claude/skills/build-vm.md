---
name: build-vm
description: Build the DomlyOS base image with mkosi and launch it in a headless QEMU VM for verification.
---

# /build-vm — Build & Boot Verification

> Workflow skill: builds the DomlyOS base image and boots it in a headless QEMU
> VM to verify the build system.

## Usage

```
/build-vm [--arch x86_64|arm64] [--headless]
```

## Steps

1. **Build the image** with `mkosi build` from the repo root.
   - The `mkosi/` directory is auto-detected as the config directory.
   - Build artifacts land in `mkosi/build/` (gitignored).

2. **Launch the VM** with `mkosi qemu` (headless QEMU boot).
   - x86_64: `qemu-system-x86_64` with KVM if available, else TCG.
   - arm64: `qemu-system-aarch64` with TCG.

3. **Verify boot** to a login prompt with zero failed systemd units:
   - `systemctl --failed` returns empty.
   - No duplicate session daemons (process-collision check).

4. **Run the QEMU verification suite** (`tests/run-vm-qa.sh`):
   - Zero failed systemd units and no duplicate session daemons.
   - Enforced AppArmor profiles, default-deny nftables, loopback AI confinement.
   - Survival of Hyprland/Quickshell during synthetic OOM allocation.
   - Schema-Only MCP rejection of mock PII row queries.
   - Clean QEMU screendump renders without QML errors.

## Exit criteria

- `mkosi build` produces a bootable image on a clean host.
- `mkosi qemu` boots to a login prompt with zero failed units.
- No duplicate session daemons (verified by `systemctl --user list-units` and
  a process-collision check in `tests/run-vm-qa.sh`).