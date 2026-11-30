//! Lossless `XPath` 3.1 syntax tree and its parser, see the
//! [official specification](https://www.w3.org/TR/xpath-31/#prod-xpath31-XPath).
//!
//! Evaluation supports a subset only, see the crate docs.

#[macro_use]
mod macros;

mod control;
mod error;
mod expr;
mod lexical;
mod operator;
mod path;
mod primary;
mod types;

pub use self::control::*;
pub use self::error::ParseError;
pub use self::expr::*;
pub use self::lexical::*;
pub use self::operator::*;
pub use self::path::*;
pub use self::primary::*;
pub use self::types::*;

impl<'a> Expr<'a> {
    /// Parses a complete `XPath` expression.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] if `input` is not a valid expression.
    pub fn parse(input: &'a str) -> Result<Self, ParseError> {
        let bytes = input.as_bytes();
        match Self::nom(bytes) {
            Ok((rest, expr)) => {
                let rest = rest.trim_ascii_start();
                if rest.is_empty() {
                    Ok(expr)
                } else {
                    Err(ParseError {
                        offset: bytes.len() - rest.len(),
                        message: "unexpected trailing input".into(),
                    })
                }
            }
            Err(nom::Err::Error(error) | nom::Err::Failure(error)) => Err(ParseError {
                offset: bytes.len().saturating_sub(error.input.len()),
                message: format!("{:?}", error.code),
            }),
            Err(nom::Err::Incomplete(_)) => Err(ParseError {
                offset: bytes.len(),
                message: "unexpected end of input".into(),
            }),
        }
    }
}

impl<'a> TryFrom<&'a str> for Expr<'a> {
    type Error = ParseError;

    fn try_from(input: &'a str) -> Result<Self, Self::Error> {
        Self::parse(input)
    }
}
