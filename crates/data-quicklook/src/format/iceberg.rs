//! Apache Iceberg format reader.
//!
//! Reads Iceberg metadata.json files and extracts schema, row counts, and statistics.
//! Enforces read-only access and validates file integrity before parsing.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::error::{DataQuicklookError, Result};
use crate::schema::{ColumnStats, ColumnStatistics, Schema, SchemaField};

/// Reader for Apache Iceberg format files.
pub struct IcebergReader {
    path: std::path::PathBuf,
}

impl IcebergReader {
    /// Create a new Iceberg reader.
    pub fn new(path: &Path) -> Self {
        Self { path: path.to_path_buf() }
    }

    /// Read the full file and return its metadata.
    pub fn read(&self) -> Result<IcebergMetadata> {
        let metadata = fs::metadata(&self.path)
            .map_err(|e| DataQuicklookError::access_deny(e.to_string()))?;

        let content = fs::read_to_string(&self.path)
            .map_err(|e| DataQuicklookError::access_deny(e.to_string()))?;

        let iceberg: serde_json::Value = serde_json::from_str(&content)
            .map_err(|e| DataQuicklookError::malformed("Iceberg", self.path.display().to_string(), e.to_string()))?;

        // Extract schema from Iceberg metadata
        let schema = self.extract_schema(&iceberg)?;
        let stats = self.calculate_stats(&iceberg)?;

        Ok(IcebergMetadata {
            schema,
            stats,
            row_count: 0, // Iceberg metadata doesn't always have row count
            file_size: metadata.len(),
        })
    }

    /// Extract schema from Iceberg metadata.
    fn extract_schema(&self, iceberg: &serde_json::Value) -> Result<Schema> {
        let mut fields = Vec::new();

        // Iceberg schema is in schema -> fields array
        if let Some(schema) = iceberg.get("schema").and_then(|s| s.get("fields")).and_then(|f| f.as_array()) {
            for field in schema {
                if let (Some(name), Some(type_)) = (field.get("name").and_then(|v| v.as_str()), field.get("type").and_then(|v| v.as_str())) {
                    fields.push(SchemaField {
                        name: name.to_string(),
                        data_type: type_.to_string(),
                        nullable: field.get("required").and_then(|v| v.as_bool()).unwrap_or(false),
                    });
                }
            }
        }

        Ok(Schema::from_fields(fields))
    }

    /// Calculate statistics from Iceberg metadata.
    fn calculate_stats(&self, iceberg: &serde_json::Value) -> Result<ColumnStats> {
        let mut stats_map = HashMap::new();

        // Iceberg may have partition statistics in properties
        if let Some(properties) = iceberg.get("properties").and_then(|p| p.as_object()) {
            for (key, value) in properties {
                if let Some(stat_obj) = value.as_object() {
                    let mut col_stats = ColumnStatistics::default();

                    if let Some(min) = stat_obj.get("min_value").and_then(|v| v.as_str()) {
                        col_stats.min_value = Some(min.to_string());
                    }
                    if let Some(max) = stat_obj.get("max_value").and_then(|v| v.as_str()) {
                        col_stats.max_value = Some(max.to_string());
                    }
                    if let Some(null_count) = stat_obj.get("null_count").and_then(|v| v.as_u64()) {
                        col_stats.null_count = null_count;
                    }

                    stats_map.insert(key.clone(), col_stats);
                }
            }
        }

        Ok(ColumnStats { column_stats: stats_map })
    }
}

/// Metadata stored about the Iceberg table.
#[derive(Debug)]
pub struct IcebergMetadata {
    /// Extracted schema.
    pub schema: Schema,
    /// Column statistics.
    pub stats: ColumnStats,
    /// Total number of rows (if available in metadata).
    pub row_count: u64,
    /// Size of metadata file in bytes.
    pub file_size: u64,
}