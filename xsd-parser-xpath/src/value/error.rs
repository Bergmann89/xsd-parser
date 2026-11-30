//! Error raised while casting or evaluating.

use thiserror::Error;

/// Error raised while casting or evaluating, carrying the W3C error code.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{code}: {message}")]
pub struct EvalError {
    /// The W3C error code, e.g. `FORG0001`.
    pub code: &'static str,

    /// Human readable description.
    pub message: String,
}

impl EvalError {
    /// Creates an error with the given W3C `code`.
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}
