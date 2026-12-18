use std::cmp::Ordering;
use std::fmt::{Display, Formatter, Result as FmtResult, UpperExp};
use std::hash::{Hash, Hasher};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;

use crate::facets::{is_language, is_name, is_nc_name, is_nm_token, split_decimal};
use crate::misc::Namespace;
use crate::xml::{Base64Binary, HexBinary, QName};

use super::{BuiltInType, DataTypeError, DateTime, DateTimeKind, Decimal, Duration, Integer};

/// The value of a built-in type, by primitive type.
///
/// `==` and [`Hash`] mean "equal or identical" of XSD 1.1: `1` equals `1.0`, `NaN` equals
/// `NaN`, `-0` equals `0` and `P1Y` equals `P12M`. Values of different primitive types are
/// never equal: a `float` is no `double`, and a `string` is no `anyURI`. [`Integer`] and
/// [`Decimal`] are one primitive type and compare exactly. A list with one item equals the
/// item and has the same hash.
///
/// [`compare`](Self::compare) gives the order of XSD, which has no order for every type and
/// not for every pair. It returns `Equal` exactly if `==` holds, except for `NaN`, which has no
/// order. That exception is why there is no `PartialOrd`.
#[derive(Debug, Clone)]
pub enum SimpleValue {
    /// A string, also the value of the types derived from it.
    String(String),
    /// An `xs:anyURI`, which is any text.
    AnyUri(String),
    /// An `xs:boolean`.
    Boolean(bool),
    /// An `xs:integer` or a type derived from it.
    Integer(Integer),
    /// An `xs:decimal`.
    Decimal(Decimal),
    /// An `xs:float`.
    Float(f32),
    /// An `xs:double`.
    Double(f64),
    /// One of the eight date and time types.
    DateTime(DateTime),
    /// One of the three duration types.
    Duration(Duration),
    /// The decoded bytes of an `xs:hexBinary`.
    HexBinary(HexBinary),
    /// The decoded bytes of an `xs:base64Binary`.
    Base64Binary(Base64Binary),
    /// An `xs:QName`.
    QName(Box<QName>),
    /// An `xs:NOTATION`.
    Notation(Box<QName>),
    /// The items of `xs:NMTOKENS`, `xs:IDREFS` or `xs:ENTITIES`.
    List(Vec<TypedValue>),
}

/// A value and its built-in type, for example 5 as `xs:int`.
///
/// The fields are private, so the value always fits its type: it comes from
/// [`TypedValue::parse`] or from a `From` of a Rust type. `i8` to `i64` and `u8` to `u64` give
/// `xs:byte` to `xs:unsignedLong`, the larger and the machine-sized integers and an
/// [`Integer`] give `xs:integer`, a [`Decimal`] gives `xs:decimal`, `String` gives `xs:string`, and
/// [`HexBinary`] and [`Base64Binary`] give the types of their names.
///
/// `==`, [`Hash`] and [`compare`](Self::compare) are those of the [`SimpleValue`], the type does
/// not count: 5 as `xs:int` equals 5 as `xs:long`.
#[derive(Debug, Clone)]
pub struct TypedValue {
    type_: BuiltInType,
    value: SimpleValue,
}

impl SimpleValue {
    /// Returns the order of XSD, or `None` if there is none.
    ///
    /// The types without an order (strings, booleans, binary values, names, lists) are only
    /// `Equal` or have none.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Option<Ordering> {
        use SimpleValue as V;

        match (self, other) {
            (V::Integer(a), V::Integer(b)) => Some(a.cmp(b)),
            (V::Decimal(a), V::Decimal(b)) => Some(a.cmp(b)),
            (V::Integer(a), V::Decimal(b)) => Some(b.cmp_integer(a).reverse()),
            (V::Decimal(a), V::Integer(b)) => Some(a.cmp_integer(b)),
            (V::Float(a), V::Float(b)) => a.partial_cmp(b),
            (V::Double(a), V::Double(b)) => a.partial_cmp(b),
            (V::DateTime(a), V::DateTime(b)) => a.compare(b),
            (V::Duration(a), V::Duration(b)) => a.compare(b),
            (V::List(items), single) if items.len() == 1 => items.first()?.value.compare(single),
            (single, V::List(items)) if items.len() == 1 => single.compare(&items.first()?.value),
            _ => (self == other).then_some(Ordering::Equal),
        }
    }

    fn parse<F>(type_: BuiltInType, text: &str, names: &F) -> Result<Self, DataTypeError>
    where
        F: Fn(&str) -> Option<Namespace>,
    {
        use BuiltInType as T;

        let string = |valid: bool| {
            if valid {
                Ok(Self::String(text.to_owned()))
            } else {
                Err(DataTypeError::Invalid)
            }
        };

        if let Some(kind) = type_.date_time_kind() {
            return Self::parse_date_time(kind, text);
        }

        match type_ {
            T::AnySimpleType | T::String | T::NormalizedString | T::Token => {
                Ok(Self::String(text.to_owned()))
            }
            T::AnyAtomicType => Err(DataTypeError::Invalid),
            T::Language => string(is_language(text)),
            T::NmToken => string(is_nm_token(text)),
            T::Name => string(is_name(text)),
            T::NcName | T::Id | T::IdRef | T::Entity => string(is_nc_name(text)),
            T::AnyUri => Ok(Self::AnyUri(text.to_owned())),
            T::Boolean => Self::parse_boolean(text),
            T::Decimal => text.parse().map(Self::Decimal),
            T::Float => Self::parse_float(text),
            T::Double => Self::parse_double(text),
            T::Duration => text.parse().map(Self::Duration),
            T::YearMonthDuration => Self::parse_duration(text, has_no_time_designators),
            T::DayTimeDuration => Self::parse_duration(text, has_no_date_designators),
            T::DateTimeStamp => Self::parse_date_time_stamp(text),
            T::HexBinary => Self::parse_hex_binary(text),
            T::Base64Binary => Self::parse_base64_binary(text),
            T::QName => Self::parse_qname(text, names).map(Self::QName),
            T::Notation => Self::parse_qname(text, names).map(Self::Notation),
            T::NmTokens | T::IdRefs | T::Entities => Self::parse_list(type_, text),
            _ => Self::parse_integer(type_, text),
        }
    }

    fn parse_list(type_: BuiltInType, text: &str) -> Result<Self, DataTypeError> {
        let item = type_.item().ok_or(DataTypeError::Invalid)?;
        let items = text
            .split(' ')
            .map(|x| TypedValue::parse(item, x, |_| None))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self::List(items))
    }

    fn parse_integer(type_: BuiltInType, text: &str) -> Result<Self, DataTypeError> {
        let value = match text.parse::<Integer>() {
            Err(DataTypeError::NotSupported) => {
                let bounded = if text.starts_with('-') {
                    type_.minimum().is_some()
                } else {
                    type_.maximum().is_some()
                };

                return Err(if bounded {
                    DataTypeError::Invalid
                } else {
                    DataTypeError::NotSupported
                });
            }
            value => value?,
        };
        let below = type_.minimum().is_some_and(|x| value < Integer::from(x));
        let above = type_.maximum().is_some_and(|x| value > Integer::from(x));

        if below || above {
            Err(DataTypeError::Invalid)
        } else {
            Ok(Self::Integer(value))
        }
    }

    fn parse_boolean(text: &str) -> Result<Self, DataTypeError> {
        match text {
            "true" | "1" => Ok(Self::Boolean(true)),
            "false" | "0" => Ok(Self::Boolean(false)),
            _ => Err(DataTypeError::Invalid),
        }
    }

    fn parse_float(text: &str) -> Result<Self, DataTypeError> {
        check_float(text)?;

        text.parse()
            .map(Self::Float)
            .map_err(|_| DataTypeError::Invalid)
    }

    fn parse_double(text: &str) -> Result<Self, DataTypeError> {
        check_float(text)?;

        text.parse()
            .map(Self::Double)
            .map_err(|_| DataTypeError::Invalid)
    }

    fn parse_duration<F>(text: &str, has_form: F) -> Result<Self, DataTypeError>
    where
        F: Fn(&str) -> bool,
    {
        if has_form(text) {
            text.parse().map(Self::Duration)
        } else {
            Err(DataTypeError::Invalid)
        }
    }

    fn parse_date_time(kind: DateTimeKind, text: &str) -> Result<Self, DataTypeError> {
        DateTime::parse(kind, text).map(Self::DateTime)
    }

    fn parse_date_time_stamp(text: &str) -> Result<Self, DataTypeError> {
        match DateTime::parse(DateTimeKind::DateTime, text) {
            Ok(value) if value.offset_minutes().is_some() => Ok(Self::DateTime(value)),
            Ok(_) => Err(DataTypeError::Invalid),
            Err(DataTypeError::NotSupported) if !has_time_zone(text) => Err(DataTypeError::Invalid),
            Err(error) => Err(error),
        }
    }

    fn parse_hex_binary(text: &str) -> Result<Self, DataTypeError> {
        if !text.len().is_multiple_of(2) || !text.bytes().all(|x| x.is_ascii_hexdigit()) {
            return Err(DataTypeError::Invalid);
        }

        const_hex::decode(text)
            .map(|x| Self::HexBinary(HexBinary(x)))
            .map_err(|_| DataTypeError::Invalid)
    }

    fn parse_base64_binary(text: &str) -> Result<Self, DataTypeError> {
        let digits = text.replace(' ', "");

        STANDARD
            .decode(digits)
            .map(|x| Self::Base64Binary(Base64Binary(x)))
            .map_err(|_| DataTypeError::Invalid)
    }

    fn parse_qname<F>(text: &str, names: &F) -> Result<Box<QName>, DataTypeError>
    where
        F: Fn(&str) -> Option<Namespace>,
    {
        let (prefix, local) = match text.split_once(':') {
            Some((prefix, local)) => (Some(prefix), local),
            None => (None, text),
        };
        if prefix.is_some_and(|x| !is_nc_name(x)) || !is_nc_name(local) {
            return Err(DataTypeError::Invalid);
        }

        let prefix = prefix.unwrap_or_default();
        let namespace = names(prefix).filter(|x| !x.is_empty());
        if namespace.is_none() && !prefix.is_empty() {
            return Err(DataTypeError::UnknownPrefix);
        }

        let name = QName::from_bytes(text.as_bytes().to_vec());

        Ok(Box::new(match namespace {
            Some(namespace) => name.with_namespace(namespace),
            None => name,
        }))
    }
}

impl TypedValue {
    /// Returns the built-in type of the value.
    #[must_use]
    pub fn type_(&self) -> BuiltInType {
        self.type_
    }

    /// Returns the value.
    #[must_use]
    pub fn value(&self) -> &SimpleValue {
        &self.value
    }

    /// Makes a value of one of the duration types, `xs:duration`, `xs:yearMonthDuration` or
    /// `xs:dayTimeDuration`.
    ///
    /// # Errors
    ///
    /// Returns [`DataTypeError::Invalid`] if `type_` is no duration type, or the value has a
    /// part the type does not have: months for a day-time duration, a time for a year-month
    /// duration.
    pub fn from_duration(type_: BuiltInType, value: Duration) -> Result<Self, DataTypeError> {
        let fits = match type_ {
            BuiltInType::Duration => true,
            BuiltInType::YearMonthDuration => value == value.year_month_part(),
            BuiltInType::DayTimeDuration => value == value.day_time_part(),
            _ => false,
        };

        if fits {
            Ok(Self::new(type_, SimpleValue::Duration(value)))
        } else {
            Err(DataTypeError::Invalid)
        }
    }

    /// Returns the order of XSD, see [`SimpleValue::compare`].
    #[must_use]
    pub fn compare(&self, other: &Self) -> Option<Ordering> {
        self.value.compare(&other.value)
    }

    /// Handles the white space of `text`, checks its form and range, and returns the value.
    ///
    /// `names` gives the namespace bound to a prefix, and to the empty prefix the default
    /// namespace. Only `xs:QName` and `xs:NOTATION` use it, every other type ignores it. A
    /// name without a prefix is no error if there is no default namespace.
    ///
    /// # Errors
    ///
    /// Returns [`DataTypeError::Invalid`] if the text is no value of the type, also if it is
    /// outside the range of a derived type like `xs:byte`, or for `xs:anyAtomicType`, which has
    /// no values. Returns [`DataTypeError::NotSupported`] for a value beyond a limit of this
    /// crate, and [`DataTypeError::UnknownPrefix`] for a name with a prefix `names` does not
    /// know. A list has no limit of its own, its items are limited as the item type is.
    pub fn parse<F>(type_: BuiltInType, text: &str, names: F) -> Result<Self, DataTypeError>
    where
        F: Fn(&str) -> Option<Namespace>,
    {
        let text = type_.whitespace().apply(text);
        let value = SimpleValue::parse(type_, &text, &names)?;

        Ok(Self::new(type_, value))
    }

    pub(super) fn new(type_: BuiltInType, value: SimpleValue) -> Self {
        Self { type_, value }
    }
}

impl PartialEq for SimpleValue {
    fn eq(&self, other: &Self) -> bool {
        use SimpleValue as V;

        match (self, other) {
            (V::String(a), V::String(b)) | (V::AnyUri(a), V::AnyUri(b)) => a == b,
            (V::Boolean(a), V::Boolean(b)) => a == b,
            (V::HexBinary(a), V::HexBinary(b)) => a == b,
            (V::Base64Binary(a), V::Base64Binary(b)) => a == b,
            (V::QName(a), V::QName(b)) | (V::Notation(a), V::Notation(b)) => a == b,
            (V::List(a), V::List(b)) => a == b,
            (V::List(items), single) | (single, V::List(items)) if items.len() == 1 => {
                items.first().is_some_and(|x| x.value == *single)
            }
            (V::Integer(a), V::Integer(b)) => a == b,
            (V::Decimal(a), V::Decimal(b)) => a == b,
            (V::Integer(a), V::Decimal(b)) | (V::Decimal(b), V::Integer(a)) => {
                b.cmp_integer(a) == Ordering::Equal
            }
            (V::Float(a), V::Float(b)) => {
                a.partial_cmp(b) == Some(Ordering::Equal) || (a.is_nan() && b.is_nan())
            }
            (V::Double(a), V::Double(b)) => {
                a.partial_cmp(b) == Some(Ordering::Equal) || (a.is_nan() && b.is_nan())
            }
            (V::DateTime(a), V::DateTime(b)) => a == b,
            (V::Duration(a), V::Duration(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for SimpleValue {}

impl Hash for SimpleValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        use SimpleValue as V;

        match self {
            V::String(x) => (0u8, x).hash(state),
            V::AnyUri(x) => (1u8, x).hash(state),
            V::Boolean(x) => (2u8, x).hash(state),
            V::Integer(x) => (3u8, x).hash(state),
            V::Decimal(x) => match x.to_integer() {
                Some(x) => (3u8, x).hash(state),
                None => (3u8, x).hash(state),
            },
            V::Float(x) => (4u8, canonical_bits(f64::from(*x))).hash(state),
            V::Double(x) => (5u8, canonical_bits(*x)).hash(state),
            V::DateTime(x) => (6u8, x).hash(state),
            V::Duration(x) => (7u8, x).hash(state),
            V::HexBinary(x) => (8u8, x).hash(state),
            V::Base64Binary(x) => (9u8, x).hash(state),
            V::QName(x) => (10u8, x).hash(state),
            V::Notation(x) => (11u8, x).hash(state),
            V::List(items) => match items.as_slice() {
                [single] => single.value.hash(state),
                items => (12u8, items).hash(state),
            },
        }
    }
}

impl PartialEq for TypedValue {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for TypedValue {}

impl Hash for TypedValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Display for SimpleValue {
    /// Writes what `XPath` defines for a cast to `xs:string`: `1000` and not `1.0E3` for a
    /// double, `5` and not `5.0` for a decimal, `-0`, `INF`, and `Z` for `+00:00`. The text is
    /// valid in XSD too, but not always its canonical form. A name is written with the prefix
    /// it was read with.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        use SimpleValue as V;

        match self {
            V::String(x) | V::AnyUri(x) => f.write_str(x),
            V::Boolean(x) => x.fmt(f),
            V::Integer(x) => x.fmt(f),
            V::Decimal(x) => x.fmt(f),
            V::Float(x) => write_float(f, *x),
            V::Double(x) => write_float(f, *x),
            V::DateTime(x) => x.fmt(f),
            V::Duration(x) => x.fmt(f),
            V::HexBinary(x) => f.write_str(&const_hex::encode_upper(&x.0)),
            V::Base64Binary(x) => f.write_str(&STANDARD.encode(&x.0)),
            V::QName(x) | V::Notation(x) => x.fmt(f),
            V::List(items) => {
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        f.write_str(" ")?;
                    }
                    item.fmt(f)?;
                }

                Ok(())
            }
        }
    }
}

impl Display for TypedValue {
    /// Writes the value as [`SimpleValue`] does, except for zero of `xs:yearMonthDuration`,
    /// which is `P0M`.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match &self.value {
            SimpleValue::Duration(x)
                if x.is_zero() && self.type_ == BuiltInType::YearMonthDuration =>
            {
                f.write_str("P0M")
            }
            value => value.fmt(f),
        }
    }
}

macro_rules! impl_from_integer {
    ($($type:ty => $built_in:ident),*) => {
        $(
            impl From<$type> for TypedValue {
                fn from(value: $type) -> Self {
                    Self::new(BuiltInType::$built_in, SimpleValue::Integer(Integer::from(value)))
                }
            }
        )*
    };
}

impl_from_integer!(
    i8 => Byte, i16 => Short, i32 => Int, i64 => Long,
    u8 => UnsignedByte, u16 => UnsignedShort, u32 => UnsignedInt, u64 => UnsignedLong,
    i128 => Integer, u128 => Integer
);

impl From<isize> for TypedValue {
    fn from(value: isize) -> Self {
        Self::from(value as i128)
    }
}

impl From<usize> for TypedValue {
    fn from(value: usize) -> Self {
        Self::from(value as u128)
    }
}

impl From<Integer> for TypedValue {
    fn from(value: Integer) -> Self {
        Self::new(BuiltInType::Integer, SimpleValue::Integer(value))
    }
}

impl From<Decimal> for TypedValue {
    fn from(value: Decimal) -> Self {
        Self::new(BuiltInType::Decimal, SimpleValue::Decimal(value))
    }
}

impl From<String> for TypedValue {
    fn from(value: String) -> Self {
        Self::new(BuiltInType::String, SimpleValue::String(value))
    }
}

impl From<bool> for TypedValue {
    fn from(value: bool) -> Self {
        Self::new(BuiltInType::Boolean, SimpleValue::Boolean(value))
    }
}

impl From<HexBinary> for TypedValue {
    fn from(value: HexBinary) -> Self {
        Self::new(BuiltInType::HexBinary, SimpleValue::HexBinary(value))
    }
}

impl From<Base64Binary> for TypedValue {
    fn from(value: Base64Binary) -> Self {
        Self::new(BuiltInType::Base64Binary, SimpleValue::Base64Binary(value))
    }
}

impl From<DateTime> for TypedValue {
    /// The value of the type of its kind.
    fn from(value: DateTime) -> Self {
        Self::new(value.kind().built_in_type(), SimpleValue::DateTime(value))
    }
}

impl From<f32> for TypedValue {
    fn from(value: f32) -> Self {
        Self::new(BuiltInType::Float, SimpleValue::Float(value))
    }
}

impl From<f64> for TypedValue {
    fn from(value: f64) -> Self {
        Self::new(BuiltInType::Double, SimpleValue::Double(value))
    }
}

/// The bits of a number where all values that are equal have the same bits: `NaN` and `-0`.
fn canonical_bits(value: f64) -> u64 {
    if value.is_nan() {
        f64::NAN.to_bits()
    } else if value.partial_cmp(&0.0) == Some(Ordering::Equal) {
        0
    } else {
        value.to_bits()
    }
}

/// Writes a float or double as `XPath` does: `NaN`, `INF` and `-INF` by name, `0` and `-0`, an
/// absolute value from 1e-6 up to 1e6 plain, and any other value in scientific notation.
fn write_float<T>(f: &mut Formatter<'_>, value: T) -> FmtResult
where
    T: Copy + Display + UpperExp + Into<f64>,
{
    let wide: f64 = value.into();

    if wide.is_nan() {
        f.write_str("NaN")
    } else if wide.is_infinite() {
        f.write_str(if wide > 0.0 { "INF" } else { "-INF" })
    } else if wide.partial_cmp(&0.0) == Some(Ordering::Equal) {
        f.write_str(if wide.is_sign_negative() { "-0" } else { "0" })
    } else if (1e-6..1e6).contains(&wide.abs()) {
        write!(f, "{value}")
    } else {
        let text = format!("{value:E}");
        let (mantissa, exponent) = text.split_once('E').unwrap_or((&text, "0"));
        let point = if mantissa.contains('.') { "" } else { ".0" };

        write!(f, "{mantissa}{point}E{exponent}")
    }
}

/// `xs:yearMonthDuration` has no days and no time.
fn has_no_time_designators(text: &str) -> bool {
    !text.contains(['D', 'T'])
}

/// `xs:dayTimeDuration` has no years and no months, which are the ones before the `T`.
fn has_no_date_designators(text: &str) -> bool {
    !text
        .split('T')
        .next()
        .is_some_and(|x| x.contains(['Y', 'M']))
}

/// Checks the form of `xs:float` and `xs:double`: `INF`, `+INF`, `-INF`, `NaN`, or a decimal
/// with an optional exponent. Rust also accepts `inf`, `nan` and `infinity`, which are no
/// values of the types.
fn check_float(text: &str) -> Result<(), DataTypeError> {
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (text, None),
    };
    let exponent = exponent.map(|x| x.strip_prefix(['+', '-']).unwrap_or(x));
    let finite = split_decimal(mantissa).is_some()
        && exponent.is_none_or(|x| !x.is_empty() && x.bytes().all(|x| x.is_ascii_digit()));

    if finite || matches!(text, "NaN" | "INF" | "+INF" | "-INF") {
        Ok(())
    } else {
        Err(DataTypeError::Invalid)
    }
}

/// Returns `true` if a date or time text ends with a time zone: `Z`, `+hh:mm` or `-hh:mm`.
fn has_time_zone(text: &str) -> bool {
    text.ends_with('Z') || matches!(text.bytes().rev().nth(5), Some(b'+' | b'-'))
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    use crate::misc::Namespace;

    use crate::xml::{Base64Binary, HexBinary};

    use super::{BuiltInType, DataTypeError, Decimal, Integer, SimpleValue, TypedValue};

    use BuiltInType as T;
    use Ordering::{Equal, Greater, Less};

    macro_rules! assert_relation {
        ($table:expr) => {
            for (left_type, left, right_type, right, equal, order) in $table {
                let (a, b) = (parse(left_type, left), parse(right_type, right));
                let has_nan = [&a, &b].iter().any(|x| is_nan(x));

                assert_eq!(a == b, equal, "{left} == {right}");
                assert_eq!(b == a, equal, "{right} == {left}");
                assert_eq!(a.compare(&b), order, "{left} <=> {right}");
                assert_eq!(
                    b.compare(&a),
                    order.map(Ordering::reverse),
                    "{right} <=> {left}"
                );
                if !has_nan {
                    assert_eq!(order == Some(Equal), equal, "{left} <=> {right}");
                }
                if equal {
                    assert_eq!(hash_of(&a), hash_of(&b), "{left} and {right}");
                }
            }
        };
    }

    #[test]
    fn compares_numbers_exactly_across_integer_and_decimal() {
        let table = [
            (T::Integer, "1", T::Decimal, "1.0", true, Some(Equal)),
            (T::Integer, "-0", T::Decimal, "0.00", true, Some(Equal)),
            (T::Decimal, "1.5", T::Decimal, "1.50", true, Some(Equal)),
            (
                T::Decimal,
                "100000000000000000000",
                T::Integer,
                "100000000000000000000",
                true,
                Some(Equal),
            ),
            (
                T::Decimal,
                "100000000000000000000.5",
                T::Integer,
                "100000000000000000000",
                false,
                Some(Greater),
            ),
            (
                T::Integer,
                "100000000000000000000",
                T::Integer,
                "99999999999999999999",
                false,
                Some(Greater),
            ),
            (
                T::Integer,
                "-100000000000000000000",
                T::Decimal,
                "-79228162514264337593543950335",
                false,
                Some(Greater),
            ),
            (
                T::Integer,
                "100000000000000000000000000000000",
                T::Decimal,
                "79228162514264337593543950335",
                false,
                Some(Greater),
            ),
            (T::Integer, "2", T::Decimal, "2.5", false, Some(Less)),
            (T::Byte, "5", T::Long, "5", true, Some(Equal)),
            (T::UnsignedLong, "5", T::Int, "5", true, Some(Equal)),
            (T::PositiveInteger, "5", T::Decimal, "5", true, Some(Equal)),
        ];

        assert_relation!(table);
    }

    #[test]
    fn compares_floats_with_nan_equal_to_itself_and_without_order() {
        let table = [
            (T::Float, "NaN", T::Float, "NaN", true, None),
            (T::Double, "NaN", T::Double, "NaN", true, None),
            (T::Double, "NaN", T::Double, "1", false, None),
            (T::Float, "-0", T::Float, "0", true, Some(Equal)),
            (T::Double, "-0", T::Double, "0", true, Some(Equal)),
            (T::Double, "1.0E0", T::Double, "1", true, Some(Equal)),
            (T::Float, "INF", T::Float, "INF", true, Some(Equal)),
            (T::Float, "INF", T::Float, "1", false, Some(Greater)),
            (T::Double, "-INF", T::Double, "-1e300", false, Some(Less)),
            (T::Float, "1", T::Double, "1", false, None),
            (T::Integer, "5", T::Float, "5", false, None),
            (T::Decimal, "5", T::Double, "5", false, None),
        ];

        assert_relation!(table);
    }

    #[test]
    fn compares_values_of_different_primitive_types_as_different() {
        let table = [
            (T::String, "a", T::AnyUri, "a", false, None),
            (T::String, "a", T::String, "a", true, Some(Equal)),
            (T::String, "a", T::Token, "a", true, Some(Equal)),
            (T::String, "a", T::String, "b", false, None),
            (T::String, "1", T::Integer, "1", false, None),
            (T::Boolean, "true", T::Boolean, "1", true, Some(Equal)),
            (T::Boolean, "true", T::Boolean, "false", false, None),
            (T::HexBinary, "0a", T::HexBinary, "0A", true, Some(Equal)),
            (T::HexBinary, "0a", T::HexBinary, "0b", false, None),
            (
                T::Base64Binary,
                "YQ==",
                T::Base64Binary,
                "Y Q==",
                true,
                Some(Equal),
            ),
            (T::HexBinary, "61", T::Base64Binary, "YQ==", false, None),
            (T::QName, "a:b", T::Notation, "a:b", false, None),
        ];

        assert_relation!(table);
    }

    #[test]
    fn compares_durations_and_dates() {
        let table = [
            (T::Duration, "P1Y", T::Duration, "P12M", true, Some(Equal)),
            (T::Duration, "P1M", T::Duration, "P30D", false, None),
            (
                T::Duration,
                "P1Y",
                T::YearMonthDuration,
                "P12M",
                true,
                Some(Equal),
            ),
            (
                T::Duration,
                "PT24H",
                T::DayTimeDuration,
                "P1D",
                true,
                Some(Equal),
            ),
            (
                T::DayTimeDuration,
                "P1D",
                T::DayTimeDuration,
                "PT1S",
                false,
                Some(Greater),
            ),
            (
                T::DateTime,
                "2000-01-01T12:00:00Z",
                T::DateTime,
                "2000-01-01T13:00:00+01:00",
                true,
                Some(Equal),
            ),
            (
                T::DateTime,
                "2000-01-01T12:00:00Z",
                T::DateTime,
                "2000-01-01T12:00:00",
                false,
                None,
            ),
            (
                T::DateTime,
                "2000-01-01T12:00:00Z",
                T::DateTimeStamp,
                "2000-01-01T12:00:00Z",
                true,
                Some(Equal),
            ),
            (
                T::Date,
                "2000-01-01",
                T::DateTime,
                "2000-01-01T00:00:00",
                false,
                None,
            ),
            (T::GYear, "2000", T::GYear, "2001", false, Some(Less)),
            (
                T::Duration,
                "P1Y",
                T::DateTime,
                "2000-01-01T00:00:00",
                false,
                None,
            ),
        ];

        assert_relation!(table);
    }

    #[test]
    fn compares_lists_item_by_item_and_a_single_item_with_the_item() {
        let table = [
            (T::NmTokens, "a b", T::NmTokens, "a  b", true, Some(Equal)),
            (T::NmTokens, "a b", T::NmTokens, "b a", false, None),
            (T::NmTokens, "a b", T::NmTokens, "a", false, None),
            (T::NmTokens, "a", T::NmToken, "a", true, Some(Equal)),
            (T::IdRefs, "a", T::NcName, "a", true, Some(Equal)),
            (T::IdRefs, "a", T::NmTokens, "a", true, Some(Equal)),
            (T::NmTokens, "a", T::NmToken, "b", false, None),
            (T::NmTokens, "a", T::AnyUri, "a", false, None),
            (T::Entities, "a b", T::Entity, "a", false, None),
        ];

        assert_relation!(table);
    }

    #[test]
    fn compares_names_by_namespace_and_local_name() {
        let table = [
            (T::QName, "a:b", T::QName, "c:b", true, Some(Equal)),
            (T::QName, "a:b", T::QName, "a:c", false, None),
            (T::QName, "b", T::QName, "a:b", false, None),
            (T::QName, "b", T::QName, "b", true, Some(Equal)),
            (T::Notation, "a:b", T::Notation, "c:b", true, Some(Equal)),
        ];

        assert_relation!(table);
    }

    #[test]
    fn keeps_the_values_small() {
        assert_eq!(size_of::<SimpleValue>(), 32);
        assert_eq!(size_of::<TypedValue>(), 40);
    }

    #[test]
    fn keeps_the_type_of_a_value() {
        let value = parse(T::Byte, "5");

        assert_eq!(value.type_(), T::Byte);
        assert!(matches!(value.value(), SimpleValue::Integer(x) if x.to_i64() == Some(5)));
    }

    #[test]
    fn makes_typed_values_from_rust_types() {
        let table = [
            (TypedValue::from(-5i8), T::Byte, "-5"),
            (TypedValue::from(-5i16), T::Short, "-5"),
            (TypedValue::from(-5i32), T::Int, "-5"),
            (TypedValue::from(-5i64), T::Long, "-5"),
            (TypedValue::from(5u8), T::UnsignedByte, "5"),
            (TypedValue::from(5u16), T::UnsignedShort, "5"),
            (TypedValue::from(5u32), T::UnsignedInt, "5"),
            (
                TypedValue::from(u64::MAX),
                T::UnsignedLong,
                "18446744073709551615",
            ),
            (
                TypedValue::from(i128::MIN),
                T::Integer,
                "-170141183460469231731687303715884105728",
            ),
            (
                TypedValue::from(u128::MAX),
                T::Integer,
                "340282366920938463463374607431768211455",
            ),
            (TypedValue::from(-5isize), T::Integer, "-5"),
            (TypedValue::from(5usize), T::Integer, "5"),
            (TypedValue::from(Integer::from(7i64)), T::Integer, "7"),
            (TypedValue::from(Decimal::from(7i64)), T::Decimal, "7"),
            (TypedValue::from("a b".to_string()), T::String, "a b"),
            (TypedValue::from(true), T::Boolean, "true"),
            (TypedValue::from(1.5f32), T::Float, "1.5"),
            (TypedValue::from(1e7f64), T::Double, "1.0E7"),
        ];

        for (value, type_, text) in table {
            assert_eq!(value.type_(), type_, "{text}");
            assert_eq!(value.to_string(), text);
        }
        assert_eq!(TypedValue::from(5i8), TypedValue::from(5i64));
        assert_eq!(TypedValue::from(5u8), parse(T::Decimal, "5.0"));
    }

    #[test]
    fn dates_and_durations_get_the_type_they_fit() {
        for (type_, text) in [
            (T::DateTime, "2000-01-01T00:00:00"),
            (T::Date, "2000-01-01"),
            (T::Time, "10:00:00"),
            (T::GYearMonth, "2000-01"),
            (T::GYear, "2000"),
            (T::GMonthDay, "--01-01"),
            (T::GMonth, "--01"),
            (T::GDay, "---01"),
        ] {
            let value = parse(type_, text);
            let SimpleValue::DateTime(date) = value.value() else {
                panic!("a date or time");
            };

            assert_eq!(TypedValue::from(*date), value, "{text}");
            assert_eq!(TypedValue::from(*date).type_(), type_, "{text}");
            assert_eq!(type_.date_time_kind(), Some(date.kind()));
        }
        assert_eq!(T::DateTimeStamp.date_time_kind(), None);

        let table = [
            (T::Duration, "P1Y2DT3S", true),
            (T::YearMonthDuration, "P1Y2M", true),
            (T::YearMonthDuration, "P1DT3S", false),
            (T::DayTimeDuration, "P2DT3S", true),
            (T::DayTimeDuration, "P1Y", false),
            (T::String, "PT0S", false),
        ];
        for (type_, text, fits) in table {
            let SimpleValue::Duration(duration) = parse(T::Duration, text).value().clone() else {
                panic!("a duration");
            };

            assert_eq!(
                TypedValue::from_duration(type_, duration).map(|x| x.type_()),
                if fits {
                    Ok(type_)
                } else {
                    Err(DataTypeError::Invalid)
                },
                "{text} as {type_:?}"
            );
        }
    }

    #[test]
    fn binary_values_have_the_type_of_their_name() {
        let hex = TypedValue::from(HexBinary(vec![1, 2, 255]));
        let base64 = TypedValue::from(Base64Binary(vec![1, 2, 255]));

        assert_eq!(hex.type_(), T::HexBinary);
        assert_eq!(hex.to_string(), "0102FF");
        assert_eq!(hex, parse(T::HexBinary, "0102ff"));
        assert_eq!(base64.type_(), T::Base64Binary);
        assert_eq!(base64.to_string(), "AQL/");
        assert_eq!(base64, parse(T::Base64Binary, "AQL/"));
    }

    fn parse(type_: BuiltInType, text: &str) -> TypedValue {
        TypedValue::parse(type_, text, names).expect("a valid value")
    }

    fn names(prefix: &str) -> Option<Namespace> {
        matches!(prefix, "a" | "c").then(|| Namespace::new(&b"urn:x"[..]))
    }

    fn is_nan(value: &TypedValue) -> bool {
        matches!(value.value(), SimpleValue::Float(x) if x.is_nan())
            || matches!(value.value(), SimpleValue::Double(x) if x.is_nan())
    }

    fn hash_of(value: &TypedValue) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);

        hasher.finish()
    }
}
