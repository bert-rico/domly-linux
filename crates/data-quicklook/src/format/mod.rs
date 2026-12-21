//! Format-specific readers for data-quicklook.
//!
//! Each module implements reading and metadata extraction for a specific
//! data file format. All readers are read-only and enforce strict access controls.

pub mod csv;
pub mod jsonl;
pub mod parquet;
pub mod arrow;
pub mod ipc;
pub mod duckdb;
pub mod ducklake;
pub mod iceberg;

pub use csv::CsvReader;
pub use jsonl::JsonlReader;
pub use parquet::ParquetReader;
pub use arrow::ArrowReader;
pub use ipc::IpcReader;
pub use duckdb::DuckDBReader;
pub use ducklake::DuckLakeReader;
pub use iceberg::IcebergReader;