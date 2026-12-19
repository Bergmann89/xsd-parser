use serde::{Deserialize, Serialize};
use xsd_parser_runtime::xml::{Base64String, HexString, NormalizedString, Token};
pub type ComplexContent = ComplexContentType;
#[derive(Debug, Deserialize, Serialize)]
pub struct ComplexContentType {
    #[serde(rename = "@lang")]
    pub lang: String,
    #[serde(rename = "Content")]
    pub content: String,
}
pub type SimpleContent = SimpleContentType;
#[derive(Debug, Deserialize, Serialize)]
pub struct SimpleContentType {
    #[serde(rename = "@lang")]
    pub lang: String,
    #[serde(default, rename = "$text")]
    pub content: String,
}
#[derive(Debug, Default, Deserialize, Serialize)]
pub struct EntitiesType(pub Vec<EntityType>);
pub type EntityType = Token;
pub type IdType = Token;
pub type IdrefType = Token;
#[derive(Debug, Default, Deserialize, Serialize)]
pub struct IdrefsType(pub Vec<IdrefType>);
pub type NcNameType = Token;
pub type NmtokenType = Token;
#[derive(Debug, Default, Deserialize, Serialize)]
pub struct NmtokensType(pub Vec<NmtokenType>);
pub type NotationType = Token;
pub type NameType = Token;
pub type QNameType = Token;
pub type AnySimpleType = String;
#[derive(Debug, Deserialize, Serialize)]
pub struct AnyType;
pub type AnyUriType = Token;
pub type Base64BinaryType = Base64String;
pub type BooleanType = bool;
pub type ByteType = i8;
pub type DateType = Token;
pub type DateTimeType = Token;
pub type DecimalType = f64;
pub type DoubleType = f64;
pub type DurationType = Token;
pub type FloatType = f32;
pub type GDayType = Token;
pub type GMonthType = Token;
pub type GMonthDayType = Token;
pub type GYearType = Token;
pub type GYearMonthType = Token;
pub type HexBinaryType = HexString;
pub type IntType = i32;
pub type IntegerType = i32;
pub type LanguageType = Token;
pub type LongType = i64;
pub type NegativeIntegerType = isize;
pub type NonNegativeIntegerType = usize;
pub type NonPositiveIntegerType = isize;
pub type NormalizedStringType = NormalizedString;
pub type PositiveIntegerType = usize;
pub type ShortType = i16;
pub type StringType = String;
pub type TimeType = Token;
pub type TokenType = Token;
pub type UnsignedByteType = u8;
pub type UnsignedIntType = u32;
pub type UnsignedLongType = u64;
pub type UnsignedShortType = u16;
