use xsd_parser_runtime::xml::{Base64String, HexString, NormalizedString, Token};
#[derive(Debug, Default)]
pub struct EntitiesType(pub Vec<EntityType>);
pub type EntityType = Token;
pub type IdType = Token;
pub type IdrefType = Token;
pub type IdrefsType = EntitiesType;
pub type NcNameType = Token;
pub type NmtokenType = Token;
pub type NmtokensType = EntitiesType;
pub type NotationType = Token;
pub type NameType = Token;
pub type QNameType = Token;
pub type AnySimpleType = String;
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
#[derive(Debug)]
pub struct Content0Type;
#[derive(Debug)]
pub struct AlphaType {
    pub alpha: Option<String>,
    pub content: GroupAType,
}
#[derive(Debug)]
pub struct BetaType {
    pub beta: Option<String>,
    pub content: GroupBType,
}
pub type AlphaContent1Type = GroupAType;
pub type AlphaGroupAType = GroupAType;
pub type BetaContent2Type = GroupBType;
pub type BetaGroupBType = GroupBType;
#[derive(Debug)]
pub enum GroupAType {
    NestedBeta(Box<NestedBetaType>),
    LeafA(String),
}
#[derive(Debug)]
pub enum GroupBType {
    NestedAlpha(Box<NestedAlphaType>),
    LeafB(String),
}
pub type NestedAlpha = NestedAlphaType;
#[derive(Debug)]
pub struct NestedAlphaType {
    pub nested_alpha: Option<String>,
    pub content: GroupAType,
}
pub type NestedAlphaContent4Type = GroupAType;
pub type NestedAlphaGroupAType = GroupAType;
pub type NestedBeta = NestedBetaType;
#[derive(Debug)]
pub struct NestedBetaType {
    pub nested_beta: Option<String>,
    pub content: GroupBType,
}
pub type NestedBetaContent3Type = GroupBType;
pub type NestedBetaGroupBType = GroupBType;
