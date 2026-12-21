//! Request queue for buffering concurrent requests while the backend starts.
//!
//! When the supervisor receives an inference request and the `llama-server`
//! backend is not yet ready (still loading weights, returning HTTP 503), the
//! request is buffered here until the backend becomes healthy. The queue is a
//! pure state machine, fully testable without real I/O.
//!
//! The queue enforces a maximum depth ([`SupervisorConfig::max_queue_depth`])
//! so a flood of requests cannot exhaust memory (REQ-AI-01: "buffer concurrent
//! HTTP requests while polling `/health`").

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Raised when a queue operation fails.
#[derive(Debug, thiserror::Error)]
pub enum QueueError {
    /// The queue is full; the request was rejected.
    #[error("queue is full (max {0} requests)")]
    Full(usize),

    /// The queue is empty.
    #[error("queue is empty")]
    Empty,
}

/// Result of a queue operation.
pub type Result<T> = std::result::Result<T, QueueError>;

/// A buffered request waiting for the backend to become ready.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRequest {
    /// HTTP method, e.g. `POST`.
    pub method: String,
    /// Request path, e.g. `/v1/chat/completions`.
    pub path: String,
    /// Query string without the leading `?`.
    pub query: String,
    /// Headers in the order they appeared.
    pub headers: Vec<(String, String)>,
    /// Request body.
    pub body: Vec<u8>,
}

impl PendingRequest {
    /// Return the `Content-Length` header parsed as a number, if present.
    pub fn content_length(&self) -> Option<u64> {
        self.headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
            .and_then(|(_, value)| value.trim().parse().ok())
    }

    /// Return the `Content-Type` header, if present.
    pub fn content_type(&self) -> Option<&str> {
        self.headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
            .map(|(_, value)| value.as_str())
    }
}

/// Tracks an in-flight request that has been dequeued and is being processed.
///
/// The supervisor uses this to report which requests are currently being
/// forwarded to the backend, and to enforce the idle timeout.
#[derive(Debug, Clone)]
pub struct StartedRequest {
    /// The method of the request.
    pub method: String,
    /// The target of the request.
    pub target: String,
    /// When the request was started.
    pub started: Instant,
}

impl StartedRequest {
    /// Create a new started request.
    pub fn new(method: impl Into<String>, target: impl Into<String>) -> Self {
        Self {
            method: method.into(),
            target: target.into(),
            started: Instant::now(),
        }
    }

    /// How long the request has been in flight.
    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }
}

/// A bounded queue of pending requests.
///
/// The queue enforces a maximum depth so a flood of requests cannot exhaust
/// memory. When the queue is full, new requests are rejected with
/// [`QueueError::Full`].
#[derive(Debug, Clone)]
pub struct RequestQueue {
    pending: VecDeque<PendingRequest>,
    max_depth: usize,
}

impl RequestQueue {
    /// Create a new queue with the given maximum depth.
    pub fn new(max_depth: usize) -> Self {
        Self {
            pending: VecDeque::new(),
            max_depth,
        }
    }

    /// Enqueue a request.
    ///
    /// Returns [`QueueError::Full`] if the queue is at capacity.
    pub fn enqueue(&mut self, request: PendingRequest) -> Result<()> {
        if self.pending.len() >= self.max_depth {
            return Err(QueueError::Full(self.max_depth));
        }
        self.pending.push_back(request);
        Ok(())
    }

    /// Dequeue the next request.
    ///
    /// Returns [`QueueError::Empty`] if the queue is empty.
    pub fn dequeue(&mut self) -> Result<PendingRequest> {
        self.pending
            .pop_front()
            .ok_or(QueueError::Empty)
    }

    /// Peek at the next request without removing it.
    pub fn peek(&self) -> Option<&PendingRequest> {
        self.pending.front()
    }

    /// Return the number of pending requests.
    pub fn len(&self) -> usize {
        self.pending.len()
    }

    /// Return `true` if the queue is empty.
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    /// Return `true` if the queue is at capacity.
    pub fn is_full(&self) -> bool {
        self.pending.len() >= self.max_depth
    }

    /// Return the maximum depth of the queue.
    pub fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// Drain all pending requests into a vector.
    pub fn drain(&mut self) -> Vec<PendingRequest> {
        self.pending.drain(..).collect()
    }

    /// Remove all pending requests.
    pub fn clear(&mut self) {
        self.pending.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_queue_is_empty() {
        let queue = RequestQueue::new(10);
        assert!(queue.is_empty());
        assert_eq!(queue.len(), 0);
        assert!(!queue.is_full());
        assert_eq!(queue.max_depth(), 10);
    }

    #[test]
    fn enqueue_dequeue() {
        let mut queue = RequestQueue::new(10);

        let req1 = PendingRequest {
            method: "POST".to_string(),
            path: "/v1/chat/completions".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"{}".to_vec(),
        };
        let req2 = PendingRequest {
            method: "GET".to_string(),
            path: "/v1/models".to_string(),
            query: String::new(),
            headers: vec![],
            body: vec![],
        };

        queue.enqueue(req1.clone()).unwrap();
        queue.enqueue(req2.clone()).unwrap();
        assert_eq!(queue.len(), 2);

        assert_eq!(queue.dequeue().unwrap(), req1);
        assert_eq!(queue.dequeue().unwrap(), req2);
        assert!(queue.is_empty());
    }

    #[test]
    fn dequeue_empty_queue() {
        let mut queue = RequestQueue::new(10);
        let result = queue.dequeue();
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), QueueError::Empty));
    }

    #[test]
    fn enqueue_rejects_when_full() {
        let mut queue = RequestQueue::new(2);

        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"{}".to_vec(),
        };

        queue.enqueue(req.clone()).unwrap();
        queue.enqueue(req.clone()).unwrap();
        // Queue is now at capacity (2).
        assert!(queue.is_full());
        let result = queue.enqueue(req);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), QueueError::Full(2)));
    }

    #[test]
    fn enqueue_rejects_when_full_at_max_depth() {
        let mut queue = RequestQueue::new(1);

        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"{}".to_vec(),
        };

        queue.enqueue(req.clone()).unwrap();
        // Queue is now at capacity (1).
        assert!(queue.is_full());
        let result = queue.enqueue(req);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), QueueError::Full(1)));
    }

    #[test]
    fn dequeue_calls_are_tracked() {
        let mut queue = RequestQueue::new(10);

        let req1 = PendingRequest {
            method: "POST".to_string(),
            path: "/first".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"first".to_vec(),
        };
        let req2 = PendingRequest {
            method: "GET".to_string(),
            path: "/second".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"second".to_vec(),
        };

        queue.enqueue(req1.clone()).unwrap();
        queue.enqueue(req2.clone()).unwrap();

        let first = queue.dequeue().unwrap();
        assert_eq!(first.path, "/first");
        let second = queue.dequeue().unwrap();
        assert_eq!(second.path, "/second");
    }

    #[test]
    fn peek_does_not_remove() {
        let mut queue = RequestQueue::new(10);

        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"{}".to_vec(),
        };

        queue.enqueue(req.clone()).unwrap();
        assert_eq!(queue.peek().unwrap().path, "/test");
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.dequeue().unwrap(), req);
    }

    #[test]
    fn peek_empty_queue() {
        let queue = RequestQueue::new(10);
        assert!(queue.peek().is_none());
    }

    #[test]
    fn drain_returns_all_requests() {
        let mut queue = RequestQueue::new(10);

        let req1 = PendingRequest {
            method: "POST".to_string(),
            path: "/first".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"1".to_vec(),
        };
        let req2 = PendingRequest {
            method: "POST".to_string(),
            path: "/second".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"2".to_vec(),
        };
        let req3 = PendingRequest {
            method: "POST".to_string(),
            path: "/third".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"3".to_vec(),
        };

        queue.enqueue(req1.clone()).unwrap();
        queue.enqueue(req2.clone()).unwrap();
        queue.enqueue(req3.clone()).unwrap();

        let drained = queue.drain();
        assert_eq!(drained.len(), 3);
        assert!(queue.is_empty());
    }

    #[test]
    fn drain_would_continue_with_capacity_left() {
        let mut queue = RequestQueue::new(10);

        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"{}".to_vec(),
        };

        queue.enqueue(req.clone()).unwrap();
        queue.enqueue(req).unwrap();
        assert_eq!(queue.len(), 2);
        assert!(!queue.is_full());
    }

    #[test]
    fn clear_empties_queue() {
        let mut queue = RequestQueue::new(10);

        let req1 = PendingRequest {
            method: "POST".to_string(),
            path: "/first".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"1".to_vec(),
        };
        let req2 = PendingRequest {
            method: "POST".to_string(),
            path: "/second".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"2".to_vec(),
        };

        queue.enqueue(req1.clone()).unwrap();
        queue.enqueue(req2.clone()).unwrap();
        assert_eq!(queue.len(), 2);

        queue.clear();
        assert!(queue.is_empty());
    }

    #[test]
    fn clear_does_nothing_when_empty() {
        let mut queue = RequestQueue::new(10);
        queue.clear();
        assert!(queue.is_empty());
    }

    #[test]
    fn maximum_capacity_one() {
        let mut queue = RequestQueue::new(1);

        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers: vec![],
            body: b"{}".to_vec(),
        };

        queue.enqueue(req.clone()).unwrap();
        assert!(queue.is_full());
        assert!(queue.enqueue(req).is_err());
    }

    #[test]
    fn large_queue() {
        let mut queue = RequestQueue::new(1000);

        for i in 0..1000 {
            let req = PendingRequest {
                method: "POST".to_string(),
                path: format!("/test/{i}"),
                query: String::new(),
                headers: vec![],
                body: format!("{i}").into_bytes(),
            };
            queue.enqueue(req).unwrap();
        }

        assert!(queue.is_full());
    }

    #[test]
    fn enqueue_dequeue_order_is_fifo() {
        let mut queue = RequestQueue::new(10);

        // Enqueue a sequence of requests.
        for i in 0..5 {
            let req = PendingRequest {
                method: "POST".to_string(),
                path: format!("/test/{i}"),
                query: String::new(),
                headers: vec![],
                body: format!("{i}").into_bytes(),
            };
            queue.enqueue(req).unwrap();
        }

        // Dequeue them in order.
        for i in 0..5 {
            let req = queue.dequeue().unwrap();
            assert_eq!(req.path, format!("/test/{i}"));
        }
    }

    #[test]
    fn pending_request_content_length_defaults_to_zero() {
        let req = PendingRequest {
            method: "GET".to_string(),
            path: "/hello".to_string(),
            query: String::new(),
            headers: vec![],
            body: vec![],
        };
        assert_eq!(req.content_length().unwrap_or(0), 0);
    }

    #[test]
    fn pending_request_content_length_defaults_to_error() {
        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers: vec![],
            body: vec![],
        };
        // content_length() returns None when header is missing.
        assert!(req.content_length().is_none());
    }

    #[test]
    fn pending_request_content_length_works() {
        let mut headers = Vec::new();
        headers.push(("content-length".to_string(), "42".to_string()));
        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers,
            body: vec![],
        };
        assert_eq!(req.content_length(), Some(42));
    }

    #[test]
    fn pending_request_content_length_is_case_insensitive() {
        let mut headers = Vec::new();
        headers.push(("Content-Length".to_string(), "100".to_string()));
        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers,
            body: vec![],
        };
        // The getter should still find it.
        assert_eq!(req.content_length(), Some(100));
    }

    #[test]
    fn pending_request_content_length_allows_malformed() {
        let mut headers = Vec::new();
        headers.push(("content-length".to_string(), "not-a-number".to_string()));
        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers,
            body: vec![],
        };
        // Malformed value returns None, not an error.
        assert_eq!(req.content_length(), None);
    }

    #[test]
    fn pending_request_content_type() {
        let mut headers = Vec::new();
        headers.push(("content-type".to_string(), "application/json".to_string()));
        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers,
            body: vec![],
        };
        assert_eq!(req.content_type(), Some("application/json"));
    }

    #[test]
    fn pending_request_content_type_allows_missing() {
        let req = PendingRequest {
            method: "GET".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers: vec![],
            body: vec![],
        };
        assert!(req.content_type().is_none());
    }

    #[test]
    fn pending_request_content_type_is_case_insensitive() {
        let mut headers = Vec::new();
        headers.push(("Content-Type".to_string(), "application/json".to_string()));
        let req = PendingRequest {
            method: "POST".to_string(),
            path: "/test".to_string(),
            query: String::new(),
            headers,
            body: vec![],
        };
        assert_eq!(req.content_type(), Some("application/json"));
    }
}