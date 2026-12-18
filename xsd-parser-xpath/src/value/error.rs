//! Error raised while casting or evaluating.

use thiserror::Error;

/// Error raised while casting or evaluating, carrying the W3C error code.
///
/// The crate raises `FOAR0001`, `FOAR0002`, `FOCA0001`, `FOCA0002`, `FOCA0003`, `FOCA0005`,
/// `FOCA0006`, `FODT0001`, `FODT0002`, `FODT0003`, `FOER0000`, `FORG0001`, `FORG0006`, `FORG0008`,
/// `FORX0001`, `FORX0002`, `FORX0003`, `FORX0004`, `XPDY0002`, `XPDY0050`, `XPDY0130`, `XPST0017`,
/// `XPST0051`, `XPST0080`, `XPTY0004`, `XPTY0018`, `XPTY0019` and `XPTY0020`; a host function may
/// raise its own codes.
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
    pub fn new<TMessage>(code: &'static str, message: TMessage) -> Self
    where
        TMessage: Into<String>,
    {
        Self {
            code,
            message: message.into(),
        }
    }

    /// `XPTY0004`: an operand of an arithmetic operator is not numeric.
    pub(crate) fn not_numeric() -> Self {
        Self::new("XPTY0004", "a numeric operand was expected")
    }

    /// `XPTY0004`: a single item was expected, the operand is a sequence of several.
    pub(crate) fn several_items() -> Self {
        Self::new(
            "XPTY0004",
            "a single item was expected, found a sequence of several",
        )
    }

    /// `XPDY0002`: the dynamic context holds no value for slot `index`.
    pub(crate) fn missing_slot(index: usize) -> Self {
        Self::new("XPDY0002", format!("no value for slot {index}"))
    }

    /// `FORX0004`: a replacement string of `replace` is malformed.
    pub(crate) fn invalid_replacement(message: &'static str) -> Self {
        Self::new("FORX0004", message)
    }

    /// `FOAR0001`: division by zero.
    pub(crate) fn division_by_zero() -> Self {
        Self::new("FOAR0001", "division by zero")
    }

    /// `FOAR0002`: an arithmetic operation left the range of its result type.
    pub(crate) fn arithmetic_overflow(message: &'static str) -> Self {
        Self::new("FOAR0002", message)
    }

    /// `FOAR0002`: a built-in function produced a number outside the supported range.
    pub(crate) fn numeric_overflow() -> Self {
        Self::new("FOAR0002", "numeric overflow")
    }
}
