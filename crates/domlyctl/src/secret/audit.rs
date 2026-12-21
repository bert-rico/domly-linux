//! Append-only audit logging for secret access.
//!
//! Every decryption, listing, and rotation event is recorded as a JSON line.
//! The audit log records **key names and metadata only** — never secret
//! values. This keeps the log safe to store and inspect while still providing
//! a complete record of who accessed which secret, when.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{DomlyError, Result};

/// A single audit event describing one secret access.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AuditEvent {
    /// Unix timestamp (seconds) when the event occurred.
    pub timestamp: u64,
    /// The action performed: `decrypt`, `list`, `rotate`, `exec`.
    pub action: String,
    /// The secret file that was accessed.
    pub path: String,
    /// The keys that were decrypted or listed (names only, never values).
    pub keys: Vec<String>,
}

impl AuditEvent {
    /// Construct a new audit event with the current timestamp.
    fn new(action: impl Into<String>, path: impl Into<String>, keys: Vec<String>) -> Self {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default();
        AuditEvent { timestamp, action: action.into(), path: path.into(), keys }
    }
}

/// Append-only audit log backed by a JSON-lines file.
#[derive(Debug, Clone)]
pub struct AuditLog {
    path: PathBuf,
}

impl AuditLog {
    /// Open (or create) the audit log at `path`.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        AuditLog { path: path.into() }
    }

    /// The path of the underlying log file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append a single event to the log.
    ///
    /// The event is serialized as one JSON line. Only key **names** are
    /// recorded, never secret values.
    pub fn record(&self, action: impl Into<String>, path: impl AsRef<Path>, keys: &[String]) -> Result<()> {
        let event = AuditEvent::new(action, path.as_ref().display().to_string(), keys.to_vec());
        let mut line = serde_json::to_string(&event).map_err(|e| DomlyError::Io { message: e.to_string() })?;
        line.push('\n');

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|e| DomlyError::io(format!("cannot open audit log: {e}")))?;

        file.write_all(line.as_bytes()).map_err(|e| DomlyError::io(format!("cannot write audit log: {e}")))
    }

    /// Read back all recorded events (for tests and inspection).
    pub fn records(&self) -> Result<Vec<AuditEvent>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let content = std::fs::read_to_string(&self.path).map_err(|e| DomlyError::io(format!("cannot read audit log: {e}")))?;
        let mut events = Vec::new();
        for line in content.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let event: AuditEvent = serde_json::from_str(line)
                .map_err(|e| DomlyError::io(format!("corrupt audit log: {e}")))?;
            events.push(event);
        }
        Ok(events)
    }
}