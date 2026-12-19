use serde::{Deserialize, Serialize};
use xsd_parser_runtime::xml::{Base64String, HexString, Token};
pub type Root = RootType;
#[derive(Debug, Deserialize, Serialize)]
pub struct RootType {
    #[serde(rename = "String")]
    pub string: StringContentType,
    #[serde(rename = "Token")]
    pub token: TokenContentType,
    #[serde(rename = "Hex")]
    pub hex: HexContentType,
    #[serde(rename = "Base64")]
    pub base64: Base64ContentType,
    #[serde(rename = "Int")]
    pub int: IntContentType,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct StringContentType {
    #[serde(default, rename = "@lang")]
    pub lang: Option<StringType>,
    #[serde(default, rename = "$text")]
    pub content: StringAliasType,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct TokenContentType {
    #[serde(default, rename = "@lang")]
    pub lang: Option<StringType>,
    #[serde(default, rename = "$text")]
    pub content: TokenAliasType,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct HexContentType {
    #[serde(default, rename = "@lang")]
    pub lang: Option<StringType>,
    #[serde(default, rename = "$text")]
    pub content: HexBinaryType,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Base64ContentType {
    #[serde(default, rename = "@lang")]
    pub lang: Option<StringType>,
    #[serde(default, rename = "$text")]
    pub content: Base64BinaryType,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct IntContentType {
    #[serde(default, rename = "@lang")]
    pub lang: Option<StringType>,
    #[serde(rename = "$text")]
    pub content: IntType,
}
pub type StringAliasType = String;
pub type StringType = String;
pub type TokenAliasType = Token;
pub type HexBinaryType = HexString;
pub type Base64BinaryType = Base64String;
pub type IntType = i32;
