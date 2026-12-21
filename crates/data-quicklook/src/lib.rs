//! data-quicklook — DomlyOS Columnar Inspector.
//!
//! AppArmor-confined read-only worker invoked by Quickshell on Space-bar preview
//! to extract schema, row counts, zone-map bounds, null ratios, and a 50-row
//! slice from Parquet, Arrow, DuckDB, DuckLake, and Iceberg files.
//!
//! ## Security invariants
//!
//! - **Read-only file descriptors only** — no write access to inspected files.
//! - **No network access** — all data is local.
//! - **No secret exposure** — inspection results never contain credential material.
//!
//! See docs/architecture/architecture.md and ADR-002 (Hybrid Rust Allocation Strategy).

pub mod error;
pub mod format;
pub mod inspector;
pub mod schema;

pub use error::{DataQuicklookError, Result};
pub use inspector::Inspector;
pub use schema::{Format, InspectionResult, Preview, RowGroupInfo, Schema, SchemaField};