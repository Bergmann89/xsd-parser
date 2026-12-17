use std::borrow::Cow;

use crate::misc::is_xml_whitespace;

use super::DateTimeKind;

/// A built-in type of XSD 1.1, from `xs:anySimpleType` down to the derived types.
///
/// `xs:anyType` and `xs:error` have no values and are not in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltInType {
    /// `xs:anySimpleType`
    AnySimpleType,
    /// `xs:anyAtomicType`, which has no values of its own
    AnyAtomicType,

    /// `xs:string`
    String,
    /// `xs:boolean`
    Boolean,
    /// `xs:decimal`
    Decimal,
    /// `xs:float`
    Float,
    /// `xs:double`
    Double,
    /// `xs:duration`
    Duration,
    /// `xs:dateTime`
    DateTime,
    /// `xs:time`
    Time,
    /// `xs:date`
    Date,
    /// `xs:gYearMonth`
    GYearMonth,
    /// `xs:gYear`
    GYear,
    /// `xs:gMonthDay`
    GMonthDay,
    /// `xs:gMonth`
    GMonth,
    /// `xs:gDay`
    GDay,
    /// `xs:hexBinary`
    HexBinary,
    /// `xs:base64Binary`
    Base64Binary,
    /// `xs:anyURI`
    AnyUri,
    /// `xs:QName`
    QName,
    /// `xs:NOTATION`
    Notation,

    /// `xs:normalizedString`
    NormalizedString,
    /// `xs:token`
    Token,
    /// `xs:language`
    Language,
    /// `xs:NMTOKEN`
    NmToken,
    /// `xs:NMTOKENS`
    NmTokens,
    /// `xs:Name`
    Name,
    /// `xs:NCName`
    NcName,
    /// `xs:ID`
    Id,
    /// `xs:IDREF`
    IdRef,
    /// `xs:IDREFS`
    IdRefs,
    /// `xs:ENTITY`
    Entity,
    /// `xs:ENTITIES`
    Entities,

    /// `xs:integer`
    Integer,
    /// `xs:nonPositiveInteger`
    NonPositiveInteger,
    /// `xs:negativeInteger`
    NegativeInteger,
    /// `xs:long`
    Long,
    /// `xs:int`
    Int,
    /// `xs:short`
    Short,
    /// `xs:byte`
    Byte,
    /// `xs:nonNegativeInteger`
    NonNegativeInteger,
    /// `xs:unsignedLong`
    UnsignedLong,
    /// `xs:unsignedInt`
    UnsignedInt,
    /// `xs:unsignedShort`
    UnsignedShort,
    /// `xs:unsignedByte`
    UnsignedByte,
    /// `xs:positiveInteger`
    PositiveInteger,

    /// `xs:yearMonthDuration`
    YearMonthDuration,
    /// `xs:dayTimeDuration`
    DayTimeDuration,
    /// `xs:dateTimeStamp`
    DateTimeStamp,
}

/// How white space in the text of a value is handled before the text is checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WhiteSpace {
    /// The text is kept.
    Preserve,
    /// Tab, line feed and carriage return become a space.
    Replace,
    /// As [`Replace`](Self::Replace), then the white space around the text is removed and every
    /// run of spaces becomes one.
    Collapse,
}

impl WhiteSpace {
    /// Handles the white space of `text` as the variant says.
    pub(super) fn apply(self, text: &str) -> Cow<'_, str> {
        match self {
            Self::Preserve => Cow::Borrowed(text),
            Self::Replace => Self::replace(text),
            Self::Collapse => Self::collapse(text),
        }
    }

    /// Replaces every tab, line feed and carriage return by a space.
    fn replace(text: &str) -> Cow<'_, str> {
        if text.contains(['\t', '\n', '\r']) {
            Cow::Owned(text.replace(['\t', '\n', '\r'], " "))
        } else {
            Cow::Borrowed(text)
        }
    }

    /// Replaces white space as [`replace`](Self::replace), removes it around the text and merges
    /// every run of spaces into one.
    fn collapse(text: &str) -> Cow<'_, str> {
        let collapsed = text.split(is_xml_whitespace).filter(|x| !x.is_empty());
        let mut words = collapsed.clone();

        match (words.next(), words.next()) {
            (Some(word), None) if word.len() == text.len() => Cow::Borrowed(text),
            _ => Cow::Owned(collapsed.collect::<Vec<_>>().join(" ")),
        }
    }
}

/// What the specification says about a type. The order of the rows is the order of the
/// variants of [`BuiltInType`].
struct Entry {
    type_: BuiltInType,
    name: &'static str,
    base: Option<BuiltInType>,
    item: Option<BuiltInType>,
    whitespace: WhiteSpace,
    min: Option<i128>,
    max: Option<i128>,
}

impl Entry {
    const fn new(
        type_: BuiltInType,
        name: &'static str,
        base: Option<BuiltInType>,
        whitespace: WhiteSpace,
    ) -> Self {
        Self {
            type_,
            name,
            base,
            item: None,
            whitespace,
            min: None,
            max: None,
        }
    }

    const fn list(type_: BuiltInType, name: &'static str, item: BuiltInType) -> Self {
        let base = Some(BuiltInType::AnySimpleType);

        Self {
            item: Some(item),
            ..Self::new(type_, name, base, WhiteSpace::Collapse)
        }
    }

    const fn signed(self, min: i64, max: i64) -> Self {
        Self {
            min: Some(min as i128),
            max: Some(max as i128),
            ..self
        }
    }

    const fn unsigned(self, max: u64) -> Self {
        Self {
            min: Some(0),
            max: Some(max as i128),
            ..self
        }
    }

    const fn at_most(self, max: i128) -> Self {
        Self {
            max: Some(max),
            ..self
        }
    }

    const fn at_least(self, min: i128) -> Self {
        Self {
            min: Some(min),
            ..self
        }
    }
}

const TABLE_LEN: usize = 49;

const TABLE: [Entry; TABLE_LEN] = {
    use BuiltInType as T;
    use WhiteSpace::{Collapse, Preserve, Replace};

    let atomic = Some(T::AnyAtomicType);
    let string = Some(T::String);
    let token = Some(T::Token);
    let name = Some(T::Name);
    let nc_name = Some(T::NcName);
    let integer = Some(T::Integer);
    let non_negative = Some(T::NonNegativeInteger);

    [
        Entry::new(T::AnySimpleType, "anySimpleType", None, Preserve),
        Entry::new(
            T::AnyAtomicType,
            "anyAtomicType",
            Some(T::AnySimpleType),
            Preserve,
        ),
        Entry::new(T::String, "string", atomic, Preserve),
        Entry::new(T::Boolean, "boolean", atomic, Collapse),
        Entry::new(T::Decimal, "decimal", atomic, Collapse),
        Entry::new(T::Float, "float", atomic, Collapse),
        Entry::new(T::Double, "double", atomic, Collapse),
        Entry::new(T::Duration, "duration", atomic, Collapse),
        Entry::new(T::DateTime, "dateTime", atomic, Collapse),
        Entry::new(T::Time, "time", atomic, Collapse),
        Entry::new(T::Date, "date", atomic, Collapse),
        Entry::new(T::GYearMonth, "gYearMonth", atomic, Collapse),
        Entry::new(T::GYear, "gYear", atomic, Collapse),
        Entry::new(T::GMonthDay, "gMonthDay", atomic, Collapse),
        Entry::new(T::GMonth, "gMonth", atomic, Collapse),
        Entry::new(T::GDay, "gDay", atomic, Collapse),
        Entry::new(T::HexBinary, "hexBinary", atomic, Collapse),
        Entry::new(T::Base64Binary, "base64Binary", atomic, Collapse),
        Entry::new(T::AnyUri, "anyURI", atomic, Collapse),
        Entry::new(T::QName, "QName", atomic, Collapse),
        Entry::new(T::Notation, "NOTATION", atomic, Collapse),
        Entry::new(T::NormalizedString, "normalizedString", string, Replace),
        Entry::new(T::Token, "token", Some(T::NormalizedString), Collapse),
        Entry::new(T::Language, "language", token, Collapse),
        Entry::new(T::NmToken, "NMTOKEN", token, Collapse),
        Entry::list(T::NmTokens, "NMTOKENS", T::NmToken),
        Entry::new(T::Name, "Name", token, Collapse),
        Entry::new(T::NcName, "NCName", name, Collapse),
        Entry::new(T::Id, "ID", nc_name, Collapse),
        Entry::new(T::IdRef, "IDREF", nc_name, Collapse),
        Entry::list(T::IdRefs, "IDREFS", T::IdRef),
        Entry::new(T::Entity, "ENTITY", nc_name, Collapse),
        Entry::list(T::Entities, "ENTITIES", T::Entity),
        Entry::new(T::Integer, "integer", Some(T::Decimal), Collapse),
        Entry::new(
            T::NonPositiveInteger,
            "nonPositiveInteger",
            integer,
            Collapse,
        )
        .at_most(0),
        Entry::new(
            T::NegativeInteger,
            "negativeInteger",
            Some(T::NonPositiveInteger),
            Collapse,
        )
        .at_most(-1),
        Entry::new(T::Long, "long", integer, Collapse).signed(i64::MIN, i64::MAX),
        Entry::new(T::Int, "int", Some(T::Long), Collapse).signed(i32::MIN as i64, i32::MAX as i64),
        Entry::new(T::Short, "short", Some(T::Int), Collapse)
            .signed(i16::MIN as i64, i16::MAX as i64),
        Entry::new(T::Byte, "byte", Some(T::Short), Collapse)
            .signed(i8::MIN as i64, i8::MAX as i64),
        Entry::new(
            T::NonNegativeInteger,
            "nonNegativeInteger",
            integer,
            Collapse,
        )
        .at_least(0),
        Entry::new(T::UnsignedLong, "unsignedLong", non_negative, Collapse).unsigned(u64::MAX),
        Entry::new(
            T::UnsignedInt,
            "unsignedInt",
            Some(T::UnsignedLong),
            Collapse,
        )
        .unsigned(u32::MAX as u64),
        Entry::new(
            T::UnsignedShort,
            "unsignedShort",
            Some(T::UnsignedInt),
            Collapse,
        )
        .unsigned(u16::MAX as u64),
        Entry::new(
            T::UnsignedByte,
            "unsignedByte",
            Some(T::UnsignedShort),
            Collapse,
        )
        .unsigned(u8::MAX as u64),
        Entry::new(
            T::PositiveInteger,
            "positiveInteger",
            non_negative,
            Collapse,
        )
        .at_least(1),
        Entry::new(
            T::YearMonthDuration,
            "yearMonthDuration",
            Some(T::Duration),
            Collapse,
        ),
        Entry::new(
            T::DayTimeDuration,
            "dayTimeDuration",
            Some(T::Duration),
            Collapse,
        ),
        Entry::new(
            T::DateTimeStamp,
            "dateTimeStamp",
            Some(T::DateTime),
            Collapse,
        ),
    ]
};

impl DateTimeKind {
    /// Returns the built-in type of the values of this kind.
    #[must_use]
    pub fn built_in_type(self) -> BuiltInType {
        match self {
            Self::DateTime => BuiltInType::DateTime,
            Self::Date => BuiltInType::Date,
            Self::Time => BuiltInType::Time,
            Self::GYearMonth => BuiltInType::GYearMonth,
            Self::GYear => BuiltInType::GYear,
            Self::GMonthDay => BuiltInType::GMonthDay,
            Self::GMonth => BuiltInType::GMonth,
            Self::GDay => BuiltInType::GDay,
        }
    }
}

impl BuiltInType {
    /// Returns the local name of the type in the XSD namespace.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.entry().name
    }

    /// Returns the type with the local name `name` in the XSD namespace.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::all().find(|x| x.name() == name)
    }

    /// Returns the type this type is derived from, or `None` for `xs:anySimpleType`, whose
    /// base `xs:anyType` has no values.
    #[must_use]
    pub fn base(self) -> Option<Self> {
        self.entry().base
    }

    /// Returns the type of the items of a list type.
    #[must_use]
    pub fn item(self) -> Option<Self> {
        self.entry().item
    }

    /// Returns how white space in the text of a value is handled.
    #[must_use]
    pub fn whitespace(self) -> WhiteSpace {
        self.entry().whitespace
    }

    /// Returns the kind of date or time of the eight date and time types, `None` for every
    /// other type, also for `xs:dateTimeStamp`.
    #[must_use]
    pub fn date_time_kind(self) -> Option<DateTimeKind> {
        use DateTimeKind as K;

        match self {
            Self::DateTime => Some(K::DateTime),
            Self::Date => Some(K::Date),
            Self::Time => Some(K::Time),
            Self::GYearMonth => Some(K::GYearMonth),
            Self::GYear => Some(K::GYear),
            Self::GMonthDay => Some(K::GMonthDay),
            Self::GMonth => Some(K::GMonth),
            Self::GDay => Some(K::GDay),
            _ => None,
        }
    }

    /// Returns `true` if the type is `other` or derived from it, directly or in several steps.
    #[must_use]
    pub fn is_derived_from(self, other: Self) -> bool {
        self == other || self.base().is_some_and(|x| x.is_derived_from(other))
    }

    /// The smallest value of an integer type that has a lower bound.
    pub(super) fn minimum(self) -> Option<i128> {
        self.entry().min
    }

    /// The largest value of an integer type that has an upper bound.
    pub(super) fn maximum(self) -> Option<i128> {
        self.entry().max
    }

    fn entry(self) -> &'static Entry {
        &TABLE[self as usize]
    }

    fn all() -> impl Iterator<Item = Self> {
        TABLE.iter().map(|x| x.type_)
    }
}

#[cfg(test)]
mod tests {
    use crate::misc::Namespace;

    use super::super::{DataTypeError, TypedValue};
    use super::{BuiltInType, WhiteSpace, TABLE, TABLE_LEN};

    use BuiltInType as T;

    #[test]
    fn lists_every_type_as_the_specification_does() {
        assert_eq!(SPECIFICATION.len(), TABLE_LEN);

        for (name, base, item, whitespace) in SPECIFICATION {
            let type_ = BuiltInType::from_name(name).expect(name);

            assert_eq!(type_.name(), name);
            assert_eq!(type_.base().map(BuiltInType::name), base, "base of {name}");
            assert_eq!(type_.item().map(BuiltInType::name), item, "item of {name}");
            assert_eq!(type_.whitespace(), whitespace, "white space of {name}");
        }
        assert_eq!(BuiltInType::from_name("anyType"), None);
        assert_eq!(BuiltInType::from_name("Integer"), None);
    }

    #[test]
    fn keeps_the_table_in_the_order_of_the_variants() {
        for (index, entry) in TABLE.iter().enumerate() {
            assert_eq!(entry.type_ as usize, index, "{}", entry.name);
            assert_eq!(entry.type_.entry().name, entry.name);
        }
    }

    #[test]
    fn follows_the_base_types() {
        assert!(T::Byte.is_derived_from(T::Byte));
        assert!(T::Byte.is_derived_from(T::Integer));
        assert!(T::Byte.is_derived_from(T::Decimal));
        assert!(T::Byte.is_derived_from(T::AnyAtomicType));
        assert!(T::Byte.is_derived_from(T::AnySimpleType));
        assert!(!T::Integer.is_derived_from(T::Byte));
        assert!(!T::Byte.is_derived_from(T::String));
        assert!(!T::UnsignedByte.is_derived_from(T::Long));
        assert!(T::DayTimeDuration.is_derived_from(T::Duration));
        assert!(T::DateTimeStamp.is_derived_from(T::DateTime));
        assert!(!T::NmTokens.is_derived_from(T::AnyAtomicType));
        assert!(T::NmTokens.is_derived_from(T::AnySimpleType));
    }

    #[test]
    fn has_valid_and_invalid_texts_for_every_type() {
        for entry in &TABLE {
            let type_ = entry.type_;

            assert!(
                type_ == T::AnyAtomicType || VALID.iter().any(|x| x.0 == type_),
                "no valid text for {}",
                entry.name
            );
            assert!(
                ACCEPTS_EVERY_TEXT.contains(&type_) || INVALID.iter().any(|x| x.0 == type_),
                "no invalid text for {}",
                entry.name
            );
        }
        assert!(INVALID.iter().any(|x| x.0 == T::AnyAtomicType));
    }

    #[test]
    fn reads_and_writes_valid_texts() {
        for &(type_, text, written) in VALID {
            let value = TypedValue::parse(type_, text, names);

            assert_eq!(
                value.as_ref().map(ToString::to_string),
                Ok(written.to_string()),
                "{type_:?} {text:?}"
            );
            assert_eq!(value.map(|x| x.type_()), Ok(type_));
        }
    }

    #[test]
    fn reads_back_the_text_it_writes() {
        for &(type_, text, _) in VALID {
            let value = TypedValue::parse(type_, text, names).expect("a valid text");
            let again =
                TypedValue::parse(type_, &value.to_string(), names).expect("the written text");

            assert_eq!(again.type_(), type_, "{type_:?} {text:?}");
            assert_eq!(again, value, "{type_:?} {text:?}");
        }
    }

    #[test]
    fn rejects_invalid_texts() {
        for &(type_, text) in INVALID {
            assert_eq!(
                TypedValue::parse(type_, text, names).map(|x| x.to_string()),
                Err(DataTypeError::Invalid),
                "{type_:?} {text:?}"
            );
        }
    }

    #[test]
    fn limits_each_type_with_a_limit() {
        let digits = |x: usize| "9".repeat(x);
        // type, last text that parses, first text beyond
        let table = [
            (T::Integer, digits(10_000), digits(10_001)),
            (
                T::Decimal,
                format!("0.{}", digits(28)),
                format!("0.{}", digits(29)),
            ),
            (
                T::Decimal,
                "79228162514264337593543950335".into(),
                "79228162514264337593543950336".into(),
            ),
            (
                T::DateTime,
                "9999-12-31T23:59:59.999999999-14:00".into(),
                "10000-01-01T00:00:00".into(),
            ),
            (
                T::DateTime,
                "9999-12-31T23:59:59.9".into(),
                "9999-12-31T24:00:00".into(),
            ),
            (
                T::DateTime,
                "-9999-01-01T00:00:00".into(),
                "-10000-01-01T00:00:00".into(),
            ),
            (
                T::DateTime,
                "2000-01-01T00:00:00.123456789".into(),
                "2000-01-01T00:00:00.1234567891".into(),
            ),
            (
                T::Duration,
                "P768614336404564650Y7M".into(),
                "P768614336404564650Y8M".into(),
            ),
            (
                T::Duration,
                "PT9223372036854775807S".into(),
                "PT9223372036854775808S".into(),
            ),
            (
                T::UnsignedLong,
                "18446744073709551615".into(),
                "18446744073709551616".into(),
            ),
        ];

        for (type_, last, first_beyond) in table {
            assert!(
                TypedValue::parse(type_, &last, names).is_ok(),
                "{type_:?} {last}"
            );
            let result = TypedValue::parse(type_, &first_beyond, names).map(|x| x.to_string());
            let expected = if type_ == T::UnsignedLong {
                DataTypeError::Invalid
            } else {
                DataTypeError::NotSupported
            };

            assert_eq!(result, Err(expected), "{type_:?} {first_beyond}");
        }
    }

    #[test]
    fn reports_a_limit_only_for_a_text_in_the_range_of_the_type() {
        use DataTypeError::{Invalid, NotSupported};

        let digits = "9".repeat(10_001);
        let negative = format!("-{digits}");
        // type, text, error
        let table = [
            (T::Integer, digits.as_str(), NotSupported),
            (T::Integer, negative.as_str(), NotSupported),
            (T::Byte, digits.as_str(), Invalid),
            (T::Byte, negative.as_str(), Invalid),
            (T::UnsignedByte, negative.as_str(), Invalid),
            (T::NegativeInteger, digits.as_str(), Invalid),
            (T::NegativeInteger, negative.as_str(), NotSupported),
            (T::NonPositiveInteger, digits.as_str(), Invalid),
            (T::NonPositiveInteger, negative.as_str(), NotSupported),
            (T::PositiveInteger, negative.as_str(), Invalid),
            (T::PositiveInteger, digits.as_str(), NotSupported),
            (T::NonNegativeInteger, negative.as_str(), Invalid),
            (T::NonNegativeInteger, digits.as_str(), NotSupported),
            (T::DateTimeStamp, "10000-01-01T00:00:00", Invalid),
            (T::DateTimeStamp, "-10000-01-01T00:00:00.5", Invalid),
            (T::DateTimeStamp, "10000-01-01T00:00:00Z", NotSupported),
            (T::DateTimeStamp, "10000-01-01T00:00:00-14:00", NotSupported),
            (T::YearMonthDuration, "PT9223372036854775808S", Invalid),
            (T::YearMonthDuration, "P768614336404564651Y", NotSupported),
            (T::DayTimeDuration, "P768614336404564651Y", Invalid),
            (T::DayTimeDuration, "PT9223372036854775808S", NotSupported),
            (T::Duration, "P768614336404564651Y", NotSupported),
        ];

        for (type_, text, error) in table {
            assert_eq!(
                TypedValue::parse(type_, text, names).map(|x| x.to_string()),
                Err(error),
                "{type_:?} {:.30}",
                text
            );
        }
    }

    #[test]
    fn resolves_the_prefix_of_a_name() {
        for type_ in [T::QName, T::Notation] {
            let prefixed = TypedValue::parse(type_, " a:b ", names).expect("a name");
            let default = TypedValue::parse(type_, "b", |x| {
                (x.is_empty()).then(|| Namespace::new(&b"urn:d"[..]))
            })
            .expect("a name");
            let none = TypedValue::parse(type_, "b", |_| None).expect("a name");

            assert_eq!(prefixed.to_string(), "a:b");
            assert_eq!(default.to_string(), "b");
            assert_eq!(none.to_string(), "b");
            assert_eq!(
                TypedValue::parse(type_, "b", |_| Some(Namespace::EMPTY)).as_ref(),
                Ok(&none)
            );
            assert_ne!(default, none);
            assert_eq!(
                TypedValue::parse(type_, "x:b", names).map(|x| x.to_string()),
                Err(DataTypeError::UnknownPrefix)
            );
        }
    }

    fn names(prefix: &str) -> Option<Namespace> {
        matches!(prefix, "a" | "c" | "\u{e4}").then(|| Namespace::new(&b"urn:x"[..]))
    }

    /// name, base, item, white space of every type, as listed in the specification
    const SPECIFICATION: [(&str, Option<&str>, Option<&str>, WhiteSpace); 49] = {
        use WhiteSpace::{Collapse, Preserve, Replace};

        [
            ("anySimpleType", None, None, Preserve),
            ("anyAtomicType", Some("anySimpleType"), None, Preserve),
            ("string", Some("anyAtomicType"), None, Preserve),
            ("boolean", Some("anyAtomicType"), None, Collapse),
            ("decimal", Some("anyAtomicType"), None, Collapse),
            ("float", Some("anyAtomicType"), None, Collapse),
            ("double", Some("anyAtomicType"), None, Collapse),
            ("duration", Some("anyAtomicType"), None, Collapse),
            ("dateTime", Some("anyAtomicType"), None, Collapse),
            ("time", Some("anyAtomicType"), None, Collapse),
            ("date", Some("anyAtomicType"), None, Collapse),
            ("gYearMonth", Some("anyAtomicType"), None, Collapse),
            ("gYear", Some("anyAtomicType"), None, Collapse),
            ("gMonthDay", Some("anyAtomicType"), None, Collapse),
            ("gMonth", Some("anyAtomicType"), None, Collapse),
            ("gDay", Some("anyAtomicType"), None, Collapse),
            ("hexBinary", Some("anyAtomicType"), None, Collapse),
            ("base64Binary", Some("anyAtomicType"), None, Collapse),
            ("anyURI", Some("anyAtomicType"), None, Collapse),
            ("QName", Some("anyAtomicType"), None, Collapse),
            ("NOTATION", Some("anyAtomicType"), None, Collapse),
            ("normalizedString", Some("string"), None, Replace),
            ("token", Some("normalizedString"), None, Collapse),
            ("language", Some("token"), None, Collapse),
            ("NMTOKEN", Some("token"), None, Collapse),
            ("NMTOKENS", Some("anySimpleType"), Some("NMTOKEN"), Collapse),
            ("Name", Some("token"), None, Collapse),
            ("NCName", Some("Name"), None, Collapse),
            ("ID", Some("NCName"), None, Collapse),
            ("IDREF", Some("NCName"), None, Collapse),
            ("IDREFS", Some("anySimpleType"), Some("IDREF"), Collapse),
            ("ENTITY", Some("NCName"), None, Collapse),
            ("ENTITIES", Some("anySimpleType"), Some("ENTITY"), Collapse),
            ("integer", Some("decimal"), None, Collapse),
            ("nonPositiveInteger", Some("integer"), None, Collapse),
            (
                "negativeInteger",
                Some("nonPositiveInteger"),
                None,
                Collapse,
            ),
            ("long", Some("integer"), None, Collapse),
            ("int", Some("long"), None, Collapse),
            ("short", Some("int"), None, Collapse),
            ("byte", Some("short"), None, Collapse),
            ("nonNegativeInteger", Some("integer"), None, Collapse),
            ("unsignedLong", Some("nonNegativeInteger"), None, Collapse),
            ("unsignedInt", Some("unsignedLong"), None, Collapse),
            ("unsignedShort", Some("unsignedInt"), None, Collapse),
            ("unsignedByte", Some("unsignedShort"), None, Collapse),
            (
                "positiveInteger",
                Some("nonNegativeInteger"),
                None,
                Collapse,
            ),
            ("yearMonthDuration", Some("duration"), None, Collapse),
            ("dayTimeDuration", Some("duration"), None, Collapse),
            ("dateTimeStamp", Some("dateTime"), None, Collapse),
        ]
    };

    /// The types without a text that is no value of them.
    const ACCEPTS_EVERY_TEXT: [BuiltInType; 5] = [
        T::AnySimpleType,
        T::String,
        T::NormalizedString,
        T::Token,
        T::AnyUri,
    ];

    /// type, text, the value written back
    const VALID: &[(BuiltInType, &str, &str)] = &[
        (T::AnySimpleType, " a\tb ", " a\tb "),
        (T::String, " a\tb\n", " a\tb\n"),
        (T::NormalizedString, "a\tb\nc\r", "a b c "),
        (T::Token, "  a \t b  ", "a b"),
        (T::Language, "en-US", "en-US"),
        (T::Language, "de", "de"),
        (T::NmToken, "a:b.c-1", "a:b.c-1"),
        (T::NmToken, "1", "1"),
        (T::NmTokens, "a  b\nc", "a b c"),
        (T::NmTokens, "a", "a"),
        (T::Name, "a:b", "a:b"),
        (T::Name, "_x1.y-z", "_x1.y-z"),
        (T::NcName, "a.b-c", "a.b-c"),
        (T::NcName, "\u{e4}\u{3b1}", "\u{e4}\u{3b1}"),
        (T::Id, "id1", "id1"),
        (T::IdRef, "id1", "id1"),
        (T::IdRefs, "a b", "a b"),
        (T::Entity, "e1", "e1"),
        (T::Entities, "e1 e2", "e1 e2"),
        (T::AnyUri, "  http://x/y z  ", "http://x/y z"),
        (T::AnyUri, "", ""),
        (T::Boolean, "true", "true"),
        (T::Boolean, "1", "true"),
        (T::Boolean, " 0 ", "false"),
        (T::Boolean, "false", "false"),
        (T::Decimal, "1.50", "1.5"),
        (T::Decimal, "-0", "0"),
        (T::Decimal, "+.5", "0.5"),
        (T::Decimal, " 5. ", "5"),
        (T::Float, "1", "1"),
        (T::Float, "-1.5e3", "-1500"),
        (T::Float, "INF", "INF"),
        (T::Float, "+INF", "INF"),
        (T::Float, "-INF", "-INF"),
        (T::Float, "NaN", "NaN"),
        (T::Float, ".5", "0.5"),
        (T::Float, "5.", "5"),
        (T::Float, "1E6", "1.0E6"),
        (T::Float, "999999", "999999"),
        (T::Float, "-0", "-0"),
        (T::Float, "1e1000", "INF"),
        (T::Float, "0.0000001", "1.0E-7"),
        (T::Float, "16777217", "1.6777216E7"),
        (T::Double, "1e6", "1.0E6"),
        (T::Double, "999999", "999999"),
        (T::Double, "5.0", "5"),
        (T::Double, "-0e0", "-0"),
        (T::Double, "0.000001", "0.000001"),
        (T::Double, "123456789012", "1.23456789012E11"),
        (T::Double, "+INF", "INF"),
        (T::Double, "NaN", "NaN"),
        (T::Double, "1e1000", "INF"),
        (T::Double, "-1e-1000", "-0"),
        (T::Duration, "P1Y2M3DT4H5M6.5S", "P1Y2M3DT4H5M6.5S"),
        (T::Duration, "-P0D", "PT0S"),
        (T::YearMonthDuration, "P1Y2M", "P1Y2M"),
        (T::YearMonthDuration, "-P13M", "-P1Y1M"),
        (T::YearMonthDuration, "P0M", "P0M"),
        (T::DayTimeDuration, "P1DT2H", "P1DT2H"),
        (T::DayTimeDuration, "PT36H", "P1DT12H"),
        (T::DayTimeDuration, "PT1M", "PT1M"),
        (T::DayTimeDuration, "PT0S", "PT0S"),
        (T::DateTime, "2000-01-01T00:00:00Z", "2000-01-01T00:00:00Z"),
        (T::DateTime, "2000-01-01T24:00:00", "2000-01-02T00:00:00"),
        (T::DateTime, "0000-01-01T00:00:00", "0000-01-01T00:00:00"),
        (
            T::DateTimeStamp,
            "2000-01-01T00:00:00+01:00",
            "2000-01-01T00:00:00+01:00",
        ),
        (T::Time, "24:00:00", "00:00:00"),
        (T::Time, "13:20:00.50-05:00", "13:20:00.5-05:00"),
        (T::Date, "2000-02-29", "2000-02-29"),
        (T::Date, "-0004-02-29+14:00", "-0004-02-29+14:00"),
        (T::GYearMonth, "2000-02", "2000-02"),
        (T::GYear, "0000", "0000"),
        (T::GMonthDay, "--02-29", "--02-29"),
        (T::GMonth, "--12", "--12"),
        (T::GDay, "---31", "---31"),
        (T::HexBinary, "0a0B", "0A0B"),
        (T::HexBinary, "", ""),
        (T::Base64Binary, "YQ==", "YQ=="),
        (T::Base64Binary, "YW Jj", "YWJj"),
        (T::Base64Binary, "YQ= =", "YQ=="),
        (T::Base64Binary, "", ""),
        (T::QName, "a:b", "a:b"),
        (T::QName, "\u{e4}:\u{f6}", "\u{e4}:\u{f6}"),
        (T::QName, "\u{f6}", "\u{f6}"),
        (T::QName, " b ", "b"),
        (T::Notation, "a:b", "a:b"),
        (T::Notation, "\u{e4}:\u{f6}", "\u{e4}:\u{f6}"),
        (T::Notation, "b", "b"),
        (T::Integer, "007", "7"),
        (T::Integer, "-0", "0"),
        (T::Integer, "+5", "5"),
        (T::NonPositiveInteger, "-0", "0"),
        (T::NonPositiveInteger, "-5", "-5"),
        (T::NegativeInteger, "-1", "-1"),
        (T::Long, "9223372036854775807", "9223372036854775807"),
        (T::Long, "-9223372036854775808", "-9223372036854775808"),
        (T::Int, "2147483647", "2147483647"),
        (T::Int, "-2147483648", "-2147483648"),
        (T::Short, "32767", "32767"),
        (T::Short, "-32768", "-32768"),
        (T::Byte, "127", "127"),
        (T::Byte, "-128", "-128"),
        (T::NonNegativeInteger, "0", "0"),
        (T::NonNegativeInteger, "+7", "7"),
        (
            T::UnsignedLong,
            "18446744073709551615",
            "18446744073709551615",
        ),
        (T::UnsignedInt, "4294967295", "4294967295"),
        (T::UnsignedShort, "65535", "65535"),
        (T::UnsignedByte, "255", "255"),
        (T::UnsignedByte, "0", "0"),
        (T::PositiveInteger, "1", "1"),
        (
            T::PositiveInteger,
            "100000000000000000000",
            "100000000000000000000",
        ),
    ];

    /// type, text that is no value of the type
    const INVALID: &[(BuiltInType, &str)] = &[
        (T::AnyAtomicType, ""),
        (T::AnyAtomicType, "a"),
        (T::Language, ""),
        (T::Language, "toolongword1"),
        (T::Language, "en_US"),
        (T::Language, "-en"),
        (T::Language, "en-"),
        (T::Language, "e n"),
        (T::NmToken, ""),
        (T::NmToken, "a b"),
        (T::NmToken, "a,b"),
        (T::NmToken, "<a>"),
        (T::NmTokens, ""),
        (T::NmTokens, " "),
        (T::NmTokens, "a,b"),
        (T::Name, ""),
        (T::Name, "1a"),
        (T::Name, "a b"),
        (T::Name, "-a"),
        (T::NcName, ""),
        (T::NcName, "a:b"),
        (T::NcName, "1a"),
        (T::Id, "a:b"),
        (T::Id, "1"),
        (T::IdRef, "a:b"),
        (T::IdRef, ""),
        (T::IdRefs, ""),
        (T::IdRefs, "a 1"),
        (T::Entity, "a b"),
        (T::Entity, ""),
        (T::Entities, "a:b"),
        (T::Entities, ""),
        (T::Boolean, "TRUE"),
        (T::Boolean, "yes"),
        (T::Boolean, ""),
        (T::Boolean, "2"),
        (T::Boolean, "true false"),
        (T::Decimal, "1e3"),
        (T::Decimal, ""),
        (T::Decimal, "."),
        (T::Decimal, "INF"),
        (T::Decimal, "1,5"),
        (T::Float, "inf"),
        (T::Float, "Infinity"),
        (T::Float, "nan"),
        (T::Float, "1_000"),
        (T::Float, "1e"),
        (T::Float, "e5"),
        (T::Float, "0x10"),
        (T::Float, "+-1"),
        (T::Float, ""),
        (T::Float, "."),
        (T::Float, "1 2"),
        (T::Float, "--INF"),
        (T::Double, "inf"),
        (T::Double, "-infinity"),
        (T::Double, "NAN"),
        (T::Double, "1_000"),
        (T::Double, "1e+"),
        (T::Double, "1.2.3"),
        (T::Double, ""),
        (T::Duration, "P"),
        (T::Duration, "PT"),
        (T::Duration, "P1M1Y"),
        (T::Duration, "1Y"),
        (T::YearMonthDuration, "P1D"),
        (T::YearMonthDuration, "PT1H"),
        (T::YearMonthDuration, "P1Y1D"),
        (T::YearMonthDuration, "P"),
        (T::DayTimeDuration, "P1Y"),
        (T::DayTimeDuration, "P1M"),
        (T::DayTimeDuration, "P1M1D"),
        (T::DayTimeDuration, "PT"),
        (T::DateTime, "2000-01-01 00:00:00"),
        (T::DateTime, "2000-01-01T00:00:00+14:30"),
        (T::DateTime, "2000-01-01T24:00:01"),
        (T::DateTime, "2001-02-29T00:00:00"),
        (T::DateTime, "2000-1-1T00:00:00"),
        (T::DateTimeStamp, "2000-01-01T00:00:00"),
        (T::DateTimeStamp, "2000-01-01 00:00:00Z"),
        (T::Time, "24:00:01"),
        (T::Time, "12:00"),
        (T::Time, "12:00:00+14:30"),
        (T::Date, "2001-02-29"),
        (T::Date, "2000-01-01+14:30"),
        (T::Date, "2000-01-01T00:00:00"),
        (T::GYearMonth, "2000-13"),
        (T::GYearMonth, "2000"),
        (T::GYear, "99"),
        (T::GYear, "2000-01"),
        (T::GMonthDay, "--02-30"),
        (T::GMonthDay, "--13-01"),
        (T::GMonth, "--13"),
        (T::GMonth, "--12--"),
        (T::GDay, "---32"),
        (T::GDay, "---00"),
        (T::HexBinary, "0"),
        (T::HexBinary, "0g"),
        (T::HexBinary, "0x0a"),
        (T::HexBinary, "0a 0b"),
        (T::HexBinary, "-0"),
        (T::Base64Binary, "YR=="),
        (T::Base64Binary, "YQ="),
        (T::Base64Binary, "Y"),
        (T::Base64Binary, "!!!!"),
        (T::Base64Binary, "=YQ"),
        (T::Base64Binary, "YWJj="),
        (T::Base64Binary, "YQ==YQ=="),
        (T::QName, ":b"),
        (T::QName, "a:"),
        (T::QName, "a:b:c"),
        (T::QName, "1a"),
        (T::QName, "a b"),
        (T::QName, ""),
        (T::Notation, ":b"),
        (T::Notation, "a:b:c"),
        (T::Notation, ""),
        (T::Integer, "1.0"),
        (T::Integer, ""),
        (T::Integer, "1e3"),
        (T::Integer, "1_000"),
        (T::Integer, "0x10"),
        (T::Integer, "+"),
        (T::Integer, "1 2"),
        (T::NonPositiveInteger, "1"),
        (T::NegativeInteger, "0"),
        (T::NegativeInteger, "1"),
        (T::Long, "9223372036854775808"),
        (T::Long, "-9223372036854775809"),
        (T::Int, "2147483648"),
        (T::Int, "-2147483649"),
        (T::Short, "32768"),
        (T::Short, "-32769"),
        (T::Byte, "128"),
        (T::Byte, "-129"),
        (T::NonNegativeInteger, "-1"),
        (T::UnsignedLong, "18446744073709551616"),
        (T::UnsignedLong, "-1"),
        (T::UnsignedInt, "4294967296"),
        (T::UnsignedShort, "65536"),
        (T::UnsignedByte, "256"),
        (T::UnsignedByte, "-1"),
        (T::PositiveInteger, "0"),
        (T::PositiveInteger, "-1"),
    ];
}
