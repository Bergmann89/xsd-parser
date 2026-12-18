//! The numbers of the evaluator: the four numeric types seen as one.

use std::cmp::Ordering;

use xsd_parser_types::xml::{Decimal, Integer};

/// A numeric value borrowed from an [`AtomicValue`](super::AtomicValue).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Number<'a> {
    /// An `xs:integer`.
    Integer(&'a Integer),
    /// An `xs:decimal`.
    Decimal(&'a Decimal),
    /// An `xs:float`.
    Float(f32),
    /// An `xs:double`.
    Double(f64),
}

impl Number<'_> {
    /// Orders two numbers, `None` if one of them is NaN. Integers and decimals are compared
    /// exactly, any comparison with a double converts the other number to a double, and one with
    /// a float converts an integer or a decimal to a float.
    pub(crate) fn compare(self, other: Number<'_>) -> Option<Ordering> {
        match (self, other) {
            (Number::Double(_), _) | (_, Number::Double(_)) => {
                self.to_double().partial_cmp(&other.to_double())
            }
            (Number::Float(_), _) | (_, Number::Float(_)) => {
                self.to_float().partial_cmp(&other.to_float())
            }
            (Number::Integer(l), Number::Integer(r)) => Some(l.cmp(r)),
            (Number::Decimal(l), Number::Decimal(r)) => Some(l.cmp(r)),
            (Number::Integer(l), Number::Decimal(r)) => Some(r.cmp_integer(l).reverse()),
            (Number::Decimal(l), Number::Integer(r)) => Some(l.cmp_integer(r)),
        }
    }

    /// The nearest float.
    pub(crate) fn to_float(self) -> f32 {
        match self {
            Number::Integer(value) => value.to_string().parse().unwrap_or(f32::NAN),
            Number::Decimal(value) => value.to_string().parse().unwrap_or(f32::NAN),
            Number::Float(value) => value,
            Number::Double(value) => value.to_string().parse().unwrap_or(f32::NAN),
        }
    }

    /// The nearest double.
    pub(crate) fn to_double(self) -> f64 {
        match self {
            Number::Integer(value) => value.to_f64(),
            Number::Decimal(value) => value.to_f64(),
            Number::Float(value) => f64::from(value),
            Number::Double(value) => value,
        }
    }

    /// The value of an integer or decimal as a decimal, `None` for a double and for an integer
    /// beyond the range of a decimal.
    pub(crate) fn to_decimal(self) -> Option<Decimal> {
        match self {
            Number::Integer(value) => Decimal::try_from(value).ok(),
            Number::Decimal(value) => Some(*value),
            Number::Float(_) | Number::Double(_) => None,
        }
    }

    /// Whether the number is a float or a double that is NaN.
    pub(crate) fn is_nan(self) -> bool {
        match self {
            Number::Float(value) => value.is_nan(),
            Number::Double(value) => value.is_nan(),
            Number::Integer(_) | Number::Decimal(_) => false,
        }
    }

    /// The effective boolean value: false for zero and NaN.
    pub(crate) fn is_true(self) -> bool {
        match self {
            Number::Integer(value) => !value.is_zero(),
            Number::Decimal(value) => !value.is_zero(),
            Number::Float(value) => value.abs() > 0.0,
            Number::Double(value) => value.abs() > 0.0,
        }
    }
}
