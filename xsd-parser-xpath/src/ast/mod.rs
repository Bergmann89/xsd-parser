//! `XPath` syntax tree and its parser, see the
//! [official specification](https://www.w3.org/TR/xpath-31/#prod-xpath31-XPath).
//!
//! The grammar is `XPath` 2.0 plus `let`, string concatenation and the simple map operator.
//! Comments `(: ... :)` count as whitespace.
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

use std::cell::Cell;

use nom::{
    error::{Error, ErrorKind},
    Err, IResult,
};

pub use self::error::ParseError;
pub use self::expr::Expr;

pub(crate) use self::control::*;
pub(crate) use self::expr::*;
pub(crate) use self::lexical::*;
pub(crate) use self::operator::*;
pub(crate) use self::path::*;
pub(crate) use self::primary::*;
pub(crate) use self::types::*;

/// Deepest nesting of expressions the parser accepts. Deeper input is a [`ParseError`]
/// instead of a stack overflow.
pub const MAX_NESTING_DEPTH: usize = 16;

thread_local! {
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// Counts the nesting depth of the running parse in [`DEPTH`] for as long as it lives.
struct DepthGuard;

impl DepthGuard {
    fn enter(input: &[u8]) -> Result<Self, Err<Error<&[u8]>>> {
        let depth = DEPTH.get() + 1;
        DEPTH.set(depth);

        // The guard is created first so it decrements again on the error path.
        let guard = Self;
        if depth > MAX_NESTING_DEPTH {
            return Err(Err::Failure(Error::new(input, ErrorKind::TooLarge)));
        }

        Ok(guard)
    }
}

impl Drop for DepthGuard {
    fn drop(&mut self) {
        DEPTH.set(DEPTH.get().saturating_sub(1));
    }
}

impl<'a> Expr<'a> {
    /// Parses a complete `XPath` expression.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] if `input` is not a valid expression.
    pub fn parse(input: &'a str) -> Result<Self, ParseError> {
        parse_complete(input, Self::nom)
    }
}

impl<'a> SequenceType<'a> {
    /// Parses a complete sequence type, e.g. the text of an `as` attribute.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] if `input` is not a valid sequence type.
    pub(crate) fn parse(input: &'a str) -> Result<Self, ParseError> {
        parse_complete(input, Self::nom)
    }
}

/// Runs `parser` on the whole of `input`; trailing input is an error.
fn parse_complete<'a, TOutput>(
    input: &'a str,
    parser: fn(&'a [u8]) -> IResult<&'a [u8], TOutput>,
) -> Result<TOutput, ParseError> {
    let bytes = input.as_bytes();
    let result = parser(bytes).and_then(|(rest, parsed)| Ok((skip(rest)?, parsed)));
    match result {
        Ok((rest, parsed)) => {
            if rest.is_empty() {
                Ok(parsed)
            } else {
                Err(ParseError {
                    offset: bytes.len() - rest.len(),
                    message: "unexpected trailing input".into(),
                })
            }
        }
        Err(Err::Error(error) | Err::Failure(error)) => Err(ParseError {
            offset: bytes.len().saturating_sub(error.input.len()),
            message: match error.code {
                ErrorKind::TooLarge => {
                    format!("expression nested too deeply (limit {MAX_NESTING_DEPTH})")
                }
                ErrorKind::Eof => "unterminated comment".into(),
                ErrorKind::LengthValue => {
                    "decimal literal has more significant digits than xs:decimal can hold, or is out of range"
                        .into()
                }
                _ => "unexpected input".into(),
            },
        }),
        Err(Err::Incomplete(_)) => Err(ParseError {
            offset: bytes.len(),
            message: "unexpected end of input".into(),
        }),
    }
}

impl<'a> TryFrom<&'a str> for Expr<'a> {
    type Error = ParseError;

    fn try_from(input: &'a str) -> Result<Self, Self::Error> {
        Self::parse(input)
    }
}
