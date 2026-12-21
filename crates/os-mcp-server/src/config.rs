//! MCP server configuration.
//!
//! [`McpServerConfig`] captures every knob the Agent & Data Bridge needs: the
//! data directory, the themes directory, the manual directory, the Unix control
//! socket, and the firewall mode. Defaults follow the DomlyOS conventions
//! (ADR-004): a per-user runtime socket, and a Schema-Only firewall that is
//! the only mode the server ever runs in.
//!
//! The config is intentionally a plain data structure with a [`Default`] impl
//! and an [`McpServerConfig::from_env`] resolver, so it can be constructed in
//! tests without touching the environment or the filesystem.

use std::path::PathBuf;

use crate::firewall::FirewallMode;

/// Default directory holding local datasets (DuckDB / Parquet / CSV).
pub const DEFAULT_DATA_DIR: &str = "/var/lib/domly-mcp/data";

/// Default directory holding declarative themes.
pub const DEFAULT_THEMES_DIR: &str = "/usr/share/domly-mcp/themes";

/// Default directory holding the OS manual (man pages / doc tree).
pub const DEFAULT_MANUAL_DIR: &str = "/usr/share/domly-mcp/manual";

/// Name of the Unix domain socket used for local control-plane calls.
pub const DEFAULT_SOCKET_NAME: &str = "domly-mcp.sock";

/// Runtime configuration for the os-mcp-server Agent & Data Bridge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServerConfig {
    /// Directory holding local datasets.
    pub data_dir: PathBuf,
    /// Directory holding declarative themes.
    pub themes_dir: PathBuf,
    /// Directory holding the OS manual.
    pub manual_dir: PathBuf,
    /// Path of the Unix domain socket used for local control-plane calls.
    pub socket_path: PathBuf,
    /// The firewall mode (always [`FirewallMode::SchemaOnly`]).
    pub firewall_mode: FirewallMode,
}

impl Default for McpServerConfig {
    fn default() -> Self {
        Self {
            data_dir: PathBuf::from(DEFAULT_DATA_DIR),
            themes_dir: PathBuf::from(DEFAULT_THEMES_DIR),
            manual_dir: PathBuf::from(DEFAULT_MANUAL_DIR),
            socket_path: default_socket_path(),
            firewall_mode: FirewallMode::SchemaOnly,
        }
    }
}

impl McpServerConfig {
    /// Resolve a config from the process environment, falling back to
    /// [`Default`] for any unset variable.
    ///
    /// Recognised variables (all optional):
    /// - `DOMLY_MCP_DATA_DIR`
    /// - `DOMLY_MCP_THEMES_DIR`
    /// - `DOMLY_MCP_MANUAL_DIR`
    /// - `DOMLY_MCP_SOCKET`
    pub fn from_env() -> Self {
        let mut config = Self::default();

        if let Ok(value) = std::env::var("DOMLY_MCP_DATA_DIR") {
            if !value.is_empty() {
                config.data_dir = PathBuf::from(value);
            }
        }
        if let Ok(value) = std::env::var("DOMLY_MCP_THEMES_DIR") {
            if !value.is_empty() {
                config.themes_dir = PathBuf::from(value);
            }
        }
        if let Ok(value) = std::env::var("DOMLY_MCP_MANUAL_DIR") {
            if !value.is_empty() {
                config.manual_dir = PathBuf::from(value);
            }
        }
        if let Ok(value) = std::env::var("DOMLY_MCP_SOCKET") {
            if !value.is_empty() {
                config.socket_path = PathBuf::from(value);
            }
        }

        config
    }

    /// Validate the config, returning a human-readable error for any
    /// misconfiguration.
    pub fn validate(&self) -> Result<(), String> {
        if self.data_dir.as_os_str().is_empty() {
            return Err("data directory must not be empty".to_string());
        }
        if self.themes_dir.as_os_str().is_empty() {
            return Err("themes directory must not be empty".to_string());
        }
        if self.manual_dir.as_os_str().is_empty() {
            return Err("manual directory must not be empty".to_string());
        }
        if self.socket_path.as_os_str().is_empty() {
            return Err("socket path must not be empty".to_string());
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
            return PathBuf::from(runtime_dir).join(DEFAULT_SOCKET_NAME);
        }
    }

    if let Some(uid) = current_uid() {
        return PathBuf::from("/run/user").join(uid.to_string()).join(DEFAULT_SOCKET_NAME);
    }

    PathBuf::from("/run/user/domly-mcp.sock")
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
    fn default_config_uses_schema_only_mode() {
        let config = McpServerConfig::default();
        assert_eq!(config.firewall_mode, FirewallMode::SchemaOnly);
    }

    #[test]
    fn default_data_dir() {
        let config = McpServerConfig::default();
        assert_eq!(config.data_dir, PathBuf::from("/var/lib/domly-mcp/data"));
    }

    #[test]
    fn default_themes_dir() {
        let config = McpServerConfig::default();
        assert_eq!(config.themes_dir, PathBuf::from("/usr/share/domly-mcp/themes"));
    }

    #[test]
    fn default_manual_dir() {
        let config = McpServerConfig::default();
        assert_eq!(config.manual_dir, PathBuf::from("/usr/share/domly-mcp/manual"));
    }

    #[test]
    fn default_socket_path_name() {
        let config = McpServerConfig::default();
        assert_eq!(
            config.socket_path.file_name().and_then(|n| n.to_str()),
            Some("domly-mcp.sock")
        );
    }

    #[test]
    fn validate_rejects_empty_data_dir() {
        let mut config = McpServerConfig::default();
        config.data_dir = PathBuf::new();
        assert!(config.validate().is_err());
    }

    #[test]
    fn validate_rejects_empty_socket_path() {
        let mut config = McpServerConfig::default();
        config.socket_path = PathBuf::new();
        assert!(config.validate().is_err());
    }

    #[test]
    fn validate_accepts_defaults() {
        let config = McpServerConfig::default();
        assert!(config.validate().is_ok());
    }
}