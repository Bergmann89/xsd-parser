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
/// Leading zeros and trailing zeros of the fraction do not count, so `007` has one digit and
/// `1.50` has two. The fraction digits count as well, so `0.05` has two digits.
///
/// # Errors
///
/// Returns [`ValidateError::InvalidDecimalValue`] if the passed string is
/// not a valid decimal value, or [`ValidateError::TotalDigits`] if it exceeds
/// the `expected` amount or total digits.
pub fn total_digits(s: &str, expected: usize) -> Result<(), ValidateError> {
    let (integer, fraction) = split_decimal(s).ok_or(ValidateError::InvalidDecimalValue)?;
    let integer = integer.trim_start_matches('0');
    let significant = if integer.is_empty() {
        fraction.trim_start_matches('0').len()
    } else {
        integer.len() + fraction.len()
    };

    if significant.max(fraction.len()) <= expected {
        Ok(())
    } else {
        Err(ValidateError::TotalDigits(expected))
    }
}

/// Helper method the get the number of fraction digits for a decimal string value.
///
/// Trailing zeros of the fraction do not count, so `1.50` has one fraction digit.
///
/// # Errors
///
/// Returns [`ValidateError::InvalidDecimalValue`] if the passed string is
/// not a valid decimal value, or [`ValidateError::FractionDigits`] if it exceeds
/// the `expected` amount or fraction digits.
pub fn fraction_digits(s: &str, expected: usize) -> Result<(), ValidateError> {
    let (_, fraction) = split_decimal(s).ok_or(ValidateError::InvalidDecimalValue)?;

    if fraction.len() <= expected {
        Ok(())
    } else {
        Err(ValidateError::FractionDigits(expected))
    }
}

/// Splits a decimal into the digits before the point and the digits after it, without the
/// trailing zeros of the fraction, or returns `None` if `s` is not a decimal: an optional
/// sign, digits, and optionally a point with more digits, where one of the two parts may
/// be empty but not both.
pub(crate) fn split_decimal(s: &str) -> Option<(&str, &str)> {
    let s = s.strip_prefix(['+', '-']).unwrap_or(s);
    let (integer, fraction) = s.split_once('.').unwrap_or((s, ""));
    let all_digits = |x: &str| x.bytes().all(|b| b.is_ascii_digit());

    (!(integer.is_empty() && fraction.is_empty()) && all_digits(integer) && all_digits(fraction))
        .then_some((integer, fraction.trim_end_matches('0')))
}

#[cfg(feature = "xml")]
/// Checks the form of a language tag: letters, then groups of letters and digits, each of
/// one to eight characters, separated by `-`.
pub(crate) fn is_language(text: &str) -> bool {
    let mut groups = text.split('-');
    let group = |x: &str, check: fn(&u8) -> bool| {
        (1..=8).contains(&x.len()) && x.bytes().all(|x| check(&x))
    };

    groups
        .next()
        .is_some_and(|x| group(x, u8::is_ascii_alphabetic))
        && groups.all(|x| group(x, u8::is_ascii_alphanumeric))
}

#[cfg(feature = "xml")]
/// Returns `true` if `text` is an `xs:NCName`.
pub(crate) fn is_nc_name(text: &str) -> bool {
    is_name(text) && !text.contains(':')
}

#[cfg(feature = "xml")]
/// Returns `true` if `text` is an `xs:Name`.
pub(crate) fn is_name(text: &str) -> bool {
    let mut chars = text.chars();

    chars.next().is_some_and(is_name_start_char) && chars.all(is_name_char)
}

#[cfg(feature = "xml")]
/// Returns `true` if `text` is an `xs:NMTOKEN`.
pub(crate) fn is_nm_token(text: &str) -> bool {
    !text.is_empty() && text.chars().all(is_name_char)
}

#[cfg(feature = "xml")]
fn is_name_start_char(c: char) -> bool {
    matches!(c,
        ':' | 'A'..='Z' | '_' | 'a'..='z' | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}'
        | '\u{F8}'..='\u{2FF}' | '\u{370}'..='\u{37D}' | '\u{37F}'..='\u{1FFF}'
        | '\u{200C}'..='\u{200D}' | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}'
        | '\u{3001}'..='\u{D7FF}' | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}'
        | '\u{10000}'..='\u{EFFFF}'
    )
}

#[cfg(feature = "xml")]
fn is_name_char(c: char) -> bool {
    is_name_start_char(c)
        || matches!(c,
            '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}'
        )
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
    fn counts_the_digits_of_the_value() {
        // text, fewest total digits, fewest fraction digits
        let table = [
            ("100", 3, 0),
            ("0", 0, 0),
            ("0.05", 2, 2),
            ("1.50", 2, 1),
            ("007", 1, 0),
            ("+1", 1, 0),
            (".5", 1, 1),
            ("1.", 1, 0),
        ];

        for (text, total, fraction) in table {
            assert!(
                total_digits(text, total).is_ok(),
                "total_digits({text}, {total})"
            );
            assert!(
                fraction_digits(text, fraction).is_ok(),
                "fraction_digits({text}, {fraction})"
            );
            if total > 0 {
                assert!(
                    total_digits(text, total - 1).is_err(),
                    "total_digits({text}, {})",
                    total - 1
                );
            }
            if fraction > 0 {
                assert!(
                    fraction_digits(text, fraction - 1).is_err(),
                    "fraction_digits({text}, {})",
                    fraction - 1
                );
            }
        }
    }

    #[test]
    fn rejects_text_that_is_no_decimal() {
        for text in ["", "-", "+", ".", "abc", "1e5", "1.2.3", "--1", "+-1", "1 "] {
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
