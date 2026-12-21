# ADR-011: VRAM-Aware Model Recommendations

## Context

`domlyctl ai recommend` inspects system hardware and suggests GGUF quantization
tiers. Originally the tier selection was based **solely on available system
RAM**, ignoring GPU VRAM entirely.

This produced a silent failure mode: a system with 60 GiB of RAM and a 24 GiB
discrete GPU would be recommended `llama3.1:70b` (~40 GiB at Q4_K_M). The
model does not fit in the 24 GiB of VRAM, so llama.cpp silently offloads the
overflow to system RAM — a slower path the user did not opt into and is not
warned about.

Conversely, the recommender had no visibility into iGPU shared-memory
apertures, where the "VRAM" is really a slice of system RAM contending with the
desktop and analytical workloads.

## Decision

Make the tier selection **VRAM-aware**:

1. **Detect GPU hardware** via three sources, in order of specificity:
   - `nvidia-smi --query-gpu=memory.total,memory.used` for NVIDIA (CUDA).
   - `rocm-smi --showmeminfo vram` for AMD (ROCm).
   - `/sys/class/drm/card*/device/vendor` to enumerate cards and flag iGPUs
     (Intel 0x8086 / AMD 0x1002 vendors).

2. **Cap the recommended model** so it fits within the detected VRAM. The
   recommender selects the **largest tier that fits both the available RAM and
   the dGPU's VRAM**, rather than the largest tier that fits RAM alone. This
   avoids recommending a model that would silently offload to CPU.

3. **Expose the fit** via a `fits_in_vram: bool` field on
   `ModelRecommendation`, so callers (first-boot wizard, Quickshell Compute
   Pill) can distinguish "fully accelerated" from "will offload."

### Tier definitions

| Tier | Model | Min RAM (GiB) | Recommended VRAM (MiB) |
|---|---|---|---|
| 1 | tinyllama | 4 | 2048 |
| 2 | llama3.2:3b | 8 | 4096 |
| 3 | llama3.1:8b | 16 | 6144 |
| 4 | llama3.1:70b | 32 | 24576 |

The recommender walks tiers from smallest to largest and selects the largest
that satisfies both the RAM and VRAM constraints. If no tier fits (e.g. very
low RAM), it falls back to the smallest tier.

## Consequences

### Positive

- **No silent offload:** recommendations never suggest a model that exceeds the
  detected VRAM, so users are not surprised by a slow CPU-offload path.
- **Honest hardware accounting:** iGPU shared-memory apertures are reported as
  what they are (a slice of system RAM), not as dedicated VRAM.
- **Testable:** detection and parsing live behind the `CommandRunner` trait, so
  the logic is exercised with `MockCommandRunner` (14 unit tests).

### Negative

- **Conservative on low-VRAM GPUs:** a system with a small dGPU (e.g. 6 GiB)
  is pushed toward smaller tiers even if it has abundant system RAM. This is
  intentional — the alternative (silent offload) is worse.
- **Vendor-tool dependency:** detection relies on `nvidia-smi` / `rocm-smi`
  being installed. On systems without these tools, the recommender falls back
  to RAM-only tier selection (the pre-ADR behavior).

### Neutral

- **iGPU heuristic:** Intel/AMD vendors are treated as "possibly integrated."
  This is a heuristic, not a definitive iGPU/dGPU determination (AMD makes both
  APUs and discrete Radeon cards). A future revision may consult the PCI
  device-ID database for a definitive class.

## Alternatives Considered

### Alternative 1: Report VRAM but do not constrain the tier

**Description:** Keep RAM-only tier selection; merely report the detected VRAM
as informational metadata.

**Reasons not adopted:**
- Users would still receive recommendations that silently offload to CPU.
- The "recommendation" would not reflect the actual hardware constraints.

### Alternative 2: Sum RAM + VRAM into a single "inference budget"

**Description:** Treat RAM and VRAM as a single additive pool when selecting a
tier.

**Reasons not adopted:**
- Conflates two distinct memory domains with different performance
  characteristics. A model that fits in "RAM + VRAM" may still run partly on
  the slow path.
- Loses the ability to warn about offload.

## References

- [ADR-002: Hybrid Rust Allocation Strategy](./ADR-002-hybrid-rust-allocation.md)
- [ADR-005: OOM-Resilient cgroup Slices](./ADR-004-010-advanced-architecture.md)
- llama.cpp `--n-gpu-layers` offload behavior (upstream documentation).

## Audit

- **Date:** 2026-12-20
- **Auditor:** AI systems-architect
- **Findings:** VRAM-aware tier selection prevents silent CPU offload;
  detection and parsing are testable behind the `CommandRunner` trait.