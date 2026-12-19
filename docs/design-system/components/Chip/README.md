# Chip

Chips label, keycaps teach shortcuts, and data type chips tag columns.

- `dm-kbd`: one key per cap, in JetBrains Mono, `surface-sunken` with `border-strong`. Write key names as on the keyboard: Super, Shift, Space, Enter.
- `dm-dtype`: DuckDB type names in mono with the matching `dtype-*` color on the text and outline. The type name is always the label, so color is never the only signal.
- `dm-chip`: neutral facts such as format, row count, or a status with a dot. A status dot always sits beside a word.

Height 22px (20px for type chips), radius `radius-xs`, text `label`.
