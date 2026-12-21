//! Structured audit logging for the inference runtime.
//!
//! Every significant event (backend spawn, request forwarded, idle unload,
//! VRAM claim) is recorded as a JSON line to stdout, which journald captures.
//! The audit log records **event names and metadata only** — never request
//! bodies or secret material. This keeps the log safe to store and inspect
//! while still providing a complete record of what the supervisor did, when.
//!
//! The logger writes to a [`AuditSink`] so the output can be captured in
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

/// A single audit event describing one supervisor action.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AuditEvent {
    /// Unix timestamp (seconds) when the event occurred.
    pub timestamp: u64,
    /// The event name, e.g. `backend_spawn`, `request_forwarded`.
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

/// A [`AuditSink`] that writes to stdout (captured by journald).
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

/// A [`AuditSink`] that records lines in memory (for testing).
///
/// The internal state is shared via [`Arc`], so a test can clone the sink,
/// move one copy into the [`AuditLogger`], and still read the recorded lines
/// from the other copy.
#[derive(Debug, Clone, Default)]
pub struct MemorySink {
    lines: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl MemorySink {
    /// Create a new memory sink.
    pub fn new() -> Self {
        Self {
            lines: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        }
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

/// Append-only audit logger for the inference runtime.
///
/// The logger records structured JSON events to a [`AuditSink`]. Only event
/// names and metadata are recorded, never request bodies or secret values.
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

    /// Record a backend spawn event.
    pub fn record_spawn(&self, model: &str, pid: i32) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("model".to_string(), model.to_string());
        details.insert("pid".to_string(), pid.to_string());
        self.record("backend_spawn", details)
    }

    /// Record a backend termination event.
    pub fn record_terminate(&self, model: &str, pid: i32, reason: &str) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("model".to_string(), model.to_string());
        details.insert("pid".to_string(), pid.to_string());
        details.insert("reason".to_string(), reason.to_string());
        self.record("backend_terminate", details)
    }

    /// Record a request forwarded event.
    pub fn record_request(&self, method: &str, path: &str, model: &str) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("method".to_string(), method.to_string());
        details.insert("path".to_string(), path.to_string());
        details.insert("model".to_string(), model.to_string());
        self.record("request_forwarded", details)
    }

    /// Record a request queued event.
    pub fn record_queued(&self, queue_len: usize) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("queue_len".to_string(), queue_len.to_string());
        self.record("request_queued", details)
    }

    /// Record a health transition event.
    pub fn record_health_transition(&self, from: &str, to: &str) -> Result<()> {
        let mut details = BTreeMap::new();
        details.insert("from".to_string(), from.to_string());
        details.insert("to".to_string(), to.to_string());
        self.record("health_transition", details)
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
    fn audit_logger_record_spawn() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_spawn("test-model", 1234).unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"backend_spawn\""));
        assert!(lines[0].contains("\"model\":\"test-model\""));
        assert!(lines[0].contains("\"pid\":\"1234\""));
    }

    #[test]
    fn audit_logger_record_terminate() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_terminate("test-model", 1234, "idle").unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"backend_terminate\""));
        assert!(lines[0].contains("\"reason\":\"idle\""));
    }

    #[test]
    fn audit_logger_record_request() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_request("POST", "/v1/chat/completions", "test-model").unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"request_forwarded\""));
        assert!(lines[0].contains("\"method\":\"POST\""));
    }

    #[test]
    fn audit_logger_record_queued() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_queued(5).unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"request_queued\""));
        assert!(lines[0].contains("\"queue_len\":\"5\""));
    }

    #[test]
    fn audit_logger_record_health_transition() {
        let sink = MemorySink::new();
        let logger = AuditLogger::new(Box::new(sink.clone()));

        logger.record_health_transition("starting", "ready").unwrap();

        assert_eq!(sink.len(), 1);
        let lines = sink.lines();
        assert!(lines[0].contains("\"event\":\"health_transition\""));
        assert!(lines[0].contains("\"from\":\"starting\""));
        assert!(lines[0].contains("\"to\":\"ready\""));
    }

    #[test]
    fn audit_event_constructor() {
        let mut details = BTreeMap::new();
        details.insert("key".to_string(), "value".to_string());
        let event = AuditEvent::new("test_event", details);

        assert_eq!(event.event, "test_event");
        assert!(event.timestamp > 0);
        assert_eq!(event.details.get("key").unwrap(), "value");
    }

    #[test]
    fn audit_event_details_default() {
        let event = AuditEvent::new("test_event", BTreeMap::new());
        assert!(event.details.is_empty());
    }

    #[test]
    fn memory_sink_multiple_entries() {
        let sink = MemorySink::new();
        assert!(sink.is_empty());

        sink.write("line 1").unwrap();
        sink.write("line 2").unwrap();
        sink.write("line 3").unwrap();

        assert!(!sink.is_empty());
        assert_eq!(sink.len(), 3);
    }
}