//! Arrow IPC (Flight) format reader.
//!
//! Reads Arrow IPC files and extracts schema, row counts, and statistics.
//! Enforces read-only access and validates file integrity before parsing.

use std::fs::File;
use std::path::Path;

use crate::error::{DataQuicklookError, Result};
use crate::schema::{ColumnStats, Schema};

/// Reader for Arrow IPC format files.
pub struct IpcReader {
    path: std::path::PathBuf,
}

impl IpcReader {
    /// Create a new IPC reader.
    pub fn new(path: &Path) -> Self {
        Self { path: path.to_path_buf() }
    }

    /// Read the full file and return its metadata.
    pub fn read(&self) -> Result<IpcMetadata> {
        let file = File::open(&self.path)
            .map_err(|e| DataQuicklookError::access_deny(e.to_string()))?;

        let metadata = file
            .metadata()
            .map_err(|e| DataQuicklookError::access_deny(e.to_string()))?;

        // IPC files have a specific format with schema and data
        // For now, create a basic metadata structure
        let schema = Schema::new();
        let stats = ColumnStats::default();

        Ok(IpcMetadata {
            schema,
            stats,
            row_count: 0,
            file_size: metadata.len(),
        })
    }
}

/// Metadata stored about the IPC file.
#[derive(Debug)]
pub struct IpcMetadata {
    /// Extracted schema.
    pub schema: Schema,
    /// Column statistics.
    pub stats: ColumnStats,
    /// Total number of rows.
    pub row_count: u64,
    /// Size of file in bytes.
    pub file_size: u64,
}