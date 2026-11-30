//! Error type of the parser.

/// Error returned by [`Expr::parse`](super::Expr::parse).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid XPath expression at byte {offset}: {message}")]
pub struct ParseError {
    /// Byte offset into the input where parsing failed.
    pub offset: usize,
    /// Short description of the failure.
    pub message: String,
}
