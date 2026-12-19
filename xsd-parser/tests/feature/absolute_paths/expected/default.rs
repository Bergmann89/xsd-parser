pub type AsMut = TestType;
pub type AsRef = TestType;
pub type Box = TestType;
pub type Clone = TestType;
pub type Copy = TestType;
pub type Debug = TestType;
pub type Default = TestType;
pub type Drop = TestType;
pub type Eq = TestType;
pub type Fn = TestType;
pub type FnMut = TestType;
pub type FnOnce = TestType;
pub type From = TestType;
pub type FromIterator = TestType;
pub type Into = TestType;
pub type IntoIterator = TestType;
pub type Iterator = TestType;
pub type Option = TestType;
pub type Ord = TestType;
pub type PartialEq = TestType;
pub type PartialOrd = TestType;
pub type Result = TestType;
pub type Send = TestType;
pub type Sized = TestType;
pub type String = TestType;
pub type Sync = TestType;
#[derive(Debug)]
pub struct TestType(pub ::std::string::String);
impl TestType {
    pub fn new(
        inner: ::std::string::String,
    ) -> ::core::result::Result<Self, ::xsd_parser_runtime::facets::ValidateError> {
        Self::validate_value(&inner)?;
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> ::std::string::String {
        self.0
    }
    pub fn validate_value(
        value: &::std::string::String,
    ) -> ::core::result::Result<(), ::xsd_parser_runtime::facets::ValidateError> {
        if !value.is_empty() {
            return Err(::xsd_parser_runtime::facets::ValidateError::MaxLength(
                0usize,
            ));
        }
        Ok(())
    }
}
impl ::core::convert::From<TestType> for ::std::string::String {
    fn from(value: TestType) -> ::std::string::String {
        value.0
    }
}
impl ::core::convert::TryFrom<::std::string::String> for TestType {
    type Error = ::xsd_parser_runtime::facets::ValidateError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::core::result::Result<Self, ::xsd_parser_runtime::facets::ValidateError> {
        Self::new(value)
    }
}
impl ::core::ops::Deref for TestType {
    type Target = ::std::string::String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
pub type ToString = TestType;
pub type TryFrom = TestType;
pub type TryInto = TestType;
pub type Unpin = TestType;
pub type Vec = TestType;
#[derive(Debug, Default)]
pub struct EntitiesType(pub ::std::vec::Vec<EntityType>);
pub type EntityType = NcNameType;
pub type IdType = NcNameType;
pub type IdrefType = NcNameType;
#[derive(Debug, Default)]
pub struct IdrefsType(pub ::std::vec::Vec<IdrefType>);
pub type NcNameType = NameType;
pub type NmtokenType = TokenType;
#[derive(Debug, Default)]
pub struct NmtokensType(pub ::std::vec::Vec<NmtokenType>);
pub type NotationType = TokenType;
pub type NameType = TokenType;
pub type QNameType = TokenType;
pub type AnySimpleType = ::std::string::String;
#[derive(Debug)]
pub struct AnyType;
pub type AnyUriType = TokenType;
pub type Base64BinaryType = ::xsd_parser_runtime::xml::Base64String;
pub type BooleanType = ::core::primitive::bool;
pub type ByteType = ::core::primitive::i8;
pub type DateType = TokenType;
pub type DateTimeType = TokenType;
pub type DecimalType = ::core::primitive::f64;
pub type DoubleType = ::core::primitive::f64;
pub type DurationType = TokenType;
pub type FloatType = ::core::primitive::f32;
pub type GDayType = TokenType;
pub type GMonthType = TokenType;
pub type GMonthDayType = TokenType;
pub type GYearType = TokenType;
pub type GYearMonthType = TokenType;
pub type HexBinaryType = ::xsd_parser_runtime::xml::HexString;
pub type IntType = ::core::primitive::i32;
pub type IntegerType = ::core::primitive::i32;
pub type LanguageType = TokenType;
pub type LongType = ::core::primitive::i64;
pub type NegativeIntegerType = ::core::primitive::isize;
pub type NonNegativeIntegerType = ::core::primitive::usize;
pub type NonPositiveIntegerType = ::core::primitive::isize;
pub type NormalizedStringType = ::xsd_parser_runtime::xml::NormalizedString;
pub type PositiveIntegerType = ::core::primitive::usize;
pub type ShortType = ::core::primitive::i16;
pub type StringType = ::std::string::String;
pub type TimeType = TokenType;
pub type TokenType = ::xsd_parser_runtime::xml::Token;
pub type UnsignedByteType = ::core::primitive::u8;
pub type UnsignedIntType = ::core::primitive::u32;
pub type UnsignedLongType = ::core::primitive::u64;
pub type UnsignedShortType = ::core::primitive::u16;
