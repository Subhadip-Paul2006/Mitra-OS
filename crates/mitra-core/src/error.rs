//! Typed, safe error handling for the Mitra Core foundation.
//!
//! Every error is explicit and carries context suitable for auditing. No
//! `unsafe` code is used and sensitive values are never embedded in errors.

use std::fmt;

/// Top-level error type for foundation services.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MitraError {
    Lifecycle { operation: String, reason: String },
    Permission { action: String, reason: String },
    Cancellation { operation: String, reason: String },
    Config { key: String, reason: String },
    Logging { reason: String },
    Io(String),
    InvalidInput(String),
    NotFound { kind: String, id: String },
}

impl fmt::Display for MitraError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MitraError::Lifecycle { operation, reason } => {
                write!(f, "lifecycle error during {operation}: {reason}")
            }
            MitraError::Permission { action, reason } => {
                write!(f, "permission denied for {action}: {reason}")
            }
            MitraError::Cancellation { operation, reason } => {
                write!(f, "cancellation error during {operation}: {reason}")
            }
            MitraError::Config { key, reason } => {
                write!(f, "invalid configuration {key}: {reason}")
            }
            MitraError::Logging { reason } => write!(f, "logging error: {reason}"),
            MitraError::Io(message) => write!(f, "I/O error: {message}"),
            MitraError::InvalidInput(message) => write!(f, "invalid input: {message}"),
            MitraError::NotFound { kind, id } => write!(f, "not found: {kind} {id}"),
        }
    }
}

impl std::error::Error for MitraError {}

impl From<std::io::Error> for MitraError {
    fn from(error: std::io::Error) -> Self {
        MitraError::Io(error.to_string())
    }
}

/// Convenience result type for foundation services.
pub type MitraResult<T> = Result<T, MitraError>;
