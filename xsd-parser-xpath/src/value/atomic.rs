//! Atomic types and values and the casts between them.

use std::fmt::{Display, Formatter, Result as FmtResult};
use std::num::FpCategory;
use std::str::FromStr;

use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;

use crate::node::{QName, XS_NAMESPACE};

use super::{exact_decimal, DecimalError, EvalError};

/// The characters XML treats as whitespace.
pub(crate) const XML_WHITESPACE: [char; 4] = [' ', '\t', '\r', '\n'];

/// Atomic types supported by the evaluator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AtomicType {
    /// `xs:string`
    String,
    /// `xs:boolean`
    Boolean,
    /// `xs:integer`
    Integer,
    /// `xs:decimal`
    Decimal,
    /// `xs:double`
    Double,
    /// `xs:untypedAtomic`
    UntypedAtomic,
}

impl AtomicType {
    /// The prefixed name of the type, e.g. `xs:string`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::String => "xs:string",
            Self::Boolean => "xs:boolean",
            Self::Integer => "xs:integer",
            Self::Decimal => "xs:decimal",
            Self::Double => "xs:double",
            Self::UntypedAtomic => "xs:untypedAtomic",
        }
    }

    /// The atomic type named `name` in the XML Schema namespace.
    pub(crate) fn from_qname(name: &QName) -> Option<Self> {
        if name.namespace.as_deref() != Some(XS_NAMESPACE) {
            return None;
        }

        match name.local.as_str() {
            "string" => Some(Self::String),
            "boolean" => Some(Self::Boolean),
            "integer" => Some(Self::Integer),
            "decimal" => Some(Self::Decimal),
            "double" => Some(Self::Double),
            "untypedAtomic" => Some(Self::UntypedAtomic),
            _ => None,
        }
    }
}

/// An atomic value.
#[derive(Debug, Clone, PartialEq)]
pub enum AtomicValue {
    /// `xs:string`
    String(String),
    /// `xs:boolean`
    Boolean(bool),
    /// `xs:integer`
    Integer(i64),
    /// `xs:decimal` in the range of [`Decimal`]: at most 28 fraction digits and 28-29
    /// significant digits in total. Arithmetic that exceeds the range fails with `FOAR0002`, a
    /// cast or literal with more digits fails with `FOCA0006` or is a parse error.
    Decimal(Decimal),
    /// `xs:double`
    Double(f64),
    /// `xs:untypedAtomic`, the type of node values.
    UntypedAtomic(String),
}

impl AtomicValue {
    /// The type of this value.
    #[must_use]
    pub fn atomic_type(&self) -> AtomicType {
        match self {
            Self::String(_) => AtomicType::String,
            Self::Boolean(_) => AtomicType::Boolean,
            Self::Integer(_) => AtomicType::Integer,
            Self::Decimal(_) => AtomicType::Decimal,
            Self::Double(_) => AtomicType::Double,
            Self::UntypedAtomic(_) => AtomicType::UntypedAtomic,
        }
    }

    /// Whether the value is an integer, decimal or double.
    #[must_use]
    pub fn is_numeric(&self) -> bool {
        matches!(self, Self::Integer(_) | Self::Decimal(_) | Self::Double(_))
    }

    /// Casts the value to `target`.
    ///
    /// Strings are trimmed of XML whitespace before the lexical form is parsed.
    ///
    /// # Errors
    ///
    /// Fails with `FORG0001` for an invalid lexical form, `FOCA0002` and `FOCA0003` for values
    /// that do not fit the target type and `FOAR0002` for a decimal out of range.
    pub fn cast(&self, target: AtomicType) -> Result<AtomicValue, EvalError> {
        match (self, target) {
            (_, AtomicType::String) => Ok(Self::String(self.to_string())),
            (_, AtomicType::UntypedAtomic) => Ok(Self::UntypedAtomic(self.to_string())),
            (value, target) if value.atomic_type() == target => Ok(value.clone()),
            (Self::String(text) | Self::UntypedAtomic(text), target) => cast_lexical(text, target),
            (Self::Boolean(value), target) => Self::Integer(i64::from(*value)).cast(target),
            (Self::Integer(value), target) => Ok(cast_integer(*value, target)),
            (Self::Decimal(value), target) => cast_decimal(*value, target),
            (Self::Double(value), target) => cast_double(*value, target),
        }
    }
}

impl Display for AtomicValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::String(text) | Self::UntypedAtomic(text) => f.write_str(text),
            Self::Boolean(value) => write!(f, "{value}"),
            Self::Integer(value) => write!(f, "{value}"),
            Self::Decimal(value) if value.is_zero() => f.write_str("0"),
            Self::Decimal(value) => write!(f, "{}", value.normalize()),
            Self::Double(value) => fmt_double(*value, f),
        }
    }
}

fn fmt_double(value: f64, f: &mut Formatter<'_>) -> FmtResult {
    if value.is_nan() {
        return f.write_str("NaN");
    }
    if value.is_infinite() {
        return f.write_str(if value > 0.0 { "INF" } else { "-INF" });
    }
    if value.classify() == FpCategory::Zero {
        return f.write_str(if value.is_sign_negative() { "-0" } else { "0" });
    }
    if (1e-6..1e6).contains(&value.abs()) {
        return write!(f, "{value}");
    }

    let text = format!("{value:E}");
    let (mantissa, exponent) = text.split_once('E').unwrap_or((&text, "0"));
    if mantissa.contains('.') {
        write!(f, "{mantissa}E{exponent}")
    } else {
        write!(f, "{mantissa}.0E{exponent}")
    }
}

fn cast_lexical(text: &str, target: AtomicType) -> Result<AtomicValue, EvalError> {
    let trimmed = text.trim_matches(XML_WHITESPACE);
    let invalid = || {
        EvalError::new(
            "FORG0001",
            format!("`{text}` is not a valid {}", target.name()),
        )
    };

    match target {
        AtomicType::Integer => {
            let digits = trimmed.strip_prefix(['+', '-']).unwrap_or(trimmed);
            if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(invalid());
            }

            i64::from_str(trimmed)
                .map(AtomicValue::Integer)
                .map_err(|_| EvalError::new("FOCA0003", format!("`{text}` is out of range")))
        }
        AtomicType::Decimal => {
            let normalized = normalize_decimal(trimmed).ok_or_else(invalid)?;

            exact_decimal(&normalized)
                .map(AtomicValue::Decimal)
                .map_err(|err| match err {
                    DecimalError::Range => {
                        EvalError::new("FOAR0002", format!("`{text}` is out of range"))
                    }
                    DecimalError::Precision => EvalError::new(
                        "FOCA0006",
                        format!("`{text}` has more significant digits than xs:decimal can hold"),
                    ),
                })
        }
        AtomicType::Double => {
            if !is_double_lexical(trimmed) {
                return Err(invalid());
            }

            match trimmed {
                "INF" => Ok(AtomicValue::Double(f64::INFINITY)),
                "-INF" => Ok(AtomicValue::Double(f64::NEG_INFINITY)),
                "NaN" => Ok(AtomicValue::Double(f64::NAN)),
                _ => f64::from_str(trimmed)
                    .map(AtomicValue::Double)
                    .map_err(|_| invalid()),
            }
        }
        AtomicType::Boolean => match trimmed {
            "true" | "1" => Ok(AtomicValue::Boolean(true)),
            "false" | "0" => Ok(AtomicValue::Boolean(false)),
            _ => Err(invalid()),
        },
        AtomicType::String | AtomicType::UntypedAtomic => Ok(AtomicValue::String(text.to_owned())),
    }
}

/// Rewrites a decimal lexical form (optional sign, digits, optional point) to one that
/// `Decimal::from_str` accepts: `.5` becomes `0.5`, `1.` becomes `1.0`, `+` is dropped.
fn normalize_decimal(text: &str) -> Option<String> {
    let (sign, body) = match text.strip_prefix('-') {
        Some(body) => ("-", body),
        None => ("", text.strip_prefix('+').unwrap_or(text)),
    };
    let (int, frac) = body.split_once('.').unwrap_or((body, ""));
    let all_digits = int
        .bytes()
        .chain(frac.bytes())
        .all(|byte| byte.is_ascii_digit());
    if (int.is_empty() && frac.is_empty()) || !all_digits {
        return None;
    }

    Some(format!(
        "{sign}{}.{}",
        if int.is_empty() { "0" } else { int },
        if frac.is_empty() { "0" } else { frac },
    ))
}

/// `INF`, `-INF`, `NaN` or a decimal form with an optional exponent. Rust also accepts `inf`,
/// `infinity` and `nan`, which are not valid `xs:double` lexical forms.
fn is_double_lexical(text: &str) -> bool {
    if matches!(text, "INF" | "-INF" | "NaN") {
        return true;
    }
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (text, None),
    };
    let exponent_ok = exponent.is_none_or(|exponent| {
        let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
    });

    exponent_ok && normalize_decimal(mantissa).is_some()
}

fn cast_integer(value: i64, target: AtomicType) -> AtomicValue {
    match target {
        AtomicType::Decimal => AtomicValue::Decimal(Decimal::from(value)),
        AtomicType::Double => AtomicValue::Double(integer_to_double(value)),
        AtomicType::Boolean => AtomicValue::Boolean(value != 0),
        AtomicType::Integer | AtomicType::String | AtomicType::UntypedAtomic => {
            AtomicValue::Integer(value)
        }
    }
}

fn cast_decimal(value: Decimal, target: AtomicType) -> Result<AtomicValue, EvalError> {
    match target {
        AtomicType::Integer => value
            .trunc()
            .to_i64()
            .map(AtomicValue::Integer)
            .ok_or_else(|| EvalError::new("FOCA0003", "decimal is out of range for xs:integer")),
        AtomicType::Double => value
            .to_f64()
            .map(AtomicValue::Double)
            .ok_or_else(|| EvalError::new("FOCA0002", "decimal cannot be converted to xs:double")),
        AtomicType::Boolean => Ok(AtomicValue::Boolean(!value.is_zero())),
        AtomicType::Decimal | AtomicType::String | AtomicType::UntypedAtomic => {
            Ok(AtomicValue::Decimal(value))
        }
    }
}

fn cast_double(value: f64, target: AtomicType) -> Result<AtomicValue, EvalError> {
    match target {
        AtomicType::Integer => double_to_integer(value).map(AtomicValue::Integer),
        AtomicType::Decimal => {
            if !value.is_finite() {
                return Err(EvalError::new(
                    "FOCA0002",
                    "NaN and infinity cannot be converted to xs:decimal",
                ));
            }

            Decimal::from_f64(value)
                .map(AtomicValue::Decimal)
                .ok_or_else(|| EvalError::new("FOAR0002", "double is out of range for xs:decimal"))
        }
        AtomicType::Boolean => Ok(AtomicValue::Boolean(value.abs() > 0.0)),
        AtomicType::Double | AtomicType::String | AtomicType::UntypedAtomic => {
            Ok(AtomicValue::Double(value))
        }
    }
}

#[allow(
    clippy::cast_precision_loss,
    reason = "XPath converts integers to the nearest double"
)]
fn integer_to_double(value: i64) -> f64 {
    value as f64
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "the value is range checked against the i64 bounds before the cast"
)]
fn double_to_integer(value: f64) -> Result<i64, EvalError> {
    if !value.is_finite() {
        return Err(EvalError::new(
            "FOCA0002",
            "NaN and infinity cannot be converted to xs:integer",
        ));
    }
    let truncated = value.trunc();
    if truncated < i64::MIN as f64 || truncated >= i64::MAX as f64 {
        return Err(EvalError::new(
            "FOCA0003",
            "double is out of range for xs:integer",
        ));
    }

    Ok(truncated as i64)
}
