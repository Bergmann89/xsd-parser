use xsd_parser_types::xml::{Base64String, HexString, NormalizedString, Token};
#[derive(Debug, Default)]
pub struct ENTITIESType(pub Vec<ENTITYType>);
pub type ENTITYType = Token;
pub type IDType = Token;
pub type IDREFType = Token;
#[derive(Debug, Default)]
pub struct IDREFSType(pub Vec<IDREFType>);
pub type NCNameType = Token;
pub type NMTOKENType = Token;
#[derive(Debug, Default)]
pub struct NMTOKENSType(pub Vec<NMTOKENType>);
pub type NOTATIONType = Token;
pub type NameType = Token;
pub type QNameType = Token;
pub type anySimpleTypeType = String;
#[derive(Debug)]
pub struct anyTypeType;
pub type anyURIType = Token;
pub type base64BinaryType = Base64String;
pub type booleanType = bool;
pub type byteType = i8;
pub type dateType = Token;
pub type dateTimeType = Token;
pub type decimalType = f64;
pub type doubleType = f64;
pub type durationType = Token;
pub type floatType = f32;
pub type gDayType = Token;
pub type gMonthType = Token;
pub type gMonthDayType = Token;
pub type gYearType = Token;
pub type gYearMonthType = Token;
pub type hexBinaryType = HexString;
pub type intType = i32;
pub type integerType = i32;
pub type languageType = Token;
pub type longType = i64;
pub type negativeIntegerType = isize;
pub type nonNegativeIntegerType = usize;
pub type nonPositiveIntegerType = isize;
pub type normalizedStringType = NormalizedString;
pub type positiveIntegerType = usize;
pub type shortType = i16;
pub type stringType = String;
pub type timeType = Token;
pub type tokenType = Token;
pub type unsignedByteType = u8;
pub type unsignedIntType = u32;
pub type unsignedLongType = u64;
pub type unsignedShortType = u16;
#[derive(Debug)]
pub struct BaseType {
    pub my_group_1: Base_MyGroupType,
    pub my_group_2: BaseMyGroupType,
}
#[derive(Debug)]
pub struct Base_Type {
    pub my_group: Base_MyGroupType,
}
#[derive(Debug)]
pub struct Base_MyGroupType {
    pub name: Option<String>,
}
#[derive(Debug)]
pub struct BaseMyGroupType {
    pub name: Option<String>,
}
