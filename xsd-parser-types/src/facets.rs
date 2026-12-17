//! The [`facets`](self) module contains the checks that generated code runs for the facets
//! of a simple type, and the error they return.
//!
//! Both functions work on the text of the value, so they have no limit for the size of
//! a number and need no feature.
//!
//! # Example
//!
//! ```
//! use xsd_parser_types::facets::{fraction_digits, ValidateError};
//!
//! assert!(fraction_digits("1.5", 1).is_ok());
//! assert!(matches!(fraction_digits("1.25", 1), Err(ValidateError::FractionDigits(1))));
//! ```

use thiserror::Error;

/// Error raised by different XML value validation functions.
#[derive(Debug, Error)]
pub enum ValidateError {
    /// Value is not a valid decimal.
    #[error("Value is not a valid decimal!")]
    InvalidDecimalValue,

    /// The string value is too short.
    #[error("Value is shorter then {0} characters!")]
    MinLength(usize),

    /// The string value is too large.
    #[error("Value is longer than {0} characters!")]
    MaxLength(usize),

    /// The string value does not match the expected pattern.
    #[error("Value does not match the expected pattern `{0}`!")]
    Pattern(&'static str),

    /// The decimal value has too much total digits.
    #[error("Value has more then {0} total digits!")]
    TotalDigits(usize),

    /// The decimal value has too much fraction digits.
    #[error("Value has more then {0} fraction digits!")]
    FractionDigits(usize),

    /// The decimal value is less than the expected range.
    ///
    /// Range is defined by `xs:minInclusive`.
    #[error("Value is less then `{0}`!")]
    LessThan(&'static str),

    /// The decimal value is less or equal than the expected range.
    ///
    /// Range is defined by `xs:minExclusive`.
    #[error("Value is less or equal then `{0}`!")]
    LessEqualThan(&'static str),

    /// The decimal value is greater than the expected range.
    ///
    /// Range is defined by `xs:maxInclusive`.
    #[error("Value is greater then `{0}`!")]
    GraterThan(&'static str),

    /// The decimal value is greater or equal than the expected range.
    ///
    /// Range is defined by `xs:maxExclusive`.
    #[error("Value is greater equal then `{0}`!")]
    GraterEqualThan(&'static str),
}

/// Helper method the get the total number of digits for a decimal string value.
///
/// # Errors
///
/// Returns [`ValidateError::InvalidDecimalValue`] if the passed string is
/// not a valid decimal value, or [`ValidateError::TotalDigits`] if it exceeds
/// the `expected` amount or total digits.
pub fn total_digits(s: &str, expected: usize) -> Result<(), ValidateError> {
    let (integer, fraction) = decimal_digits(s).ok_or(ValidateError::InvalidDecimalValue)?;

    if integer + fraction <= expected {
        Ok(())
    } else {
        Err(ValidateError::TotalDigits(expected))
    }
}

/// Helper method the get the number of fraction digits for a decimal string value.
///
/// # Errors
///
/// Returns [`ValidateError::InvalidDecimalValue`] if the passed string is
/// not a valid decimal value, or [`ValidateError::FractionDigits`] if it exceeds
/// the `expected` amount or fraction digits.
pub fn fraction_digits(s: &str, expected: usize) -> Result<(), ValidateError> {
    let (_, fraction) = decimal_digits(s).ok_or(ValidateError::InvalidDecimalValue)?;

    if fraction <= expected {
        Ok(())
    } else {
        Err(ValidateError::FractionDigits(expected))
    }
}

/// Returns the number of digits before and after the point, or `None` if `s` is
/// not a decimal: an optional `-`, digits, and optionally a point with more digits.
fn decimal_digits(s: &str) -> Option<(usize, usize)> {
    let s = s.strip_prefix('-').unwrap_or(s);
    let (integer, fraction) = s.split_once('.').unwrap_or((s, ""));
    let all_digits = |x: &str| x.bytes().all(|b| b.is_ascii_digit());

    (!integer.is_empty() && all_digits(integer) && all_digits(fraction))
        .then_some((integer.len(), fraction.len()))
}

#[cfg(test)]
mod tests {
    use super::{fraction_digits, total_digits, ValidateError};

    #[test]
    fn accepts_signed_decimals_within_the_limits() {
        assert!(total_digits("-12.5", 3).is_ok());
        assert!(fraction_digits("-12.5", 1).is_ok());
    }

    #[test]
    fn reports_the_exceeded_limit() {
        assert!(matches!(
            total_digits("12.5", 2),
            Err(ValidateError::TotalDigits(2))
        ));
        assert!(matches!(
            fraction_digits("12.5", 0),
            Err(ValidateError::FractionDigits(0))
        ));
    }

    #[test]
    fn rejects_text_that_is_no_decimal() {
        for text in ["", "-", "abc", "1e5", "1.2.3", "--1", "1 "] {
            assert!(
                matches!(
                    total_digits(text, 9),
                    Err(ValidateError::InvalidDecimalValue)
                ),
                "total_digits accepted `{text}`"
            );
            assert!(
                matches!(
                    fraction_digits(text, 9),
                    Err(ValidateError::InvalidDecimalValue)
                ),
                "fraction_digits accepted `{text}`"
            );
        }
    }
}
