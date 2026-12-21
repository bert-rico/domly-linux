//! Structured audit logging for the Agent & Data Bridge.
//!
//! Every significant event (tool invoked, query classified, consent granted or
//! revoked, config patch proposed, theme switched, pod managed) is recorded as
//! a JSON line to stdout, which journald captures. The audit log records
//! **event names and metadata only** — never query bodies, PII literals, or
//! secret material. This keeps the log safe to store and inspect while still
//! providing a complete record of what the server did, when.
//!
//! The logger writes to an [`AuditSink`] so the output can be captured in
//! tests without touching the real stdout.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Raised when an audit event cannot be recorded.
#[derive(Debug, thiserror::Error)]
pub enum AuditError {
    /// The audit event could not be serialized.
    #[error("failed to serialize audit event: {0}")]
    Serialize(String),

    /// The audit sink could not be written to.
    #[error("failed to write audit log: {0}")]
    Io(String),
}

/// Result of an audit operation.
pub type Result<T> = std::result::Result<T, AuditError>;

/// A single audit event describing one server action.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AuditEvent {
    /// Unix timestamp (seconds) when the event occurred.
    pub timestamp: u64,
    /// The event name, e.g. `tool_invoked`, `query_classified`.
    pub event: String,
    /// Additional metadata (names only, never secret values).
    pub details: BTreeMap<String, String>,
}

impl AuditEvent {
    /// Construct a new audit event with the current timestamp.
    pub fn new(event: impl Into<String>, details: BTreeMap<String, String>) -> Self {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default();
        AuditEvent { timestamp, event: event.into(), details }
    }

    /// Serialize the event as a single JSON line.
    pub fn to_json_line(&self) -> Result<String> {
        let mut line = serde_json::to_string(self).map_err(|e| AuditError::Serialize(e.to_string()))?;
        line.push('\n');
        Ok(line)
    }
}

/// A sink that receives audit log lines.
///
/// The trait is object-safe so the logger can hold a `Box<dyn AuditSink>`.
pub trait AuditSink: Send + Sync {
    /// Write a single audit line to the sink.
    fn write(&self, line: &str) -> Result<()>;
}

/// An [`AuditSink`] that writes to stdout (captured by journald).
#[derive(Debug, Default)]
pub struct StdoutSink;

impl AuditSink for StdoutSink {
    fn write(&self, line: &str) -> Result<()> {
        use std::io::Write;
        let stdout = std::io::stdout();
        let mut lock = stdout.lock();
        lock.write_all(line.as_bytes()).map_err(|e| AuditError::Io(e.to_string()))?;
        lock.flush().map_err(|e| AuditError::Io(e.to_string()))?;
        Ok(())
    }
}

/// An [`AuditSink`] that records lines in memory (for testing).
///
/// The internal state is shared via [`std::sync::Arc`], so a test can clone the
/// sink, move one copy into the [`AuditLogger`], and still read the recorded
/// lines from the other copy.
#[derive(Debug, Clone, Default)]
pub struct MemorySink {
    lines: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl MemorySink {
    /// Create a new memory sink.
    pub fn new() -> Self {
        Self { lines: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())) }
    }

    /// The recorded lines, in order.
    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().map(|l| l.clone()).unwrap_or_default()
    }

    /// The number of recorded lines.
    pub fn len(&self) -> usize {
        self.lines.lock().map(|l| l.len()).unwrap_or(0)
    }

    /// Whether the sink is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl AuditSink for MemorySink {
    fn write(&self, line: &str) -> Result<()> {
        if let Ok(mut lines) = self.lines.lock() {
            lines.push(line.to_string());
        }
        Ok(())
    }
}

/// Append-only audit logger for the Agent & Data Bridge.
///
/// The logger records structured JSON events to an [`AuditSink`]. Only event
/// names and metadata are recorded, never query bodies or secret values.
pub struct AuditLogger {
    sink: Box<dyn AuditSink>,
}

impl AuditLogger {
    /// Create a new logger with the given sink.
    pub fn new(sink: Box<dyn AuditSink>) -> Self {
        Self { sink }
    }

    /// Create a logger that writes to stdout.
    pub fn stdout() -> Self {
        Self::new(Box::new(StdoutSink))
    }

    /// Record an event with the given details.
    pub fn record(&self, event: impl Into<String>, details: BTreeMap<String, String>) -> Result<()> {
        let audit_event = AuditEvent::new(event, details);
        let line = audit_event.to_json_line()?;
        self.sink.write(&line)
    }

    /// Record an event with no additional details.
    pub fn record_simple(&self, event: impl Into<String>) -> Result<()> {
        self.record(event, BTreeMap::new())
    }

    /// Record a tool invocation event.
    pub fn record_tool_invocation(&self, tool: &str, readonly: bool) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("tool".to_string(), tool.to_string());
        details.insert("readonly".to_string(), readonly.to_string());
        self.record("tool_invoked", details)
    }

    /// Record a query classification event.
    pub fn record_query_classification(&self, allowed: bool, reason: &str) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("allowed".to_string(), allowed.to_string());
        details.insert("reason".to_string(), reason.to_string());
        self.record("query_classified", details)
    }

    /// Record a consent grant event.
    pub fn record_consent_granted(&self, resource: &str, granted_by: &str) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("resource".to_string(), resource.to_string());
        details.insert("granted_by".to_string(), granted_by.to_string());
        self.record("consent_granted", details)
    }

    /// Record a consent revoke event.
    pub fn record_consent_revoked(&self, resource: &str) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("resource".to_string(), resource.to_string());
        self.record("consent_revoked", details)
    }

    /// Record a config patch proposed event.
    pub fn record_config_patch(&self, path: &str, approved: bool) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("path".to_string(), path.to_string());
        details.insert("approved".to_string(), approved.to_string());
        self.record("config_patch", details)
    }

    /// Record a theme switch event.
    pub fn record_theme_switch(&self, from: &str, to: &str) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("from".to_string(), from.to_string());
        details.insert("to".to_string(), to.to_string());
        self.record("theme_switched", details)
    }

    /// Record a pod management event.
    pub fn record_pod_management(&self, action: &str, pod: &str) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("action".to_string(), action.to_string());
        details.insert("pod".to_string(), pod.to_string());
        self.record("pod_management", details)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_event_serialization() {
        let mut details = BTreeMap::new();
        details.insert("key".to_string(), "value".to_string());
        let event = AuditEvent::new("test_event", details);

        assert_eq!(event.event, "test_event");
        assert!(event.timestamp > 0);
        assert_eq!(event.details.get("key").unwrap(), "value");
    }

    #[test]
    fn audit_event_to_json_line() {
        let mut details = BTreeMap::new();
        details.insert("key".to_string(), "value".to_string());
        let event = AuditEvent::new("test_event", details);

        let json = event.to_json_line().unwrap();
        assert!(json.contains("\"event\":\"test_event\""));
        assert!(json.contains("\"key\":\"value\""));
        assert!(json.ends_with('\n'));
    }

    #[test]
    fn memory_sink_records_lines() {
        let sink = MemorySink::new();
        assert!(sink.is_empty());

        sink.write("test line 1").unwrap();
        sink.write("test line 2").unwrap();

        assert_eq!(sink.len(), 2);
        let lines = sink.lines();
        assert_eq!(lines[0], "test line 1");
        assert_eq!(lines[1], "test line 2");
    }

    #[test]
    fn audit_logger_records_events() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_simple("test_event").unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"test_event\""));
    }

    #[test]
    fn audit_logger_record_tool_invocation() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_tool_invocation("get_journal_errors", true).unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"tool_invoked\""));
        assert!(lines[0].contains("\"tool\":\"get_journal_errors\""));
    }

    #[test]
    fn audit_logger_record_query_classification() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_query_classification(false, "raw_row_query").unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"query_classified\""));
        assert!(lines[0].contains("\"allowed\":\"false\""));
    }

    #[test]
    fn audit_logger_record_consent() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_consent_granted("users", "uid:1000").unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"consent_granted\""));
        assert!(lines[0].contains("\"resource\":\"users\""));
    }

    #[test]
    fn audit_logger_record_consent_revoked() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_consent_revoked("users").unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"consent_revoked\""));
    }

    #[test]
    fn audit_logger_record_config_patch() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_config_patch("/etc/domly/config.toml", true).unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"config_patch\""));
        assert!(lines[0].contains("\"approved\":\"true\""));
    }

    #[test]
    fn audit_logger_record_theme_switch() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_theme_switch("light", "dark").unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"theme_switched\""));
        assert!(lines[0].contains("\"from\":\"light\""));
        assert!(lines[0].contains("\"to\":\"dark\""));
    }

    #[test]
    fn audit_logger_record_pod_management() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_pod_management("start", "data-processor").unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"pod_management\""));
        assert!(lines[0].contains("\"action\":\"start\""));
    }
}