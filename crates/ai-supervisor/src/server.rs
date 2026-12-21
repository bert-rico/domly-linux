//! HTTP and Unix socket server for the OpenAI-compatible inference API.
//!
//! The supervisor binds `127.0.0.1:11434` (OpenAI-compatible `/v1` endpoints)
//! and `/run/user/$UID/domly-ai.sock` (local control plane). It lazily spawns
//! `llama-server` on the first inference request, buffers concurrent requests
//! while the backend starts, and terminates the backend after a configurable
//! idle timeout.
//!
//! The server is intentionally built on `std::net` with a small thread-per-
//! connection model (no async runtime) to keep the idle RSS under the <8 MB
//! target (REQ-AI-01).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::net::UnixListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::api::{ChatCompletionRequest, ModelInfo};
use crate::audit::{AuditLogger, StdoutSink};
use crate::config::SupervisorConfig;
use crate::http::{read_request, read_response, write_response, HttpResponse};
use crate::lifecycle::{BackendManager, SystemProcessRunner};
use crate::queue::RequestQueue;

/// Raised when a server operation fails.
#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    /// The socket address or path could not be bound or used.
    #[error("failed to bind socket {addr}: {source}")]
    Bind {
        /// The address that failed to bind.
        addr: String,
        /// The underlying OS error.
        #[source]
        source: std::io::Error,
    },

    /// A request line could not be parsed.
    #[error("failed to parse request: {0}")]
    Parse(String),

    /// The request body was not valid JSON.
    #[error("failed to parse JSON: {0}")]
    Json(String),

    /// An I/O operation failed.
    #[error("io error: {0}")]
    Io(String),

    /// The backend `llama-server` failed to start.
    #[error("failed to start backend: {0}")]
    Backend(String),

    /// The backend returned an invalid response.
    #[error("invalid backend response: '{0}'")]
    InvalidResponse(String),

    /// The backend request failed.
    #[error("backend error: {0}")]
    BackendRequest(String),

    /// The queue is full.
    #[error("queue full")]
    QueueFull,

    /// The server is shutting down.
    #[error("server is shutting down")]
    Shutdown,

    /// An HTTP error occurred.
    #[error("http error: {0}")]
    Http(#[from] crate::http::HttpError),

    /// An unexpected error occurred.
    #[error("unexpected error: {0}")]
    Other(String),
}

/// Result of a server operation.
pub type Result<T> = std::result::Result<T, ServerError>;

/// Tracks the state of the backend.
#[derive(Debug, Clone, Default)]
struct BackendStatus {
    /// The model currently loaded.
    model: Option<String>,
}

/// Shared state across handler threads.
#[derive(Clone)]
struct SharedState {
    /// The backend manager.
    backend: Arc<Mutex<BackendManager>>,
    /// The request queue.
    queue: Arc<Mutex<RequestQueue>>,
    /// The audit logger.
    audit: Arc<AuditLogger>,
    /// The config.
    config: Arc<SupervisorConfig>,
    /// The backend status.
    status: Arc<Mutex<BackendStatus>>,
}

/// The main inference server.
///
/// Binds the TCP and Unix sockets, lazily spawns the backend, and routes
/// requests to it.
pub struct Server {
    config: SupervisorConfig,
    state: SharedState,
}

impl Server {
    /// Create a new server from a config.
    pub fn new(config: SupervisorConfig) -> Self {
        let state = SharedState {
            backend: Arc::new(Mutex::new(BackendManager::new(Box::new(SystemProcessRunner), config.clone()))),
            queue: Arc::new(Mutex::new(RequestQueue::new(config.max_queue_depth))),
            audit: Arc::new(AuditLogger::new(Box::new(StdoutSink))),
            config: Arc::new(config.clone()),
            status: Arc::new(Mutex::new(BackendStatus::default())),
        };

        Self { config, state }
    }

    /// Run the server event loop.
    ///
    /// Binds the TCP and Unix sockets, then accepts connections and routes
    /// them to the backend.
    pub fn run(&mut self) -> Result<()> {
        // Bind the TCP listener.
        let addr = format!("{}:{}", self.config.bind_address, self.config.bind_port);
        let tcp_listener = TcpListener::bind(&addr)
            .map_err(|source| ServerError::Bind {
                addr: addr.clone(),
                source,
            })?;

        // Bind the Unix socket.
        let socket_path = self.config.socket_path.clone();
        if let Some(parent) = socket_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::remove_file(&socket_path);
        let unix_listener = UnixListener::bind(&socket_path)
            .map_err(|source| ServerError::Bind {
                addr: socket_path.display().to_string(),
                source,
            })?;

        // Start the idle timer thread.
        let idle_timeout = self.config.idle_timeout;
        let backend = self.state.backend.clone();
        std::thread::spawn(move || {
            Self::idle_timer_loop(backend, idle_timeout);
        });

        // Spawn the Unix accept thread.
        let unix_state = self.state.clone();
        std::thread::spawn(move || {
            for stream in unix_listener.incoming() {
                match stream {
                    Ok(stream) => {
                        let state = unix_state.clone();
                        std::thread::spawn(move || {
                            if let Err(e) = Self::handle_connection(stream, state) {
                                eprintln!("unix connection error: {e}");
                            }
                        });
                    }
                    Err(e) => {
                        eprintln!("unix accept error: {e}");
                    }
                }
            }
        });

        // Accept loop.
        for stream in tcp_listener.incoming() {
            match stream {
                Ok(stream) => {
                    let state = self.state.clone();
                    std::thread::spawn(move || {
                        if let Err(e) = Self::handle_connection(stream, state) {
                            eprintln!("connection error: {e}");
                        }
                    });
                }
                Err(e) => {
                    eprintln!("TCP accept error: {e}");
                }
            }
        }

        Ok(())
    }

    /// Handle a single connection (TCP or Unix).
    fn handle_connection<S: Read + Write>(mut stream: S, state: SharedState) -> Result<()> {
        let request = read_request(&mut stream)?;

        // Route the request.
        let response = Self::route_request(&request, &state)?;

        write_response(&mut stream, &response)?;
        Ok(())
    }

    /// Route an HTTP request to the appropriate handler.
    fn route_request(request: &crate::http::HttpRequest, state: &SharedState) -> Result<HttpResponse> {
        let path = request.path.trim_start_matches('/');

        match (request.method.as_str(), path) {
            ("GET", "health") | ("GET", "health/") => {
                let body = Self::health_response(state)?;
                Ok(HttpResponse {
                    status: 200,
                    version: "HTTP/1.1".to_string(),
                    headers: vec![
                        ("content-type".to_string(), "application/json".to_string()),
                        ("content-length".to_string(), body.len().to_string()),
                    ],
                    body: body.into_bytes(),
                })
            }
            ("GET", "v1/models") => {
                let body = Self::models_response(state)?;
                Ok(HttpResponse {
                    status: 200,
                    version: "HTTP/1.1".to_string(),
                    headers: vec![
                        ("content-type".to_string(), "application/json".to_string()),
                        ("content-length".to_string(), body.len().to_string()),
                    ],
                    body: body.into_bytes(),
                })
            }
            ("POST", "v1/chat/completions") => Self::handle_chat_request(request, state),
            ("POST", "v1/completions") => Self::handle_completion_request(request, state),
            _ => Ok(HttpResponse {
                status: 404,
                version: "HTTP/1.1".to_string(),
                headers: vec![
                    ("content-type".to_string(), "application/json".to_string()),
                    ("content-length".to_string(), "0".to_string()),
                ],
                body: Vec::new(),
            }),
        }
    }

    /// Handle a chat completion request.
    fn handle_chat_request(request: &crate::http::HttpRequest, state: &SharedState) -> Result<HttpResponse> {
        // Parse the request body.
        let chat_request: ChatCompletionRequest = serde_json::from_slice(&request.body)
            .map_err(|e| ServerError::Json(e.to_string()))?;

        // Record the request in the audit log.
        let _ = state.audit.record_request(&request.method, &request.path, &chat_request.model);

        // Ensure the backend is running.
        Self::ensure_backend(state)?;

        // Forward the request to the backend.
        Self::forward_to_backend(state, &chat_request)
    }

    /// Handle a text completion request.
    fn handle_completion_request(request: &crate::http::HttpRequest, state: &SharedState) -> Result<HttpResponse> {
        // For now, redirect to chat completions (Ollama compatibility).
        Self::handle_chat_request(request, state)
    }

    /// Ensure the backend is running, spawning it if necessary.
    fn ensure_backend(state: &SharedState) -> Result<()> {
        let mut backend = state.backend.lock().map_err(|_| ServerError::Other("backend lock poisoned".to_string()))?;

        if !backend.is_running() {
            // Spawn the backend.
            backend
                .spawn()
                .map_err(|e| ServerError::Backend(e.to_string()))?;

            // Wait for the backend to become healthy.
            let startup_timeout = state.config.startup_timeout;
            let start = Instant::now();

            while start.elapsed() < startup_timeout {
                if backend.is_ready() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }

            if !backend.is_ready() {
                return Err(ServerError::Backend("backend failed to become ready".to_string()));
            }
        }

        Ok(())
    }

    /// Forward a request to the backend and relay the response.
    fn forward_to_backend(state: &SharedState, request: &ChatCompletionRequest) -> Result<HttpResponse> {
        let backend_addr = format!("{}:{}", state.config.bind_address, state.config.backend_port);
        let mut stream = TcpStream::connect(&backend_addr)
            .map_err(|e| ServerError::Backend(e.to_string()))?;

        // Build the request to the backend.
        let body = serde_json::to_string(request)
            .map_err(|e| ServerError::Json(e.to_string()))?;

        let raw = format!(
            "POST /v1/chat/completions HTTP/1.1\r\nHost: {backend_addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );

        stream
            .write_all(raw.as_bytes())
            .map_err(|e| ServerError::Backend(e.to_string()))?;

        // Read the response from the backend.
        let response = read_response(&mut stream)
            .map_err(|e| ServerError::Backend(e.to_string()))?;

        Ok(response)
    }

    /// Build the health response.
    fn health_response(state: &SharedState) -> Result<String> {
        let mut backend = state
            .backend
            .lock()
            .map_err(|_| ServerError::Other("backend lock poisoned".to_string()))?;
        let status = state
            .status
            .lock()
            .map_err(|_| ServerError::Other("status lock poisoned".to_string()))?;

        let body = serde_json::json!({
            "status": "ok",
            "backend_running": backend.is_running(),
            "loaded_model": status.model,
            "queued_requests": state.queue.lock().map_err(|_| ServerError::Other("queue lock poisoned".to_string()))?.len(),
        });

        Ok(body.to_string())
    }

    /// Build the models response.
    fn models_response(state: &SharedState) -> Result<String> {
        let model_dir = state.config.model_dir.to_string_lossy().to_string();
        let models = list_installed_models(&model_dir)?;

        let body = serde_json::json!({
            "object": "list",
            "data": models,
        });

        Ok(body.to_string())
    }

    /// The idle timer loop that terminates the backend after inactivity.
    fn idle_timer_loop(backend: Arc<Mutex<BackendManager>>, timeout: Duration) {
        loop {
            std::thread::sleep(timeout);

            if let Ok(mut backend) = backend.lock() {
                if backend.is_running() && backend.is_idle(timeout) {
                    let _ = backend.terminate();
                }
            }
        }
    }
}

/// List installed models from the model directory.
///
/// A missing or unreadable model directory is treated as "no models installed"
/// rather than an error, so the API can return an empty list.
fn list_installed_models(model_dir: &str) -> Result<Vec<ModelInfo>> {
    let entries = match std::fs::read_dir(model_dir) {
        Ok(entries) => entries,
        Err(_) => return Ok(Vec::new()),
    };

    let mut models = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| ServerError::Io(e.to_string()))?;
        let path = entry.path();

        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("gguf") {
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_string();

            let quant = crate::api::extract_quant_from_filename(&name);
            let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);

            models.push(ModelInfo {
                name,
                quant,
                size_bytes,
                path: path.to_string_lossy().to_string(),
            });
        }
    }

    // Sort by name for deterministic output.
    models.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(models)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::MemorySink;

    #[test]
    fn test_extract_quant_from_filename() {
        assert_eq!(crate::api::extract_quant_from_filename("llama-3-8b-q4_k_m"), "Q4_K_M");
        assert_eq!(crate::api::extract_quant_from_filename("llama-3-70b-q5_k_s"), "Q5_K_S");
        assert_eq!(crate::api::extract_quant_from_filename("llama-3-8b"), "unknown");
    }

    #[test]
    fn test_server_new() {
        let config = SupervisorConfig::default();
        let server = Server::new(config);
        assert_eq!(server.config.bind_port, 11434);
    }

    #[test]
    fn test_route_request_unknown() {
        let config = SupervisorConfig::default();
        let state = SharedState {
            backend: Arc::new(Mutex::new(BackendManager::new(Box::new(SystemProcessRunner), config.clone()))),
            queue: Arc::new(Mutex::new(RequestQueue::new(config.max_queue_depth))),
            audit: Arc::new(AuditLogger::new(Box::new(MemorySink::new()))),
            config: Arc::new(config.clone()),
            status: Arc::new(Mutex::new(BackendStatus::default())),
        };

        let request = crate::http::HttpRequest {
            method: "GET".to_string(),
            path: "/unknown".to_string(),
            query: String::new(),
            version: "HTTP/1.1".to_string(),
            headers: vec![],
            body: vec![],
        };

        let response = Server::route_request(&request, &state).unwrap();
        assert_eq!(response.status, 404);
    }

    #[test]
    fn test_health_response() {
        let config = SupervisorConfig::default();
        let state = SharedState {
            backend: Arc::new(Mutex::new(BackendManager::new(Box::new(SystemProcessRunner), config.clone()))),
            queue: Arc::new(Mutex::new(RequestQueue::new(config.max_queue_depth))),
            audit: Arc::new(AuditLogger::new(Box::new(MemorySink::new()))),
            config: Arc::new(config.clone()),
            status: Arc::new(Mutex::new(BackendStatus::default())),
        };

        let response = Server::health_response(&state).unwrap();
        assert!(response.contains("ok"));
    }

    #[test]
    fn test_models_response() {
        let config = SupervisorConfig::default();
        let state = SharedState {
            backend: Arc::new(Mutex::new(BackendManager::new(Box::new(SystemProcessRunner), config.clone()))),
            queue: Arc::new(Mutex::new(RequestQueue::new(config.max_queue_depth))),
            audit: Arc::new(AuditLogger::new(Box::new(MemorySink::new()))),
            config: Arc::new(config.clone()),
            status: Arc::new(Mutex::new(BackendStatus::default())),
        };

        let response = Server::models_response(&state).unwrap();
        assert!(response.contains("list"));
    }
}