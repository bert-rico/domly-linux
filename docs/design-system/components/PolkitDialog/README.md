# PolkitDialog

The polkit dialog is the only way anything, including an AI agent, changes the system (REQ-AI-03).

It sits centered over a `scrim`, 520px wide, `radius-lg`, padding `space-5`, `shadow-overlay`. Order of content is fixed: a shield icon in `accent-ink`; the title "Authentication required"; one sentence naming who wants to act, the exact target path and on whose behalf; a unified diff on `surface-sunken` in `mono` with removed lines in `status-danger` and added lines in `status-ok` (the `-` and `+` carry the meaning too); the password field with a visible `focus-ring`; then Deny (secondary) and Approve change (primary).

Never shorten the target path. Never pre-fill the password. Deny is always available and is the Escape action.
