pub mod bar {
    pub type Inner = InnerType;
    #[derive(Debug)]
    pub struct InnerType {
        pub b: String,
    }
    pub type Outer = OuterType;
    #[derive(Debug)]
    pub struct OuterType {
        pub inner: InnerType,
    }
}
pub mod foo {
    pub type Inner = InnerType;
    #[derive(Debug)]
    pub struct InnerType {
        pub a: String,
    }
    pub type Outer = OuterType;
    #[derive(Debug)]
    pub struct OuterType {
        pub inner: InnerType,
    }
}
pub mod xs {
    use xsd_parser_runtime::xml::{Base64String, HexString, NormalizedString, Token};
    #[derive(Debug, Default)]
    pub struct EntitiesType(pub Vec<EntityType>);
    pub type EntityType = Token;
    pub type IdType = Token;
    pub type IdrefType = Token;
    #[derive(Debug, Default)]
    pub struct IdrefsType(pub Vec<IdrefType>);
    pub type NcNameType = Token;
    pub type NmtokenType = Token;
    #[derive(Debug, Default)]
    pub struct NmtokensType(pub Vec<NmtokenType>);
    pub type NotationType = Token;
    pub type NameType = Token;
    pub type QNameType = Token;
    pub type AnySimpleType = String;
    #[derive(Debug)]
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
}
