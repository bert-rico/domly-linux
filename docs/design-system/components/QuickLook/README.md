# QuickLook

Quick Look is the Space-bar preview for Parquet, Arrow, CSV, JSONL, DuckDB, DuckLake and Iceberg metadata (REQ-DATA-01).

A floating `surface-1` overlay, `radius-lg`, `shadow-overlay`, sized to content up to 80% of the screen. Header: file icon, the file name in `title` and its folder in `ink-subtle`; chips for format, row count, column count, size and row groups. Tabs: Schema, Preview (50 rows, virtualized), Row groups.

Schema table: column names in `mono`, a `dm-dtype` chip per type, nulls right-aligned with tabular figures, min and max from zone maps in `ink-muted`. Table header on `surface-sunken`, `label` text, hairline `border` rows. Footer: how long the read took and a reminder that data-quicklook is read-only; actions Copy schema and Open in Harlequin.

Previews in this system use synthetic values only.
