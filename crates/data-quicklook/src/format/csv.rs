//! CSV format reader.
//!
//! Reads CSV files and extracts schema, row counts, and statistics.
//! Enforces read-only access and validates file integrity before parsing.

use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use crate::error::{DataQuicklookError, Result};
use crate::schema::{ColumnStats, ColumnStatistics, Schema, SchemaField};

/// Reader for CSV format files.
pub struct CsvReader {
    path: std::path::PathBuf,
}

impl CsvReader {
    /// Create a new CSV reader.
    pub fn new(path: &Path) -> Self {
        Self { path: path.to_path_buf() }
    }

    /// Read the full file and return its metadata.
    pub fn read(&self) -> Result<CsvMetadata> {
        let file = File::open(&self.path)
            .map_err(|e| DataQuicklookError::access_deny(e.to_string()))?;

        let metadata = file
            .metadata()
            .map_err(|e| DataQuicklookError::access_deny(e.to_string()))?;

        let readable = BufReader::new(file);
        let mut reader = csv::Reader::from_reader(readable);

        // Get headers from the CSV reader
        let headers: Vec<String> = reader
            .headers()
            .map_err(|e| DataQuicklookError::malformed("CSV", self.path.display().to_string(), e.to_string()))?
            .iter()
            .map(|s| s.to_string())
            .collect();

        let mut records = Vec::new();

        for result in reader.records() {
            let result = result
                .map_err(|e| DataQuicklookError::malformed("CSV", self.path.display().to_string(), e.to_string()))?;

            let record: Vec<String> = result
                .iter()
                .map(|field| field.to_string())
                .collect();
            records.push(record);
        }

        let schema = self.extract_schema(&headers)?;
        let stats = self.calculate_stats(&headers, &records)?;
        let row_count = records.len() as u64;

        Ok(CsvMetadata {
            headers,
            records,
            schema,
            stats,
            row_count,
            file_size: metadata.len(),
        })
    }

    /// Extract schema from CSV headers.
    fn extract_schema(&self, headers: &[String]) -> Result<Schema> {
        let mut fields = Vec::new();

        for header in headers {
            // Default all CSV fields to string type for now.
            fields.push(SchemaField {
                name: header.clone(),
                data_type: "STRING".to_string(),
                nullable: true, // CSV doesn't have explicit nulls
            });
        }

        Ok(Schema::from_fields(fields))
    }

    /// Calculate statistics from records.
    fn calculate_stats(&self, headers: &[String], records: &[Vec<String>]) -> Result<ColumnStats> {
        let mut column_stats = HashMap::new();

        for (col_idx, header) in headers.iter().enumerate() {
            let mut values = Vec::new();

            for record in records {
                if let Some(value) = record.get(col_idx) {
                    if !value.is_empty() {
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

/// Metadata stored about the CSV file.
#[derive(Debug)]
pub struct CsvMetadata {
    /// Field names from header row.
    pub headers: Vec<String>,
    /// Data records (row values).
    pub records: Vec<Vec<String>>,
    /// Extracted schema.
    pub schema: Schema,
    /// Column statistics.
    pub stats: ColumnStats,
    /// Total number of rows (excluding header).
    pub row_count: u64,
    /// Size of file in bytes.
    pub file_size: u64,
}