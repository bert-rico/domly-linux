//! Structured error taxonomy for data-quicklook.
//!
//! data-quicklook is a read-only inspector: all errors must be explicit and
//! must never leak sensitive data from inspected files.

/// Convenience alias for results inside data-quicklook.
pub type Result<T> = std::result::Result<T, DataQuicklookError>;

/// Structured error taxonomy for the data-quicklook inspector.
#[derive(Debug, thiserror::Error)]
pub enum DataQuicklookError {
    /// A file could not be read or accessed.
    #[error("file access error for {path}: {reason}")]
    FileAccess { path: String, reason: String },

    /// The file format is not supported.
    #[error("unsupported format: {format}")]
    UnsupportedFormat { format: String },

    /// The file is malformed or cannot be parsed.
    #[error("malformed {format} file {path}: {reason}")]
    Malformed { format: String, path: String, reason: String },

    /// An I/O operation failed.
    #[error("io error: {message}")]
    Io { message: String },

    /// Access was denied (e.g., file permissions).
    #[error("access denied: {message}")]
    AccessDenied { message: String },
}

impl DataQuicklookError {
    /// Construct an [`DataQuicklookError::Io`] from a message.
    pub fn io(message: impl Into<String>) -> Self {
        DataQuicklookError::Io { message: message.into() }
    }

    /// Construct an [`DataQuicklookError::FileAccess`] error.
    pub fn file_access(path: impl Into<String>, reason: impl Into<String>) -> Self {
        DataQuicklookError::FileAccess { path: path.into(), reason: reason.into() }
    }

    /// Construct an [`DataQuicklookError::UnsupportedFormat`] error.
    pub fn unsupported(format: impl Into<String>) -> Self {
        DataQuicklookError::UnsupportedFormat { format: format.into() }
    }

    /// Construct an [`DataQuicklookError::Malformed`] error.
    pub fn malformed(format: impl Into<String>, path: impl Into<String>, reason: impl Into<String>) -> Self {
        DataQuicklookError::Malformed { format: format.into(), path: path.into(), reason: reason.into() }
    }

    /// Construct an [`DataQuicklookError::AccessDenied`] error.
    pub fn access_deny(message: impl Into<String>) -> Self {
        DataQuicklookError::AccessDenied { message: message.into() }
    }
}