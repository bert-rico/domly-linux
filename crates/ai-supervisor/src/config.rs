//! Supervisor configuration.
//!
//! [`SupervisorConfig`] captures every knob the inference proxy needs: the
//! loopback bind address, the Unix control socket, the idle-unload timeout,
//! the model directory, the path to the `llama-server` binary, and the
//! internal port the backend listens on. Defaults follow the DomlyOS
//! conventions (REQ-AI-01): loopback-only bind, 5-minute idle timeout, and a
//! per-user runtime socket.
//!
//! The config is intentionally a plain data structure with a [`Default`] impl
//! and an [`SupervisorConfig::from_env`] resolver, so it can be constructed
//! in tests without touching the environment or the filesystem.

use std::path::PathBuf;
use std::time::Duration;

/// Default TCP port for the OpenAI-compatible API (REQ-AI-01).
pub const DEFAULT_BIND_PORT: u16 = 11434;

/// Default loopback bind address. The supervisor never binds a non-loopback
/// interface: local inference has no external egress path (AGENTS.md §4.1).
pub const DEFAULT_BIND_ADDRESS: &str = "127.0.0.1";

/// Default internal port the `llama-server` backend listens on.
pub const DEFAULT_BACKEND_PORT: u16 = 8081;

/// Default idle timeout before an unloaded `llama-server` is terminated
/// (REQ-AI-01: "configurable idle timeout (default: 5 minutes)").
pub const DEFAULT_IDLE_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// Default maximum number of queued requests while the backend is starting.
pub const DEFAULT_MAX_QUEUE_DEPTH: usize = 64;

/// Default startup timeout for `llama-server` weight loading.
pub const DEFAULT_STARTUP_TIMEOUT: Duration = Duration::from_secs(120);

/// Default directory holding GGUF models.
pub const DEFAULT_MODEL_DIR: &str = "/var/lib/domly-ai/models";

/// Default path to the `llama-server` binary.
pub const DEFAULT_LLAMA_SERVER_BIN: &str = "/usr/bin/llama-server";

/// Default cgroup slice in which `llama-server` runs (ADR-001 four-plane
/// model: the AI inference plane).
pub const DEFAULT_SLICE: &str = "ai-inference.slice";

/// Runtime configuration for the ai-supervisor inference proxy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupervisorConfig {
    /// Loopback address the OpenAI-compatible HTTP API binds to.
    pub bind_address: String,
    /// TCP port the OpenAI-compatible HTTP API binds to.
    pub bind_port: u16,
    /// Path of the Unix domain socket used for local control-plane calls.
    pub socket_path: PathBuf,
    /// How long an idle `llama-server` is kept alive before termination.
    pub idle_timeout: Duration,
    /// Directory containing GGUF models.
    pub model_dir: PathBuf,
    /// Path to the `llama-server` binary.
    pub llama_server_bin: PathBuf,
    /// cgroup slice in which `llama-server` runs.
    pub slice: String,
    /// Maximum number of queued requests while the backend is starting.
    pub max_queue_depth: usize,
    /// How long to wait for `llama-server` to become healthy before giving up.
    pub startup_timeout: Duration,
    /// Internal port the `llama-server` backend listens on.
    pub backend_port: u16,
    /// Default model file to load (relative to [`Self::model_dir`] or absolute).
    ///
    /// When empty, the supervisor resolves the first `.gguf` file in the
    /// model directory.
    pub model: String,
}

impl Default for SupervisorConfig {
    fn default() -> Self {
        Self {
            bind_address: DEFAULT_BIND_ADDRESS.to_string(),
            bind_port: DEFAULT_BIND_PORT,
            socket_path: default_socket_path(),
            idle_timeout: DEFAULT_IDLE_TIMEOUT,
            model_dir: PathBuf::from(DEFAULT_MODEL_DIR),
            llama_server_bin: PathBuf::from(DEFAULT_LLAMA_SERVER_BIN),
            slice: DEFAULT_SLICE.to_string(),
            max_queue_depth: DEFAULT_MAX_QUEUE_DEPTH,
            startup_timeout: DEFAULT_STARTUP_TIMEOUT,
            backend_port: DEFAULT_BACKEND_PORT,
            model: String::new(),
        }
    }
}

impl SupervisorConfig {
    /// Resolve a config from the process environment, falling back to
    /// [`Default`] for any unset variable.
    ///
    /// Recognised variables (all optional):
    /// - `DOMLY_AI_BIND_ADDRESS`
    /// - `DOMLY_AI_BIND_PORT`
    /// - `DOMLY_AI_SOCKET`
    /// - `DOMLY_AI_IDLE_TIMEOUT` (seconds)
    /// - `DOMLY_AI_MODEL_DIR`
    /// - `DOMLY_AI_LLAMA_SERVER`
    /// - `DOMLY_AI_SLICE`
    /// - `DOMLY_AI_MAX_QUEUE_DEPTH`
    /// - `DOMLY_AI_STARTUP_TIMEOUT` (seconds)
    /// - `DOMLY_AI_BACKEND_PORT`
    pub fn from_env() -> Self {
        let mut config = Self::default();

        if let Ok(value) = std::env::var("DOMLY_AI_BIND_ADDRESS") {
            if !value.is_empty() {
                config.bind_address = value;
            }
        }
        if let Ok(value) = std::env::var("DOMLY_AI_BIND_PORT") {
            if let Ok(port) = value.parse::<u16>() {
                config.bind_port = port;
            }
        }
        if let Ok(value) = std::env::var("DOMLY_AI_SOCKET") {
            if !value.is_empty() {
                config.socket_path = PathBuf::from(value);
            }
        }
        if let Ok(value) = std::env::var("DOMLY_AI_IDLE_TIMEOUT") {
            if let Ok(secs) = value.parse::<u64>() {
                config.idle_timeout = Duration::from_secs(secs);
            }
        }
        if let Ok(value) = std::env::var("DOMLY_AI_MODEL_DIR") {
            if !value.is_empty() {
                config.model_dir = PathBuf::from(value);
            }
        }
        if let Ok(value) = std::env::var("DOMLY_AI_LLAMA_SERVER") {
            if !value.is_empty() {
                config.llama_server_bin = PathBuf::from(value);
            }
        }
        if let Ok(value) = std::env::var("DOMLY_AI_SLICE") {
            if !value.is_empty() {
                config.slice = value;
            }
        }
        if let Ok(value) = std::env::var("DOMLY_AI_MAX_QUEUE_DEPTH") {
            if let Ok(depth) = value.parse::<usize>() {
                config.max_queue_depth = depth;
            }
        }
        if let Ok(value) = std::env::var("DOMLY_AI_STARTUP_TIMEOUT") {
            if let Ok(secs) = value.parse::<u64>() {
                config.startup_timeout = Duration::from_secs(secs);
            }
        }
        if let Ok(value) = std::env::var("DOMLY_AI_BACKEND_PORT") {
            if let Ok(port) = value.parse::<u16>() {
                config.backend_port = port;
            }
        }
        if let Ok(value) = std::env::var("DOMLY_AI_MODEL") {
            if !value.is_empty() {
                config.model = value;
            }
        }

        config
    }

    /// Whether the bind address is loopback-only.
    ///
    /// The supervisor must never expose the inference runtime to the network
    /// (AGENTS.md §4.1: "loopback/Unix socket only"). This is a defensive
    /// check: a misconfigured `DOMLY_AI_BIND_ADDRESS` must not silently bind
    /// a routable interface.
    pub fn is_loopback(&self) -> bool {
        let addr = self.bind_address.trim();
        addr == "127.0.0.1" || addr == "::1" || addr == "localhost"
    }

    /// Validate the config, returning a human-readable error for any
    /// misconfiguration.
    ///
    /// Returns `Ok(())` when the config is usable, or `Err` with a description
    /// of the first problem found.
    pub fn validate(&self) -> Result<(), String> {
        if !self.is_loopback() {
            return Err(format!(
                "bind address '{}' is not loopback; the inference runtime must not be exposed to the network",
                self.bind_address
            ));
        }
        if self.bind_port == 0 {
            return Err("bind port must not be 0".to_string());
        }
        if self.backend_port == 0 {
            return Err("backend port must not be 0".to_string());
        }
        if self.idle_timeout.is_zero() {
            return Err("idle timeout must be greater than zero".to_string());
        }
        if self.startup_timeout.is_zero() {
            return Err("startup timeout must be greater than zero".to_string());
        }
        if self.max_queue_depth == 0 {
            return Err("max queue depth must be greater than zero".to_string());
        }
        Ok(())
    }
}

/// Resolve the default Unix domain socket path.
///
/// Prefers `$XDG_RUNTIME_DIR` (which systemd sets to `/run/user/$UID` for
/// user services). Falls back to reading the real UID from `/proc/self/status`
/// and using `/run/user/$UID`, then to a root-owned path.
fn default_socket_path() -> PathBuf {
    if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
        if !runtime_dir.is_empty() {
            return PathBuf::from(runtime_dir).join("domly-ai.sock");
        }
    }

    if let Some(uid) = current_uid() {
        return PathBuf::from("/run/user").join(uid.to_string()).join("domly-ai.sock");
    }

    PathBuf::from("/run/user/domly-ai.sock")
}

/// Read the real UID of the current process from `/proc/self/status`.
///
/// Returns `None` when the UID line is missing or unparseable (e.g. on
/// non-Linux platforms), so callers can fall back to a safe default.
fn current_uid() -> Option<u32> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            let first = rest.split_whitespace().next()?;
            return first.parse::<u32>().ok();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_loopback() {
        let config = SupervisorConfig::default();
        assert_eq!(config.bind_address, "127.0.0.1");
        assert_eq!(config.bind_port, 11434);
        assert!(config.is_loopback());
    }

    #[test]
    fn default_idle_timeout_is_five_minutes() {
        let config = SupervisorConfig::default();
        assert_eq!(config.idle_timeout, Duration::from_secs(300));
    }

    #[test]
    fn default_backend_port() {
        let config = SupervisorConfig::default();
        assert_eq!(config.backend_port, 8081);
    }

    #[test]
    fn default_socket_path_name() {
        let config = SupervisorConfig::default();
        assert_eq!(
            config.socket_path.file_name().and_then(|n| n.to_str()),
            Some("domly-ai.sock")
        );
    }

    #[test]
    fn loopback_detection_rejects_wildcard() {
        let mut config = SupervisorConfig::default();
        config.bind_address = "0.0.0.0".to_string();
        assert!(!config.is_loopback());
        assert!(config.validate().is_err());
    }

    #[test]
    fn loopback_detection_accepts_localhost() {
        let mut config = SupervisorConfig::default();
        config.bind_address = "localhost".to_string();
        assert!(config.is_loopback());
        assert!(config.validate().is_ok());
    }

    #[test]
    fn validate_rejects_zero_port() {
        let mut config = SupervisorConfig::default();
        config.bind_port = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn validate_rejects_zero_backend_port() {
        let mut config = SupervisorConfig::default();
        config.backend_port = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn validate_rejects_zero_idle_timeout() {
        let mut config = SupervisorConfig::default();
        config.idle_timeout = Duration::from_secs(0);
        assert!(config.validate().is_err());
    }

    #[test]
    fn validate_rejects_zero_queue_depth() {
        let mut config = SupervisorConfig::default();
        config.max_queue_depth = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn validate_rejects_non_loopback() {
        let mut config = SupervisorConfig::default();
        config.bind_address = "192.168.1.10".to_string();
        let result = config.validate();
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.contains("not loopback"));
    }

    #[test]
    fn from_env_overrides_bind_port() {
        std::env::set_var("DOMLY_AI_BIND_PORT", "9999");
        let config = SupervisorConfig::from_env();
        assert_eq!(config.bind_port, 9999);
        std::env::remove_var("DOMLY_AI_BIND_PORT");
    }

    #[test]
    fn from_env_overrides_idle_timeout() {
        std::env::set_var("DOMLY_AI_IDLE_TIMEOUT", "42");
        let config = SupervisorConfig::from_env();
        assert_eq!(config.idle_timeout, Duration::from_secs(42));
        std::env::remove_var("DOMLY_AI_IDLE_TIMEOUT");
    }

    #[test]
    fn from_env_ignores_malformed_values() {
        std::env::set_var("DOMLY_AI_BIND_PORT", "not-a-number");
        let config = SupervisorConfig::from_env();
        // Falls back to the default port.
        assert_eq!(config.bind_port, DEFAULT_BIND_PORT);
        std::env::remove_var("DOMLY_AI_BIND_PORT");
    }

    #[test]
    fn from_env_ignores_empty_values() {
        std::env::set_var("DOMLY_AI_BIND_ADDRESS", "");
        let config = SupervisorConfig::from_env();
        assert_eq!(config.bind_address, DEFAULT_BIND_ADDRESS);
        std::env::remove_var("DOMLY_AI_BIND_ADDRESS");
    }

    #[test]
    fn default_model_dir() {
        let config = SupervisorConfig::default();
        assert_eq!(config.model_dir, std::path::PathBuf::from("/var/lib/domly-ai/models"));
    }

    #[test]
    fn default_slice() {
        let config = SupervisorConfig::default();
        assert_eq!(config.slice, "ai-inference.slice");
    }

    #[test]
    fn default_llama_server_bin() {
        let config = SupervisorConfig::default();
        assert_eq!(config.llama_server_bin, std::path::PathBuf::from("/usr/bin/llama-server"));
    }

    #[test]
    fn default_max_queue_depth() {
        let config = SupervisorConfig::default();
        assert_eq!(config.max_queue_depth, 64);
    }

    #[test]
    fn default_startup_timeout_is_two_minutes() {
        let config = SupervisorConfig::default();
        assert_eq!(config.startup_timeout, Duration::from_secs(120));
    }
}