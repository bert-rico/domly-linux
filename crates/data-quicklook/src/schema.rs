//! Schema and inspection result types.
//!
//! These types represent the metadata extracted from data files by the inspector.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Supported data file formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// Apache Parquet columnar format.
    Parquet,
    /// Apache Arrow in-memory format.
    Arrow,
    /// Arrow IPC (Flight) format.
    Ipc,
    /// Comma-separated values.
    Csv,
    /// JSON Lines (newline-delimited JSON).
    Jsonl,
    /// DuckDB database file.
    DuckDB,
    /// DuckLake lakehouse format.
    DuckLake,
    /// Apache Iceberg table metadata.
    Iceberg,
}

impl Format {
    /// Detect the format from a file extension.
    pub fn from_extension(path: &std::path::Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        match ext.to_lowercase().as_str() {
            "parquet" => Some(Format::Parquet),
            "arrow" => Some(Format::Arrow),
            "ipc" => Some(Format::Ipc),
            "csv" => Some(Format::Csv),
            "jsonl" | "ndjson" => Some(Format::Jsonl),
            "duckdb" => Some(Format::DuckDB),
            "ducklake" => Some(Format::DuckLake),
            "iceberg" => Some(Format::Iceberg),
            _ => None,
        }
    }

    /// Get the human-readable name for this format.
    pub fn display_name(&self) -> &'static str {
        match self {
            Format::Parquet => "Parquet",
            Format::Arrow => "Arrow",
            Format::Ipc => "Arrow IPC",
            Format::Csv => "CSV",
            Format::Jsonl => "JSONL",
            Format::DuckDB => "DuckDB",
            Format::DuckLake => "DuckLake",
            Format::Iceberg => "Iceberg",
        }
    }
}

/// A field in a data schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaField {
    /// The field name.
    pub name: String,
    /// The data type (e.g., "INT64", "FLOAT64", "STRING", "BOOLEAN").
    pub data_type: String,
    /// Whether this field can contain NULL values.
    pub nullable: bool,
}

/// The schema of a data file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schema {
    /// The fields defined in the schema.
    pub fields: Vec<SchemaField>,
    /// Optional metadata about the file format.
    pub metadata: HashMap<String, String>,
}

impl Schema {
    /// Create an empty schema.
    pub fn new() -> Self {
        Self { fields: Vec::new(), metadata: HashMap::new() }
    }

    /// Add a field to the schema.
    pub fn add_field(&mut self, field: SchemaField) {
        self.fields.push(field);
    }

    /// Create a schema from a slice of fields.
    pub fn from_fields(fields: Vec<SchemaField>) -> Self {
        Self { fields, metadata: HashMap::new() }
    }

    /// Check if the schema is empty.
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }
}

impl Default for Schema {
    fn default() -> Self {
        Self::new()
    }
}

/// Information about a row group in a columnar file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowGroupInfo {
    /// Zero-based index of the row group.
    pub index: usize,
    /// Number of rows in this row group.
    pub row_count: u64,
    /// Byte size of this row group.
    pub byte_size: u64,
    /// Column offset ranges for each column in this row group.
    pub column_offsets: Vec<ColumnOffset>,
}

/// Offset information for a column in a row group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnOffset {
    /// Column name.
    pub column: String,
    /// Zero-based offset within the file.
    pub offset: u64,
}

/// Information about a file's row groups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileInfo {
    /// All row groups in the file.
    pub row_groups: Vec<RowGroupInfo>,
    /// Total number of rows in the file.
    pub total_rows: u64,
    /// Total byte size of the file.
    pub total_byte_size: u64,
}

/// Summary statistics for a column.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ColumnStatistics {
    /// Minimum value found (as string representation).
    pub min_value: Option<String>,
    /// Maximum value found (as string representation).
    pub max_value: Option<String>,
    /// Null count.
    pub null_count: u64,
    /// Distinct value count (approximate).
    pub distinct_count: Option<u64>,
}

/// Per-column statistics (including null percentage).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ColumnStats {
    /// Per-column statistics.
    pub column_stats: HashMap<String, ColumnStatistics>,
}

/// A preview of rows from the data file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preview {
    /// The columns displayed in the preview.
    pub columns: Vec<String>,
    /// Row data in column-major order.
    pub rows: Vec<Vec<String>>,
    /// Number of rows in the preview.
    pub row_count: usize,
}

/// Complete inspection result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InspectionResult {
    /// The detected format.
    pub format: Format,
    /// The extracted schema.
    pub schema: Schema,
    /// Number of rows in the file.
    pub row_count: u64,
    /// Total file size in bytes.
    pub file_size: u64,
    /// Number of columns.
    pub column_count: usize,
    /// Total number of row groups.
    pub row_group_count: usize,
    /// Information about row groups.
    pub row_groups: Vec<RowGroupInfo>,
    /// Per-column statistics.
    pub column_stats: ColumnStats,
    /// Min/max value bounds for each column.
    pub zone_maps: HashMap<String, (Option<String>, Option<String>)>,
    /// Null percentages per column.
    pub null_percentages: HashMap<String, f64>,
    /// Row preview (first 50 rows).
    pub preview: Preview,
}

impl InspectionResult {
    /// Create a new inspection result.
    pub fn new(format: Format) -> Self {
        Self {
            format,
            schema: Schema::new(),
            row_count: 0,
            file_size: 0,
            column_count: 0,
            row_group_count: 0,
            row_groups: Vec::new(),
            column_stats: ColumnStats::default(),
            zone_maps: HashMap::new(),
            null_percentages: HashMap::new(),
            preview: Preview { columns: Vec::new(), rows: Vec::new(), row_count: 0 },
        }
    }

    /// Create a builder for constructing an inspection result.
    pub fn builder(format: Format) -> InspectionResultBuilder {
        InspectionResultBuilder::new(format)
    }
}

/// Builder for constructing [`InspectionResult`] instances.
#[derive(Debug)]
pub struct InspectionResultBuilder {
    result: InspectionResult,
}

impl InspectionResultBuilder {
    /// Create a new builder for the given format.
    pub fn new(format: Format) -> Self {
        Self { result: InspectionResult::new(format) }
    }

    /// Set the schema.
    pub fn with_schema(mut self, schema: Schema) -> Self {
        let column_count = schema.fields.len();
        self.result.schema = schema;
        self.result.column_count = column_count;
        self
    }

    /// Set the row count.
    pub fn with_row_count(mut self, count: u64) -> Self {
        self.result.row_count = count;
        self
    }

    /// Set the file size.
    pub fn with_file_size(mut self, size: u64) -> Self {
        self.result.file_size = size;
        self
    }

    /// Add a row group.
    pub fn add_row_group(mut self, row_group: RowGroupInfo) -> Self {
        self.result.row_group_count += 1;
        self.result.row_groups.push(row_group);
        self
    }

    /// Set the preview.
    pub fn with_preview(mut self, columns: Vec<String>, rows: Vec<Vec<String>>, row_count: usize) -> Self {
        self.result.preview = Preview { columns, rows, row_count };
        self
    }

    /// Build the inspection result.
    pub fn build(self) -> InspectionResult {
        self.result
    }
}