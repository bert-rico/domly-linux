//! `llama-server` lifecycle management.
//!
//! The supervisor lazily spawns `llama-server` on the first inference request,
//! polls its `/health` endpoint until the startup HTTP 503 clears, and
//! terminates it after a configurable idle timeout (default 5 minutes). The
//! process runs inside the `ai-inference.slice` cgroup (ADR-001 four-plane
//! model) so OOM and resource accounting are isolated from the desktop session.
//!
//! The I/O (spawning, health polling, termination) is isolated behind the
//! [`ProcessRunner`] trait so the lifecycle logic can be verified without a
//! real `llama-server` binary.

use std::time::{Duration, Instant};

use crate::config::SupervisorConfig;

/// Raised when a lifecycle operation fails.
#[derive(Debug, thiserror::Error)]
pub enum LifecycleError {
    /// The backend process failed to spawn.
    #[error("failed to spawn {program}: {reason}")]
    Spawn { program: String, reason: String },

    /// The backend process was already running.
    #[error("backend already running (pid {pid})")]
    AlreadyRunning { pid: i32 },

    /// The backend process was not running.
    #[error("backend is not running")]
    NotRunning,

    /// The backend reported an unhealthy state.
    #[error("backend reported unhealthy")]
    Unhealthy,

    /// A health check timed out.
    #[error("health check timed out after {0}s")]
    Timeout(u64),

    /// The backend process could not be terminated.
    #[error("failed to terminate backend: {0}")]
    Terminate(String),

    /// The backend exited with an error.
    #[error("backend exited with status {0}")]
    Exited(i32),

    /// An I/O operation failed.
    #[error("io error: {0}")]
    Io(String),
}

/// Result of a lifecycle operation.
pub type Result<T> = std::result::Result<T, LifecycleError>;

/// The state of the backend process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackendState {
    /// No backend process is running.
    #[default]
    Unloaded,
    /// The backend is starting up (loading weights).
    Starting,
    /// The backend is running and ready to accept requests.
    Ready,
    /// The backend is being terminated.
    Unloading,
}

impl BackendState {
    /// Return a human-readable description of the state.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Unloaded => "unloaded",
            Self::Starting => "starting",
            Self::Ready => "ready",
            Self::Unloading => "unloading",
        }
    }
}

/// Abstraction over process spawning and health checking.
///
/// The trait is object-safe so the supervisor can hold a
/// `Box<dyn ProcessRunner>`.
pub trait ProcessRunner: Send + Sync {
    /// Spawn a process and return its PID.
    fn spawn(&self, program: &str, args: &[String]) -> Result<i32>;

    /// Check whether a process with the given PID is running.
    fn is_running(&self, pid: i32) -> bool;

    /// Terminate a process with the given PID.
    fn terminate(&self, pid: i32) -> Result<()>;

    /// Perform an HTTP health check against the given URL.
    ///
    /// Returns `true` if the server responds with 200, `false` otherwise.
    fn health_check(&self, url: &str) -> bool;
}

/// Production [`ProcessRunner`] backed by `std::process::Command`.
pub struct SystemProcessRunner;

impl ProcessRunner for SystemProcessRunner {
    fn spawn(&self, program: &str, args: &[String]) -> Result<i32> {
        let mut command = std::process::Command::new(program);
        command.args(args);
        command.stdin(std::process::Stdio::null());
        command.stdout(std::process::Stdio::null());
        command.stderr(std::process::Stdio::null());

        let child = command
            .spawn()
            .map_err(|source| LifecycleError::Spawn {
                program: program.to_string(),
                reason: source.to_string(),
            })?;

        Ok(child.id() as i32)
    }

    fn is_running(&self, pid: i32) -> bool {
        // On Linux, a process is running if it exists in /proc.
        std::path::Path::new(&format!("/proc/{pid}")).exists()
    }

    fn terminate(&self, pid: i32) -> Result<()> {
        // Send SIGTERM for graceful shutdown.
        let status = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status()
            .map_err(|source| LifecycleError::Terminate(source.to_string()))?;

        if !status.success() {
            return Err(LifecycleError::Terminate("kill returned non-zero".to_string()));
        }

        Ok(())
    }

    fn health_check(&self, url: &str) -> bool {
        // Use a simple HTTP GET to check health.
        let output = std::process::Command::new("curl")
            .args(["-s", "-o", "/dev/null", "-w", "%{http_code}", url])
            .output();

        match output {
            Ok(output) => {
                let status = String::from_utf8_lossy(&output.stdout);
                status.trim() == "200"
            }
            Err(_) => false,
        }
    }
}

/// Manages the `llama-server` backend process.
///
/// The manager tracks the backend's state and PID, enforces the idle timeout,
/// and provides health checking. All I/O is isolated behind the [`ProcessRunner`]
/// trait so the logic can be tested without a real backend.
pub struct BackendManager {
    runner: Box<dyn ProcessRunner>,
    config: SupervisorConfig,
    state: BackendState,
    pid: Option<i32>,
    last_activity: Option<Instant>,
}

impl BackendManager {
    /// Create a new manager with the given runner and config.
    pub fn new(runner: Box<dyn ProcessRunner>, config: SupervisorConfig) -> Self {
        Self {
            runner,
            config,
            state: BackendState::Unloaded,
            pid: None,
            last_activity: None,
        }
    }

    /// Spawn the backend process.
    ///
    /// Returns the PID of the spawned process, or an error if the process
    /// could not be spawned or is already running.
    pub fn spawn(&mut self) -> Result<i32> {
        if self.state == BackendState::Ready {
            return Err(LifecycleError::AlreadyRunning {
                pid: self.pid.unwrap_or(-1),
            });
        }

        let (program, args) = build_spawn_command(&self.config);

        let pid = self.runner.spawn(&program, &args)?;

        self.state = BackendState::Starting;
        self.pid = Some(pid);
        self.last_activity = Some(Instant::now());

        Ok(pid)
    }

    /// Check whether the backend is currently running.
    pub fn is_running(&mut self) -> bool {
        if let Some(pid) = self.pid {
            if self.runner.is_running(pid) {
                // If we thought it was starting but it's still running, update state.
                if self.state == BackendState::Starting {
                    self.state = BackendState::Ready;
                }
                true
            } else {
                // Process died; reset state.
                self.state = BackendState::Unloaded;
                self.pid = None;
                false
            }
        } else {
            false
        }
    }

    /// Ensure the backend is running; spawn it if necessary.
    ///
    /// Returns the PID of the running process.
    pub fn ensure_running(&mut self) -> Result<i32> {
        if !self.is_running() {
            self.spawn()?;
        }
        Ok(self.pid.unwrap_or(-1))
    }

    /// Terminate the backend process.
    ///
    /// Returns `true` if the process was terminated, `false` if it was
    /// already not running.
    pub fn terminate(&mut self) -> Result<bool> {
        if let Some(pid) = self.pid {
            self.state = BackendState::Unloading;
            self.runner.terminate(pid)?;
            self.state = BackendState::Unloaded;
            self.pid = None;
            self.last_activity = None;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Parse a `llama-server` health response body.
    ///
    /// Returns `true` if the body indicates the backend is ready. The
    /// llama-server health endpoint returns a JSON object with a `status`
    /// field; we accept `ok`/`ready` and reject explicit error states.
    pub fn health_body_ready(&self, body: &str) -> bool {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(body) {
            if let Some(status) = value.get("status").and_then(|v| v.as_str()) {
                return status == "ok" || status == "ready";
            }
        }
        // Fallback: if the body is non-empty and doesn't indicate an error,
        // assume ready.
        !body.is_empty() && !body.contains("error") && !body.contains("failed")
    }

    /// Report the current state of the backend.
    pub fn state(&self) -> BackendState {
        self.state
    }

    /// Report the PID of the running backend, if any.
    pub fn pid(&self) -> Option<i32> {
        self.pid
    }

    /// Report whether the backend is ready to accept requests.
    pub fn is_ready(&self) -> bool {
        self.state == BackendState::Ready
    }

    /// Update the last-activity timestamp.
    pub fn record_activity(&mut self) {
        self.last_activity = Some(Instant::now());
    }

    /// Check whether the backend has been idle for longer than the given
    /// timeout.
    ///
    /// Returns `true` if no activity has been recorded for at least `timeout`.
    pub fn is_idle(&self, timeout: Duration) -> bool {
        match self.last_activity {
            Some(last) => last.elapsed() >= timeout,
            None => true,
        }
    }

    /// The base URL for the backend's health endpoint.
    pub fn health_url(&self) -> String {
        format!("http://{}:{}/health", self.config.bind_address, self.config.backend_port)
    }
}

/// Build the command line for spawning `llama-server`.
///
/// The first element is the binary, the rest are arguments.
fn build_spawn_command(config: &SupervisorConfig) -> (String, Vec<String>) {
    let mut args = vec![
        "-m".to_string(),
        model_path(&config.model_dir, &config.model),
        "--host".to_string(),
        "127.0.0.1".to_string(),
        "--port".to_string(),
        config.backend_port.to_string(),
    ];

    // CPU threads: use all available cores for inference.
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    args.push("--threads".to_string());
    args.push(threads.to_string());

    (config.llama_server_bin.to_string_lossy().to_string(), args)
}

/// Resolve the model path from a filename.
///
/// The model name may be a path or a filename. If it is a filename, the
/// function resolves it relative to the model directory.
fn model_path(model_dir: &std::path::Path, model: &str) -> String {
    let path = std::path::Path::new(model);
    if path.is_absolute() {
        return model.to_string();
    }

    // Check if the model exists in the cache directory.
    let cache_dir = model_dir.join("cache");
    if cache_dir.exists() {
        let model_path = cache_dir.join(model);
        if model_path.exists() {
            return model_path.to_string_lossy().to_string();
        }
    }

    // Resolve the model relative to the model directory.
    let filename = std::path::Path::new(model)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| model.to_string());
    model_dir.join(filename).to_string_lossy().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mocks::MockProcessRunner;

    #[test]
    fn default_config() {
        let config = SupervisorConfig::default();
        assert_eq!(config.backend_port, 8081);
    }

    #[test]
    fn backend_state_defaults_to_unloaded() {
        let state = BackendState::default();
        assert_eq!(state, BackendState::Unloaded);
    }

    #[test]
    fn backend_state_as_str() {
        assert_eq!(BackendState::Unloaded.as_str(), "unloaded");
        assert_eq!(BackendState::Starting.as_str(), "starting");
        assert_eq!(BackendState::Ready.as_str(), "ready");
        assert_eq!(BackendState::Unloading.as_str(), "unloading");
    }

    #[test]
    fn health_body_ready_parses_status() {
        let manager = BackendManager::new(
            Box::new(MockProcessRunner::new()),
            SupervisorConfig::default(),
        );

        assert!(manager.health_body_ready(r#"{"status":"ok"}"#));
        assert!(manager.health_body_ready(r#"{"status":"ready"}"#));
        assert!(!manager.health_body_ready(r#"{"status":"loading"}"#));
        assert!(!manager.health_body_ready(""));
    }

    #[test]
    fn is_running_with_pid() {
        let mut runner = MockProcessRunner::new();
        runner.set_running(true);

        let mut manager = BackendManager::new(Box::new(runner), SupervisorConfig::default());
        let pid = manager.spawn().unwrap();

        assert!(manager.is_running());
        assert_eq!(manager.pid(), Some(pid));
    }

    #[test]
    fn terminate_kills_running_pid() {
        let mut runner = MockProcessRunner::new();
        runner.set_running(true);

        let mut manager = BackendManager::new(Box::new(runner), SupervisorConfig::default());
        let _pid = manager.spawn().unwrap();
        assert!(manager.pid().is_some());

        let result = manager.terminate();
        assert!(result.is_ok());
        assert!(manager.pid().is_none());
        assert!(manager.state() == BackendState::Unloaded);
    }

    #[test]
    fn terminate_when_not_running() {
        let runner = MockProcessRunner::new();
        let mut manager = BackendManager::new(Box::new(runner), SupervisorConfig::default());
        let result = manager.terminate();
        assert!(result.is_ok());
        assert!(manager.pid().is_none());
    }

    #[test]
    fn is_idle_when_no_activity() {
        let manager = BackendManager::new(
            Box::new(MockProcessRunner::new()),
            SupervisorConfig::default(),
        );
        // With no last_activity, is_idle should return true immediately.
        assert!(manager.is_idle(Duration::from_secs(300)));
    }

    #[test]
    fn is_idle_with_recent_activity() {
        let mut manager = BackendManager::new(
            Box::new(MockProcessRunner::new()),
            SupervisorConfig::default(),
        );
        manager.record_activity();
        // With recent activity, is_idle should return false.
        assert!(!manager.is_idle(Duration::from_secs(300)));
    }

    #[test]
    fn ensure_running_spawns_when_not_running() {
        let mut runner = MockProcessRunner::new();
        runner.set_running(false);

        let mut manager = BackendManager::new(Box::new(runner), SupervisorConfig::default());
        assert!(!manager.is_running());
        let _pid = manager.ensure_running();
        assert!(manager.is_running());
    }

    #[test]
    fn health_url_uses_backend_port() {
        let mut config = SupervisorConfig::default();
        config.backend_port = 9999;
        let manager = BackendManager::new(Box::new(MockProcessRunner::new()), config);
        assert_eq!(manager.health_url(), "http://127.0.0.1:9999/health");
    }

    #[test]
    fn build_spawn_command_includes_model_and_port() {
        let mut config = SupervisorConfig::default();
        config.model_dir = "/models".into();
        config.backend_port = 8081;
        config.model = "test-model".to_string();

        let (program, args) = build_spawn_command(&config);
        assert_eq!(program, "/usr/bin/llama-server");
        assert!(args.contains(&"-m".to_string()));
        assert!(args.contains(&"/models/test-model".to_string()));
        assert!(args.contains(&"--port".to_string()));
        assert!(args.contains(&"8081".to_string()));
    }

    #[test]
    fn model_path_resolves_relative() {
        let path = model_path(std::path::Path::new("/models"), "test-model.gguf");
        assert_eq!(path, "/models/test-model.gguf");
    }

    #[test]
    fn model_path_absolute_passthrough() {
        let path = model_path(std::path::Path::new("/models"), "/absolute/path.gguf");
        assert_eq!(path, "/absolute/path.gguf");
    }
}