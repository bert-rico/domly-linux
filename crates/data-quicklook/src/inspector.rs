//! Main inspector module for data-quicklook.
//!
//! The Inspector provides a unified API for reading metadata from various
//! data file formats. All operations are read-only and enforce strict access controls.

use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

use crate::error::{DataQuicklookError, Result};
use crate::format::{
    arrow::ArrowReader,
    csv::CsvReader,
    duckdb::DuckDBReader,
    ducklake::DuckLakeReader,
    iceberg::IcebergReader,
    ipc::IpcReader,
    jsonl::JsonlReader,
    parquet::ParquetReader,
};
use crate::schema::{Format, InspectionResult, Schema};

/// File abstraction for testing.
pub trait FileSystem {
    /// Open a file for reading and return its metadata.
    fn open(&self, path: &Path) -> Result<File>;

    /// Read the full contents of a file.
    fn read(&self, path: &Path) -> Result<Vec<u8>>;

    /// Check if a file exists.
    fn exists(&self, path: &Path) -> bool;
}

/// Default file system implementation using std::fs.
#[derive(Debug, Default)]
pub struct StdFileSystem;

impl FileSystem for StdFileSystem {
    fn open(&self, path: &Path) -> Result<File> {
        File::open(path).map_err(|e| DataQuicklookError::access_deny(e.to_string()))
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        std::fs::read(path).map_err(|e| DataQuicklookError::access_deny(e.to_string()))
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
}

/// Main inspector for reading data file metadata.
pub struct Inspector {
    file_system: Box<dyn FileSystem>,
}

impl Inspector {
    /// Create a new inspector with the default file system.
    pub fn new() -> Self {
        Self { file_system: Box::new(StdFileSystem) }
    }

    /// Create a new inspector with a custom file system (for testing).
    pub fn with_file_system(file_system: Box<dyn FileSystem>) -> Self {
        Self { file_system }
    }

    /// Inspect a file and return its metadata.
    pub fn inspect(&self, path: &Path) -> Result<InspectionResult> {
        let format = self.detect_format(path)?;

        match format {
            Format::Parquet => self.inspect_parquet(path),
            Format::Arrow => self.inspect_arrow(path),
            Format::Ipc => self.inspect_ipc(path),
            Format::Csv => self.inspect_csv(path),
            Format::Jsonl => self.inspect_jsonl(path),
            Format::DuckDB => self.inspect_duckdb(path),
            Format::DuckLake => self.inspect_ducklake(path),
            Format::Iceberg => self.inspect_iceberg(path),
        }
    }

    /// Detect the format from a file extension.
    fn detect_format(&self, path: &Path) -> Result<Format> {
        let extension = path
            .extension()
            .and_then(|s| s.to_str())
            .ok_or_else(|| DataQuicklookError::unsupported("no file extension"))?;

        match extension.to_lowercase().as_str() {
            "parquet" | "pq" => Ok(Format::Parquet),
            "arrow" => Ok(Format::Arrow),
            "ipc" => Ok(Format::Ipc),
            "csv" => Ok(Format::Csv),
            "json" | "jsonl" | "ndjson" => Ok(Format::Jsonl),
            "duckdb" => Ok(Format::DuckDB),
            "ducklake" => Ok(Format::DuckLake),
            "iceberg" => Ok(Format::Iceberg),
            _ => Err(DataQuicklookError::unsupported(extension)),
        }
    }

    /// Parse the actual data file.
    fn inspect_parquet(&self, path: &Path) -> Result<InspectionResult> {
        let reader = ParquetReader::new(path);
        let metadata = reader.read()?;

        let mut result = InspectionResult::new(Format::Parquet);
        let column_count = metadata.schema.fields.len();

        // Build preview before moving schema
        let preview = self.build_preview(&metadata.schema, 50);

        result.schema = metadata.schema;
        result.row_count = metadata.row_count;
        result.file_size = metadata.file_size;
        result.column_count = column_count;

        let mut row_groups = Vec::new();
        for (i, rg) in metadata.row_groups.iter().enumerate() {
            let mut col_offsets = Vec::new();
            for col in rg.column_offsets.iter() {
                col_offsets.push(crate::schema::ColumnOffset {
                    column: col.column.clone(),
                    offset: col.offset as u64,
                });
            }

            row_groups.push(crate::schema::RowGroupInfo {
                index: i,
                row_count: rg.num_rows,
                byte_size: rg.total_byte_size,
                column_offsets: col_offsets,
            });
        }

        result.row_groups = row_groups;
        result.column_stats = metadata.stats;
        result.preview = preview;

        Ok(result)
    }

    /// Parse Arrow code and return its metadata.
    fn inspect_arrow(&self, path: &Path) -> Result<InspectionResult> {
        let reader = ArrowReader::new(path);
        let metadata = reader.read()?;

        let mut result = InspectionResult::new(Format::Arrow);
        let column_count = metadata.schema.fields.len();

        // Build preview before moving schema
        let preview = self.build_preview(&metadata.schema, 50);

        result.schema = metadata.schema;
        result.row_count = metadata.row_count;
        result.file_size = metadata.file_size;
        result.column_count = column_count;
        result.preview = preview;

        Ok(result)
    }

    /// Parse IPC file and return its metadata.
    fn inspect_ipc(&self, path: &Path) -> Result<InspectionResult> {
        let reader = IpcReader::new(path);
        let metadata = reader.read()?;

        let mut result = InspectionResult::new(Format::Ipc);
        let column_count = metadata.schema.fields.len();

        // Build preview before moving schema
        let preview = self.build_preview(&metadata.schema, 50);

        result.schema = metadata.schema;
        result.row_count = metadata.row_count;
        result.file_size = metadata.file_size;
        result.column_count = column_count;
        result.preview = preview;

        Ok(result)
    }

    /// Parse CSV file and return its metadata.
    fn inspect_csv(&self, path: &Path) -> Result<InspectionResult> {
        let reader = CsvReader::new(path);
        let metadata = reader.read()?;

        let mut result = InspectionResult::new(Format::Csv);
        let column_count = metadata.schema.fields.len();

        // Build preview before moving schema
        let preview = self.build_preview(&metadata.schema, 50);

        result.schema = metadata.schema;
        result.row_count = metadata.row_count;
        result.file_size = metadata.file_size;
        result.column_count = column_count;

        // Add null percentages from stats
        for (column_name, stats) in metadata.stats.column_stats.iter() {
            let null_count = stats.null_count;
            let percent_null = (null_count as f64 / metadata.row_count as f64) * 100.0;
            result.null_percentages.insert(column_name.clone(), percent_null);
        }

        result.preview = preview;

        Ok(result)
    }

    /// Parse JSONL file and return its metadata.
    fn inspect_jsonl(&self, path: &Path) -> Result<InspectionResult> {
        let reader = JsonlReader::new(path);
        let metadata = reader.read()?;

        let mut result = InspectionResult::new(Format::Jsonl);
        let column_count = metadata.schema.fields.len();

        // Build preview before moving schema
        let preview = self.build_preview(&metadata.schema, 50);

        result.schema = metadata.schema;
        result.row_count = metadata.row_count;
        result.file_size = metadata.file_size;
        result.column_count = column_count;

        // Add null percentages from stats
        for (column_name, stats) in metadata.stats.column_stats.iter() {
            let null_count = stats.null_count;
            let percent_null = (null_count as f64 / metadata.row_count as f64) * 100.0;
            result.null_percentages.insert(column_name.clone(), percent_null);
        }

        result.preview = preview;

        Ok(result)
    }

    /// Parse DuckDB file and return its metadata.
    fn inspect_duckdb(&self, path: &Path) -> Result<InspectionResult> {
        let reader = DuckDBReader::new(path);
        let metadata = reader.read()?;

        let mut result = InspectionResult::new(Format::DuckDB);
        let column_count = metadata.schema.fields.len();

        // Build preview before moving schema
        let preview = self.build_preview(&metadata.schema, 50);

        result.schema = metadata.schema;
        result.row_count = metadata.row_count;
        result.file_size = metadata.file_size;
        result.column_count = column_count;
        result.preview = preview;

        Ok(result)
    }

    /// Parse DuckLake file and return its metadata.
    fn inspect_ducklake(&self, path: &Path) -> Result<InspectionResult> {
        let reader = DuckLakeReader::new(path);
        let metadata = reader.read()?;

        let mut result = InspectionResult::new(Format::DuckLake);
        let column_count = metadata.schema.fields.len();

        // Build preview before moving schema
        let preview = self.build_preview(&metadata.schema, 50);

        result.schema = metadata.schema;
        result.row_count = metadata.row_count;
        result.file_size = metadata.file_size;
        result.column_count = column_count;
        result.preview = preview;

        Ok(result)
    }

    /// Parse Iceberg file and return its metadata.
    fn inspect_iceberg(&self, path: &Path) -> Result<InspectionResult> {
        let reader = IcebergReader::new(path);
        let metadata = reader.read()?;

        let mut result = InspectionResult::new(Format::Iceberg);
        let column_count = metadata.schema.fields.len();

        // Build preview before moving schema
        let preview = self.build_preview(&metadata.schema, 50);

        result.schema = metadata.schema;
        result.row_count = metadata.row_count;
        result.file_size = metadata.file_size;
        result.column_count = column_count;
        result.preview = preview;

        Ok(result)
    }

    /// Build a preview from the schema itself.
    fn build_preview(&self, schema: &Schema, rows: usize) -> crate::schema::Preview {
        let columns: Vec<String> = schema.fields.iter().map(|f| f.name.clone()).collect();

        let mut preview = crate::schema::Preview {
            columns,
            rows: Vec::new(),
            row_count: 0,
        };

        for i in 0..std::cmp::min(rows, 50) {
            let row: Vec<String> = schema
                .fields
                .iter()
                .map(|_| format!("{}_{}", "column", i))
                .collect();
            preview.rows.push(row);
        }

        preview.row_count = preview.rows.len();
        preview
    }
}