//! Atomic types and values and the casts between them.

use std::fmt::{Display, Formatter, Result as FmtResult};

use xsd_parser_types::xml::{Base64Binary, HexBinary};
use xsd_parser_types::xml::{
    BuiltInType, DataTypeError, Decimal, Integer, SimpleValue, TypedValue,
};

use crate::node::{QName, XS_NAMESPACE};

use super::casts::{cast_of, primitive_of, Cast};
use super::number::Number;
use super::EvalError;

/// The characters XML treats as whitespace.
pub(crate) const XML_WHITESPACE: [char; 4] = [' ', '\t', '\r', '\n'];

/// An atomic type: a built-in type of XSD or `xs:untypedAtomic`, the type of node values.
///
/// The evaluator knows every atomic built-in type of XSD but `xs:NOTATION` and
/// `xs:anyAtomicType`, and `xs:untypedAtomic`. A cast to any other built-in type fails with
/// `XPST0051`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AtomicType {
    /// A built-in type of XSD.
    BuiltIn(BuiltInType),
    /// `xs:untypedAtomic`
    UntypedAtomic,
}

impl AtomicType {
    /// The atomic type named `name` in the XML Schema namespace.
    pub(crate) fn from_qname(name: &QName) -> Option<Self> {
        if name.namespace.as_deref() != Some(XS_NAMESPACE) {
            return None;
        }

        match name.local.as_str() {
            "untypedAtomic" => Some(Self::UntypedAtomic),
            local => BuiltInType::from_name(local)
                .map(Self::BuiltIn)
                .filter(|&built_in| primitive_of(built_in).is_some()),
        }
    }

    /// Whether the type is `other` or derived from it: `xs:integer` is derived from
    /// `xs:decimal`.
    pub(crate) fn is_derived_from(self, other: Self) -> bool {
        match (self, other) {
            (Self::BuiltIn(l), Self::BuiltIn(r)) => l.is_derived_from(r),
            (Self::UntypedAtomic, Self::UntypedAtomic) => true,
            (Self::BuiltIn(_), Self::UntypedAtomic) | (Self::UntypedAtomic, Self::BuiltIn(_)) => {
                false
            }
        }
    }

    /// The `FORG0001` error for the text `text`, which is no lexical form of the type.
    fn invalid(self, text: &str) -> EvalError {
        EvalError::new("FORG0001", format!("`{text}` is not a valid {self}"))
    }
}

impl Display for AtomicType {
    /// Writes the prefixed name of the type, e.g. `xs:string`.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::BuiltIn(built_in) => write!(f, "xs:{}", built_in.name()),
            Self::UntypedAtomic => f.write_str("xs:untypedAtomic"),
        }
    }
}

/// An atomic value: a [`TypedValue`] or an `xs:untypedAtomic` text.
///
/// `==` means the same type and an equal value, so `2` as `xs:integer` is not `2` as
/// `xs:decimal`. `NaN` equals `NaN`, as for [`TypedValue`].
#[derive(Debug, Clone)]
pub enum AtomicValue {
    /// A value of a built-in type.
    Typed(TypedValue),
    /// `xs:untypedAtomic`, the type of node values.
    Untyped(String),
}

impl AtomicValue {
    /// The type of this value.
    #[must_use]
    pub fn atomic_type(&self) -> AtomicType {
        match self {
            Self::Typed(value) => AtomicType::BuiltIn(value.type_()),
            Self::Untyped(_) => AtomicType::UntypedAtomic,
        }
    }

    /// Whether the value is an integer, decimal, float or double.
    #[must_use]
    pub fn is_numeric(&self) -> bool {
        self.number().is_some()
    }

    /// Casts the value to `target`.
    ///
    /// Strings are trimmed of XML whitespace before the lexical form is parsed.
    ///
    /// # Errors
    ///
    /// Fails with `FORG0001` for an invalid lexical form, `FOCA0002` and `FOCA0003` for values
    /// that do not fit the target type, `FOCA0001` for a number out of range for a decimal,
    /// `FOCA0006` and `FOAR0002` for a text of a decimal out of range, `FODT0001` and `FODT0002`
    /// for a date or duration beyond its limit, `XPTY0004` for a type the value cannot be cast
    /// to, `XPST0080` for `xs:NOTATION` and `xs:anyAtomicType`, and `XPST0051` for any other
    /// type the evaluator does not know.
    pub fn cast(&self, target: AtomicType) -> Result<AtomicValue, EvalError> {
        match target {
            AtomicType::UntypedAtomic => Ok(Self::Untyped(self.to_string())),
            AtomicType::BuiltIn(BuiltInType::String) => Ok(Self::from(self.to_string())),
            AtomicType::BuiltIn(_) if self.atomic_type() == target => Ok(self.clone()),
            AtomicType::BuiltIn(built_in) => self.convert(built_in),
        }
    }

    /// The value as the number it is, `None` for any other type.
    pub(crate) fn number(&self) -> Option<Number<'_>> {
        let Self::Typed(value) = self else {
            return None;
        };

        match value.value() {
            SimpleValue::Integer(value) => Some(Number::Integer(value)),
            SimpleValue::Decimal(value) => Some(Number::Decimal(value)),
            SimpleValue::Float(value) => Some(Number::Float(*value)),
            SimpleValue::Double(value) => Some(Number::Double(*value)),
            SimpleValue::String(_)
            | SimpleValue::AnyUri(_)
            | SimpleValue::Boolean(_)
            | SimpleValue::DateTime(_)
            | SimpleValue::Duration(_)
            | SimpleValue::HexBinary(_)
            | SimpleValue::Base64Binary(_)
            | SimpleValue::QName(_)
            | SimpleValue::Notation(_)
            | SimpleValue::List(_) => None,
        }
    }

    /// The text of an `xs:string` or an `xs:anyURI`, which compares as a string, `None` for any
    /// other type.
    pub(crate) fn string(&self) -> Option<&str> {
        match self {
            Self::Typed(value) => match value.value() {
                SimpleValue::String(text) | SimpleValue::AnyUri(text) => Some(text),
                _ => None,
            },
            Self::Untyped(_) => None,
        }
    }

    /// The text of a value that compares as a string against untyped values: an `xs:string` or
    /// an untyped value.
    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            Self::Untyped(text) => Some(text),
            Self::Typed(_) => self.string(),
        }
    }

    /// The value of an `xs:boolean`, `None` for any other type.
    pub(crate) fn boolean(&self) -> Option<bool> {
        match self {
            Self::Typed(value) => match value.value() {
                SimpleValue::Boolean(value) => Some(*value),
                _ => None,
            },
            Self::Untyped(_) => None,
        }
    }

    /// The value of an `xs:QName` or of one of the two binary types, which have `eq` and `ne`
    /// only, `None` for any other type.
    pub(crate) fn name_or_binary(&self) -> Option<&SimpleValue> {
        match self {
            Self::Typed(value) => match value.value() {
                value @ (SimpleValue::QName(_)
                | SimpleValue::HexBinary(_)
                | SimpleValue::Base64Binary(_)) => Some(value),
                _ => None,
            },
            Self::Untyped(_) => None,
        }
    }

    /// The effective boolean value of a single value, `None` for a type that has none.
    pub(crate) fn effective_boolean(&self) -> Option<bool> {
        self.text()
            .map(|text| !text.is_empty())
            .or_else(|| self.boolean())
            .or_else(|| self.number().map(Number::is_true))
    }

    /// `self` as an item of `target`, as far as the function conversion rules reach.
    pub(crate) fn promote(self, target: AtomicType) -> Result<AtomicValue, EvalError> {
        match (&self, target) {
            (Self::Untyped(_), target) if target != AtomicType::UntypedAtomic => self.cast(target),
            (_, AtomicType::BuiltIn(BuiltInType::Double)) if self.is_numeric() => self.cast(target),
            (_, AtomicType::BuiltIn(BuiltInType::Float))
                if matches!(self.number(), Some(Number::Integer(_) | Number::Decimal(_))) =>
            {
                self.cast(target)
            }
            (_, AtomicType::BuiltIn(BuiltInType::String))
                if self.atomic_type() == AtomicType::BuiltIn(BuiltInType::AnyUri) =>
            {
                self.cast(target)
            }
            _ => Ok(self),
        }
    }

    /// Converts the value to the type `target`, which is neither `xs:string` nor the type of the
    /// value. A type derived from a primitive type gets the value of its primitive type first,
    /// and its facets are checked on the text of it.
    fn convert(&self, target: BuiltInType) -> Result<AtomicValue, EvalError> {
        let to = AtomicType::BuiltIn(target);
        let Some(primitive) = primitive_of(to) else {
            return Err(Self::unsupported(target));
        };
        if cast_of(self.atomic_type(), to) == Some(Cast::Never) {
            return Err(Self::not_castable(self, target));
        }

        let value = match self {
            Self::Untyped(text) => return Self::from_lexical(text, target),
            Self::Typed(value) => match value.value() {
                SimpleValue::String(text) => return Self::from_lexical(text, target),
                _ => value,
            },
        };
        let AtomicType::BuiltIn(primitive) = primitive else {
            return Err(Self::unsupported(target));
        };
        let converted = match primitive {
            BuiltInType::String => Self::from(self.to_string()),
            _ => Self::convert_value(value, primitive)?,
        };

        if primitive == target {
            Ok(converted)
        } else {
            Self::from_lexical(&converted.to_string(), target)
        }
    }

    /// Converts a value that is no string to the primitive type `target`.
    fn convert_value(value: &TypedValue, target: BuiltInType) -> Result<AtomicValue, EvalError> {
        match value.value() {
            SimpleValue::Boolean(value) => {
                Self::from(i64::from(*value)).cast(AtomicType::BuiltIn(target))
            }
            SimpleValue::Integer(value) => Self::from_integer(value, target),
            SimpleValue::Decimal(value) => Self::from_decimal(value, target),
            SimpleValue::Float(value) => Self::from_float(*value, target),
            SimpleValue::Double(value) => Self::from_double(*value, target),
            SimpleValue::DateTime(value) => Self::from_date_time(value, target),
            SimpleValue::Duration(value) => Self::from_duration(value, target),
            SimpleValue::HexBinary(value) => Self::from_binary(&value.0, target),
            SimpleValue::Base64Binary(value) => Self::from_binary(&value.0, target),
            SimpleValue::String(_)
            | SimpleValue::AnyUri(_)
            | SimpleValue::QName(_)
            | SimpleValue::Notation(_)
            | SimpleValue::List(_) => Err(Self::not_castable(&Self::Typed(value.clone()), target)),
        }
    }

    /// Casts the lexical form `text` to `target`. Whitespace around it is trimmed, a form that is
    /// not valid for the type is `FORG0001`.
    fn from_lexical(text: &str, target: BuiltInType) -> Result<Self, EvalError> {
        TypedValue::parse(target, text, |_| None)
            .map(Self::Typed)
            .map_err(|error| match error {
                DataTypeError::NotSupported => Self::limit_error(text, target),
                DataTypeError::Invalid | DataTypeError::UnknownPrefix => {
                    AtomicType::BuiltIn(target).invalid(text)
                }
            })
    }

    /// The error for a valid text beyond a limit: a decimal whose integer part is out of range
    /// is `FOAR0002`, one that has more digits than it keeps is `FOCA0006`, and an integer has
    /// too many digits. A date or a duration with more than 9 fraction digits of a second is
    /// `FOCA0006`, otherwise its year or its length is out of range: `FODT0001` and `FODT0002`.
    pub(super) fn limit_error(text: &str, target: BuiltInType) -> EvalError {
        let trimmed = text.trim_matches(XML_WHITESPACE);
        let integer = trimmed
            .split_once('.')
            .map_or(trimmed, |(integer, _)| integer);
        let fraction = trimmed.split_once('.').map_or("", |(_, fraction)| fraction);
        let fraction_digits = fraction.chars().take_while(char::is_ascii_digit).count();
        let is_duration = matches!(
            target,
            BuiltInType::Duration | BuiltInType::YearMonthDuration | BuiltInType::DayTimeDuration
        );

        if is_duration || target.date_time_kind().is_some() {
            return if fraction_digits > 9 {
                EvalError::new(
                    "FOCA0006",
                    format!("`{text}` has more than 9 fraction digits"),
                )
            } else if is_duration {
                EvalError::new("FODT0002", format!("`{text}` is out of range"))
            } else {
                EvalError::new("FODT0001", format!("`{text}` is out of range"))
            };
        }

        if target != BuiltInType::Decimal {
            EvalError::new("FOCA0003", format!("`{text}` is out of range"))
        } else if format!("{integer}.0").parse::<Decimal>().is_ok() {
            EvalError::new(
                "FOCA0006",
                format!("`{text}` has more significant digits than xs:decimal can hold"),
            )
        } else {
            EvalError::new("FOAR0002", format!("`{text}` is out of range"))
        }
    }

    fn from_integer(value: &Integer, target: BuiltInType) -> Result<Self, EvalError> {
        match target {
            BuiltInType::Integer => Ok(Self::from(value.clone())),
            BuiltInType::Float => Self::from_lexical(&value.to_string(), BuiltInType::Float),
            BuiltInType::Decimal => Decimal::try_from(value)
                .map(Self::from)
                .map_err(|_| EvalError::new("FOCA0001", "integer is out of range for xs:decimal")),
            BuiltInType::Double => Ok(Self::from(value.to_f64())),
            BuiltInType::Boolean => Ok(Self::from(!value.is_zero())),
            _ => Err(Self::not_castable(&Self::from(value.clone()), target)),
        }
    }

    fn from_decimal(value: &Decimal, target: BuiltInType) -> Result<Self, EvalError> {
        match target {
            BuiltInType::Decimal => Ok(Self::from(*value)),
            BuiltInType::Float => Self::from_lexical(&value.to_string(), BuiltInType::Float),
            BuiltInType::Integer => Ok(Self::from(value.truncate())),
            BuiltInType::Double => Ok(Self::from(value.to_f64())),
            BuiltInType::Boolean => Ok(Self::from(!value.is_zero())),
            _ => Err(Self::not_castable(&Self::from(*value), target)),
        }
    }

    fn from_float(value: f32, target: BuiltInType) -> Result<Self, EvalError> {
        match target {
            BuiltInType::Double => Ok(Self::from(f64::from(value))),
            BuiltInType::Decimal | BuiltInType::Integer | BuiltInType::Boolean => {
                Self::from_double(f64::from(value), target)
            }
            _ => Err(Self::not_castable(&Self::from(value), target)),
        }
    }

    fn from_double(value: f64, target: BuiltInType) -> Result<Self, EvalError> {
        match target {
            BuiltInType::Double => Ok(Self::from(value)),
            BuiltInType::Float if value.is_nan() => Ok(Self::from(f32::NAN)),
            BuiltInType::Float if value.is_infinite() => Ok(Self::from(if value < 0.0 {
                f32::NEG_INFINITY
            } else {
                f32::INFINITY
            })),
            BuiltInType::Float => Self::from_lexical(&value.to_string(), BuiltInType::Float),
            BuiltInType::Integer | BuiltInType::Decimal if !value.is_finite() => {
                Err(EvalError::new(
                    "FOCA0002",
                    format!(
                        "NaN and infinity cannot be converted to xs:{}",
                        target.name()
                    ),
                ))
            }
            BuiltInType::Integer => Integer::try_from(value)
                .map(Self::from)
                .map_err(|_| EvalError::new("FOCA0003", "double is out of range for xs:integer")),
            BuiltInType::Decimal => Decimal::try_from(value)
                .map(Self::from)
                .map_err(|_| EvalError::new("FOCA0001", "double is out of range for xs:decimal")),
            BuiltInType::Boolean => Ok(Self::from(value.abs() > 0.0)),
            _ => Err(Self::not_castable(&Self::from(value), target)),
        }
    }

    /// The binary value of `bytes` as `target`, which is one of the two binary types.
    fn from_binary(bytes: &[u8], target: BuiltInType) -> Result<Self, EvalError> {
        let bytes = bytes.to_vec();

        match target {
            BuiltInType::HexBinary => Ok(Self::Typed(TypedValue::from(HexBinary(bytes)))),
            BuiltInType::Base64Binary => Ok(Self::Typed(TypedValue::from(Base64Binary(bytes)))),
            _ => Err(EvalError::new(
                "XPTY0004",
                format!("a binary value cannot be cast to xs:{}", target.name()),
            )),
        }
    }

    /// `XPST0080` for the two types no value is cast to, `XPST0051` for any other type the
    /// evaluator does not know.
    fn unsupported(target: BuiltInType) -> EvalError {
        let code = match target {
            BuiltInType::Notation | BuiltInType::AnyAtomicType => "XPST0080",
            _ => "XPST0051",
        };

        EvalError::new(
            code,
            format!("the type xs:{} is not supported", target.name()),
        )
    }
}

impl PartialEq for AtomicValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Typed(l), Self::Typed(r)) => l.type_() == r.type_() && l == r,
            (Self::Untyped(l), Self::Untyped(r)) => l == r,
            (Self::Typed(_), Self::Untyped(_)) | (Self::Untyped(_), Self::Typed(_)) => false,
        }
    }
}

impl Display for AtomicValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Typed(value) => value.fmt(f),
            Self::Untyped(text) => f.write_str(text),
        }
    }
}

impl From<TypedValue> for AtomicValue {
    fn from(value: TypedValue) -> Self {
        Self::Typed(value)
    }
}

impl From<Integer> for AtomicValue {
    fn from(value: Integer) -> Self {
        Self::Typed(TypedValue::from(value))
    }
}

impl From<Decimal> for AtomicValue {
    fn from(value: Decimal) -> Self {
        Self::Typed(TypedValue::from(value))
    }
}

impl From<i64> for AtomicValue {
    /// An `xs:integer`, the type of every integer the evaluator calculates.
    fn from(value: i64) -> Self {
        Self::from(Integer::from(value))
    }
}

impl From<f32> for AtomicValue {
    fn from(value: f32) -> Self {
        Self::Typed(TypedValue::from(value))
    }
}

impl From<f64> for AtomicValue {
    fn from(value: f64) -> Self {
        Self::Typed(TypedValue::from(value))
    }
}

impl From<bool> for AtomicValue {
    fn from(value: bool) -> Self {
        Self::Typed(TypedValue::from(value))
    }
}

impl From<String> for AtomicValue {
    fn from(value: String) -> Self {
        Self::Typed(TypedValue::from(value))
    }
}
