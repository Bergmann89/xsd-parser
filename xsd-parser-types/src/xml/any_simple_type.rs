#![allow(missing_docs)]

use std::borrow::Cow;
use std::fmt::Display;

#[cfg(feature = "num")]
use num::{BigInt, BigRational, BigUint};

use super::{NamespacesShared, QName};

#[cfg(feature = "num")]
pub type Decimal = BigRational;

#[cfg(not(feature = "num"))]
pub type Decimal = f64;

#[cfg(feature = "num")]
pub type Integer = BigInt;

#[cfg(not(feature = "num"))]
pub type Integer = isize;

#[cfg(feature = "num")]
pub type Unsigned = BigUint;

#[cfg(not(feature = "num"))]
pub type Unsigned = usize;

#[cfg(feature = "base64")]
type Base64Binary = crate::xml::Base64Binary;

#[cfg(not(feature = "base64"))]
type Base64Binary = crate::xml::Base64String;

/// Type that represents an `xs:anySimpleType` value.
#[derive(Debug, Clone)]
pub enum AnySimpleType {
    String(String),
    Boolean(bool),

    Float(f32),
    Double(f64),
    Decimal(Decimal),

    Duration(String),
    DateTime(String),
    Time(String),
    Date(String),
    GYearMonth(String),
    GYear(String),
    GMonthDay(String),
    GMonth(String),
    GDay(String),

    HexBinary(Vec<u8>),
    Base64Binary(Base64Binary),

    AnyURI(String),
    QName(QName),
    Notation(String),

    Integer(Integer),
    PositiveInteger(Unsigned),
    NegativeInteger(Integer),
    NonNegativeInteger(Unsigned),
    NonPositiveInteger(Integer),

    Long(i64),
    Int(i32),
    Short(i16),
    Byte(i8),

    UnsignedLong(u64),
    UnsignedInt(u32),
    UnsignedShort(u16),
    UnsignedByte(u8),

    NormalizedString(String),
    Token(String),
    Language(String),
    NmToken(String),
    Name(String),
    NcName(String),
    Id(String),
    IdRef(String),
    Entity(String),

    NmTokens(Vec<String>),
    IdRefs(Vec<String>),
    Entities(Vec<String>),

    Unknown {
        /// Type of the value stored in `content`, if it was specified in the XML.
        type_: Option<QName>,

        /// Actual content of the value, as a string.
        content: String,

        /// Namespaces that were in scope when the value was parsed, which may be
        /// needed to resolve the `type_` if it is present.
        namespaces: NamespacesShared<'static>,
    },
}

impl AnySimpleType {
    /// Converts the value to a string, which can be used for serialization.
    ///
    /// If the value is of a type that has a specific string representation
    /// (e.g. `boolean`, `integer`, etc.), it will be converted to that representation.
    /// Otherwise, the original string content will be returned.
    #[must_use]
    pub fn to_str(&self) -> Cow<'_, str> {
        use AnySimpleType as S;

        match self {
            S::Boolean(x) => Cow::Owned(x.to_string()),

            S::Float(x) => Cow::Owned(x.to_string()),
            S::Double(x) => Cow::Owned(x.to_string()),
            S::Decimal(x) => Cow::Owned(x.to_string()),

            S::String(x)
            | S::Duration(x)
            | S::DateTime(x)
            | S::Time(x)
            | S::Date(x)
            | S::GYearMonth(x)
            | S::GYear(x)
            | S::GMonthDay(x)
            | S::GMonth(x)
            | S::GDay(x)
            | S::AnyURI(x)
            | S::Notation(x)
            | S::NormalizedString(x)
            | S::Token(x)
            | S::Language(x)
            | S::NmToken(x)
            | S::Name(x)
            | S::NcName(x)
            | S::Id(x)
            | S::IdRef(x)
            | S::Entity(x)
            | S::Unknown { content: x, .. } => Cow::Borrowed(x),

            S::HexBinary(x) => Cow::Owned(x.iter().fold(String::new(), |mut s, b| {
                use std::fmt::Write;
                let _ = write!(s, "{b:02X}");
                s
            })),
            S::Base64Binary(x) => Cow::Owned(format_base64_binary(x)),
            S::QName(x) => Cow::Owned(x.to_string()),

            S::Integer(x) => Cow::Owned(x.to_string()),
            S::PositiveInteger(x) => Cow::Owned(x.to_string()),
            S::NegativeInteger(x) => Cow::Owned(x.to_string()),
            S::NonNegativeInteger(x) => Cow::Owned(x.to_string()),
            S::NonPositiveInteger(x) => Cow::Owned(x.to_string()),

            S::Long(x) => Cow::Owned(x.to_string()),
            S::Int(x) => Cow::Owned(x.to_string()),
            S::Short(x) => Cow::Owned(x.to_string()),
            S::Byte(x) => Cow::Owned(x.to_string()),

            S::UnsignedLong(x) => Cow::Owned(x.to_string()),
            S::UnsignedInt(x) => Cow::Owned(x.to_string()),
            S::UnsignedShort(x) => Cow::Owned(x.to_string()),
            S::UnsignedByte(x) => Cow::Owned(x.to_string()),

            S::NmTokens(x) => Cow::Owned(format_vec(x)),
            S::IdRefs(x) => Cow::Owned(format_vec(x)),
            S::Entities(x) => Cow::Owned(format_vec(x)),
        }
    }

    /// Create an [`AnySimpleType::Base64Binary`] value from the base64 encoded `s`.
    ///
    /// The text is only checked and decoded with the feature `base64`, without it
    /// every text is accepted. Returns `None` if the text is rejected.
    #[must_use]
    pub fn from_base64_str(s: &str) -> Option<Self> {
        parse_base64_binary(s).map(Self::Base64Binary)
    }
}

#[inline]
#[cfg(feature = "base64")]
fn format_base64_binary(bytes: &[u8]) -> String {
    use base64::{prelude::BASE64_STANDARD, Engine};

    BASE64_STANDARD.encode(bytes)
}

#[inline]
#[cfg(not(feature = "base64"))]
fn format_base64_binary(s: &str) -> String {
    s.to_string()
}

#[inline]
#[cfg(feature = "base64")]
fn parse_base64_binary(bytes: &str) -> Option<Base64Binary> {
    use base64::{prelude::BASE64_STANDARD, Engine};

    Some(BASE64_STANDARD.decode(bytes).ok()?.into())
}

#[inline]
#[cfg(not(feature = "base64"))]
#[allow(clippy::unnecessary_wraps)]
fn parse_base64_binary(s: &str) -> Option<Base64Binary> {
    Some(s.to_string().into())
}

fn format_vec<X: Display>(items: &[X]) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}
