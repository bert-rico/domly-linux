# ComputePill

The Compute Pill shows RAM pressure, GPU VRAM, the loaded local model and an Evict action, always visible in the top bar (REQ-UI-02).

Anatomy, left to right: RAM label and `meter-ram` bar with percent; VRAM label and `meter-vram` bar with used over total; a `warm` dot and the model name in `mono-sm`; a warm `sm` Evict button. Numbers use tabular figures so the pill does not jitter.

States:
- RAM at 75% or more turns its bar and number `status-warn` and adds the word "high".
- No model loaded: the dot, name and Evict button are replaced by "No model loaded" in `ink-subtle`.
- Clicking the pill opens a detail popover with per-slice usage; Evict asks ai-supervisor to unload weights and release VRAM.

The consumer provides live values from ai-supervisor and systemd slice accounting. Width is content-driven; never truncate the model name below 12 characters.
