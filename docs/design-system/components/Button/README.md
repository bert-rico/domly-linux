# Button

Buttons trigger one action; label them with a verb and the object.

- **primary** (`accent` fill, `on-accent` text): the one action a panel or dialog exists for. At most one per surface.
- **secondary** (`surface-2`, `border-strong`): Cancel, Deny, Copy.
- **ghost**: low-weight actions in rows and notifications.
- **warm** (`warm` outline): actions on the local model only, such as Evict AI VRAM.
- **danger** (`status-danger` outline): stops or destroys something. Pair with a confirm when it cannot be undone.

Height 32px (26px `sm`), radius `radius-sm` (`radius-xs` small; `radius-pill` inside the bar). Focus is a 2px `focus-ring` outline offset 2px. Disabled drops to 45% opacity and keeps its label. The consumer provides the label, optional leading 16px icon and the handler; Quickshell maps these to a `DmButton` QML type.
