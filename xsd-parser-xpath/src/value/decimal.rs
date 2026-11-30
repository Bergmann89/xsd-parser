//! Exact parsing of decimal lexical forms.

use std::str::FromStr;

use rust_decimal::Decimal;

/// Why [`exact_decimal`] rejected a decimal lexical form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecimalError {
    /// The value is outside the range of [`Decimal`].
    Range,
    /// The form has more fraction digits than [`Decimal`] keeps (28).
    Precision,
}

/// Parses `[-]digits.digits` into a [`Decimal`] without rounding.
///
/// [`Decimal::from_str`] silently rounds excess fraction digits. Trailing zeros carry no value,
/// so only the significant fraction digits are compared with the scale of the result.
pub(crate) fn exact_decimal(text: &str) -> Result<Decimal, DecimalError> {
    let value = Decimal::from_str(text).map_err(|_| DecimalError::Range)?;
    let significant = text
        .split_once('.')
        .map_or("", |(_, fraction)| fraction.trim_end_matches('0'));

    if significant.len() <= usize::try_from(value.scale()).unwrap_or(usize::MAX) {
        Ok(value)
    } else {
        Err(DecimalError::Precision)
    }
}
