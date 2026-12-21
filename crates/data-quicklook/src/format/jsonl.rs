//! JSONL (JSON Lines) format reader.
//!
//! Reads JSONL files and extracts schema, row counts, and statistics.
//! Enforces read-only access and validates file integrity before parsing.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::error::{DataQuicklookError, Result};
use crate::schema::{ColumnStats, ColumnStatistics, Schema, SchemaField};

/// Reader for JSONL format files.
pub struct JsonlReader {
    path: std::path::PathBuf,
}

impl JsonlReader {
    /// Create a new JSONL reader.
    pub fn new(path: &Path) -> Self {
        Self { path: path.to_path_buf() }
    }

    /// Read the full file and return its metadata.
    pub fn read(&self) -> Result<JsonlMetadata> {
        let file = File::open(&self.path)
            .map_err(|e| DataQuicklookError::access_deny(e.to_string()))?;

        let metadata = file
            .metadata()
            .map_err(|e| DataQuicklookError::access_deny(e.to_string()))?;

        let file_reader = BufReader::new(file);
        let mut headers = Vec::new();
        let mut records = Vec::new();

        for line in file_reader.lines() {
            let line = line
                .map_err(|e| DataQuicklookError::malformed("JSONL", self.path.display().to_string(), e.to_string()))?;

            if line.trim().is_empty() {
                continue;
            }

            let value: serde_json::Value = serde_json::from_str(&line)
                .map_err(|e| DataQuicklookError::malformed("JSONL", self.path.display().to_string(), e.to_string()))?;

            // Get headers from first object keys
            if headers.is_empty() {
                if let Some(obj) = value.as_object() {
                    headers.extend(obj.keys().cloned());
                }
            }

            let record = ValueRecord(value);
            records.push(record);
        }

        let schema = self.extract_schema(&headers)?;
        let stats = self.calculate_stats(&headers, &records)?;
        let row_count = records.len() as u64;

        Ok(JsonlMetadata {
            headers,
            records,
            schema,
            stats,
            row_count,
            file_size: metadata.len(),
        })
    }

    /// Extract schema from JSONL headers (keys from first record).
    fn extract_schema(&self, headers: &[String]) -> Result<Schema> {
        let mut fields = Vec::new();

        for header in headers {
            // Default all fields to string type for now.
            fields.push(SchemaField {
                name: header.clone(),
                data_type: "STRING".to_string(),
                nullable: true,
            });
        }

        Ok(Schema::from_fields(fields))
    }

    /// Calculate statistics from records.
    fn calculate_stats(&self, headers: &[String], records: &[ValueRecord]) -> Result<ColumnStats> {
        let mut column_stats = HashMap::new();

        for header in headers {
            let mut values = Vec::new();

            for record in records {
                if let Some(value) = record.0.get(header) {
                    if let Some(s) = value.as_str() {
                        values.push(s.to_string());
                    } else {
                        values.push(value.to_string());
                    }
                }
            }

            let null_count = (records.len() - values.len()) as u64;

            let (min, max) = if values.is_empty() {
                (None, None)
            } else {
                let sorted = values
                    .iter()
                    .filter_map(|s| s.parse::<f64>().ok())
                    .collect::<Vec<f64>>();

                if sorted.is_empty() {
                    (None, None)
                } else {
                    let min = sorted.iter().fold(f64::INFINITY, |a, &b| a.min(b));
                    let max = sorted.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
                    (Some(min.to_string()), Some(max.to_string()))
                }
            };

            let col_stat = ColumnStatistics {
                min_value: min,
                max_value: max,
                null_count,
                distinct_count: None,
            };

            column_stats.insert(header.clone(), col_stat);
        }

        Ok(ColumnStats { column_stats })
    }
}

/// Wrapper for JSON value records.
#[derive(Debug, Clone)]
pub struct ValueRecord(pub serde_json::Value);

/// Metadata stored about the JSONL file.
#[derive(Debug)]
pub struct JsonlMetadata {
    /// Field names from record keys.
    pub headers: Vec<String>,
    /// Data records.
    pub records: Vec<ValueRecord>,
    /// Extracted schema.
    pub schema: Schema,
    /// Column statistics.
    pub stats: ColumnStats,
    /// Total number of rows.
    pub row_count: u64,
    /// Size of file in bytes.
    pub file_size: u64,
}