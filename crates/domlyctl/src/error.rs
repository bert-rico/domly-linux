//! Structured error taxonomy for the domlyctl control plane.
//!
//! domlyctl is a security-critical control plane: every error path must be
//! explicit, and no error message may ever contain secret material. This module
//! defines the error type used across the crate.

/// Convenience alias for results inside domlyctl.
pub type Result<T> = std::result::Result<T, DomlyError>;

/// Structured error taxonomy for the domlyctl control plane.
#[derive(Debug, thiserror::Error)]
pub enum DomlyError {
    // -- Secret broker -----------------------------------------------------
    /// A secret file could not be read, decrypted, or parsed.
    #[error("secret backend error for {path}: {reason}")]
    SecretBackend { path: String, reason: String },

    /// A required secret key was absent from the decrypted store.
    #[error("secret key {key:?} not found in store for {path}")]
    SecretNotFound { key: String, path: String },

    // -- Theme compiler -----------------------------------------------------
    /// A theme or token file failed validation or atomic compilation.
    #[error("theme config error for {path}: {reason}")]
    ThemeConfig { path: String, reason: String },

    /// A requested theme was not present in the token database.
    #[error("theme {name:?} not found in database")]
    ThemeNotFound { name: String },

    /// An theme instance already exists.
    #[error("theme {name:?} already exists")]
    ThemeAlreadyExists { name: String },

    /// User override protection: a file the compiler must not touch.
    #[error("user override protects {path}")]
    ThemeOverrideProtected { path: String },

    // -- GPU / Pod / AI orchestration ---------------------------------------
    /// A GPU index is not assigned to any device.
    #[error("gpu {index} has no available")]
    GpuUnassigned { index: usize },

    /// A driver or device is not available for the requested layout.
    #[error("driver {driver:?} is not available for layout {layout:?}")]
    DriverUnavailable { driver: String, layout: String },

    /// The system layout changed under us; the image must be rebuilt.
    #[error("system layout '{layout}' has changed — rebuild the image")]
    LayoutChanged { layout: String },

    /// A Podman lifecycle operation failed.
    #[error("pod {name} {action} failed")]
    PodLifecycle { name: String, action: String, reason: String },

    /// A pod was not found.
    #[error("pod '{name}' not found")]
    PodNotFound { name: String },

    /// A template file is invalid.
    #[error("template '{name}' has invalid fields: {reason}")]
    TemplateInvalid { name: String, reason: String },

    /// A template required field is missing.
    #[error("template '{name}' is missing required fields: {fields}")]
    TemplateFieldMissing { name: String, fields: String },

    // -- Generic -------------------------------------------------------------
    /// An external command could not be run, or exited non-zero.
    #[error("external command {program} {action} failed")]
    ExternalCommand { program: String, action: String, reason: String },

    /// An external command exited with a non-zero status.
    #[error("{program} exited with status {status:?}: {stderr}")]
    CommandNonZero { program: String, status: Option<i32>, stderr: String },

    /// An I/O operation failed.
    #[error("io error: {message}")]
    Io { message: String },

    /// The operation is not supported on this platform.
    #[error("unsupported on this platform: {context}")]
    Unsupported { context: String },

    /// Access was denied.
    #[error("access denied: {message}")]
    AccessDenied { message: String },

    /// A service is temporarily unavailable.
    #[error("service unavailable: {message}")]
    ServiceUnavailable { message: String },
}

impl DomlyError {
    /// Construct an [`DomlyError::Io`] from a message.
    pub fn io(message: impl Into<String>) -> Self {
        DomlyError::Io { message: message.into() }
    }

    /// Construct an [`DomlyError::Unsupported`] with context.
    pub fn unsupported(context: impl Into<String>) -> Self {
        DomlyError::Unsupported { context: context.into() }
    }

    /// Construct an [`DomlyError::ExternalCommand`] error.
    pub fn external(program: impl Into<String>, action: impl Into<String>, reason: impl Into<String>) -> Self {
        DomlyError::ExternalCommand { program: program.into(), action: action.into(), reason: reason.into() }
    }

    /// Construct a [`DomlyError::CommandNonZero`] error.
    pub fn command_nonzero(program: impl Into<String>, status: Option<i32>, stderr: impl Into<String>) -> Self {
        DomlyError::CommandNonZero { program: program.into(), status, stderr: stderr.into() }
    }

    /// Construct an [`DomlyError::AccessDenied`] error.
    pub fn access_deny(message: impl Into<String>) -> Self {
        DomlyError::AccessDenied { message: message.into() }
    }

    /// Construct an [`DomlyError::ServiceUnavailable`] error.
    pub fn unavailable(message: impl Into<String>) -> Self {
        DomlyError::ServiceUnavailable { message: message.into() }
    }
}