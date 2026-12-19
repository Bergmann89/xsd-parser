use serde::{Deserialize, Serialize};
use xsd_parser_runtime::xml::{NormalizedString, Token};
pub type Root = RootType;
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct RootType {
    #[serde(rename = "@textAttr")]
    pub text_attr: String,
    #[serde(rename = "@normalizedAttr")]
    pub normalized_attr: NormalizedString,
    #[serde(rename = "@tokAttr")]
    pub tok_attr: Token,
    #[serde(rename = "@idAttr")]
    pub id_attr: Token,
    #[serde(rename = "@nmtokenAttr")]
    pub nmtoken_attr: Token,
    #[serde(rename = "@dateAttr")]
    pub date_attr: Token,
    #[serde(rename = "@uriAttr")]
    pub uri_attr: Token,
    #[serde(rename = "@qnameAttr")]
    pub qname_attr: Token,
    #[serde(rename = "@tokEnumAttr")]
    pub tok_enum_attr: TokenEnumType,
    #[serde(
        default = "RootType::default_tok_enum_default",
        rename = "@tokEnumDefault"
    )]
    pub tok_enum_default: TokenEnumType,
    #[serde(default = "RootType::default_tok_default", rename = "@tokDefault")]
    pub tok_default: Token,
    #[serde(default = "RootType::default_norm_default", rename = "@normDefault")]
    pub norm_default: NormalizedString,
    #[serde(rename = "Text")]
    pub text: String,
    #[serde(rename = "Normalized")]
    pub normalized: NormalizedString,
    #[serde(rename = "Tok")]
    pub tok: Token,
    #[serde(rename = "Lang")]
    pub lang: Token,
    #[serde(rename = "IdElem")]
    pub id_elem: Token,
    #[serde(rename = "NmtokenElem")]
    pub nmtoken_elem: Token,
    #[serde(rename = "NmtokensElem")]
    pub nmtokens_elem: NmtokensType,
    #[serde(rename = "IdrefsElem")]
    pub idrefs_elem: IdrefsType,
    #[serde(rename = "DateElem")]
    pub date_elem: Token,
    #[serde(rename = "UriElem")]
    pub uri_elem: Token,
    #[serde(rename = "QNameElem")]
    pub q_name_elem: Token,
    #[serde(rename = "Replaced")]
    pub replaced: String,
    #[serde(rename = "Collapsed")]
    pub collapsed: String,
    #[serde(rename = "Code")]
    pub code: Token,
    #[serde(rename = "IsoDateElem")]
    pub iso_date_elem: Token,
    #[serde(rename = "TokEnum")]
    pub tok_enum: TokenEnumType,
    #[serde(rename = "NormEnum")]
    pub norm_enum: NormalizedEnumType,
    #[serde(rename = "StrEnum")]
    pub str_enum: StringEnumType,
    #[serde(rename = "DateEnumElem")]
    pub date_enum_elem: DateEnumType,
    #[serde(rename = "IntEnumElem")]
    pub int_enum_elem: IntEnumType,
    #[serde(default, rename = "StrOrDateElem")]
    pub str_or_date_elem: Option<StringOrDateUnionType>,
    #[serde(default, rename = "LangOrStrElem")]
    pub lang_or_str_elem: Option<LangOrStringUnionType>,
    #[serde(default, rename = "IntOrTokElem")]
    pub int_or_tok_elem: Option<IntOrTokenUnionType>,
    #[serde(rename = "SimpleTok")]
    pub simple_tok: SimpleContentTokenType,
    #[serde(rename = "SimpleNorm")]
    pub simple_norm: SimpleContentNormalizedType,
}
impl RootType {
    #[must_use]
    pub fn default_tok_enum_default() -> TokenEnumType {
        TokenEnumType::Alpha
    }
    #[must_use]
    pub fn default_tok_default() -> Token {
        Token::new_const("default tok")
    }
    #[must_use]
    pub fn default_norm_default() -> NormalizedString {
        NormalizedString::new_const(" a b ")
    }
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub enum TokenEnumType {
    #[serde(rename = "alpha")]
    Alpha,
    #[serde(rename = "beta gamma")]
    BetaGamma,
}
#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct NmtokensType(pub Vec<NmtokenType>);
#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct IdrefsType(pub Vec<IdrefType>);
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub enum NormalizedEnumType {
    #[serde(rename = "one two")]
    OneTwo,
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub enum StringEnumType {
    #[serde(rename = "exact")]
    Exact,
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub enum DateEnumType {
    #[serde(rename = "2020-01-01")]
    _2020_01_01,
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub enum IntEnumType {
    #[serde(rename = "1")]
    _1,
    #[serde(rename = "42")]
    _42,
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub enum StringOrDateUnionType {
    String(String),
    Token(Token),
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub enum LangOrStringUnionType {
    Token(Token),
    String(String),
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub enum IntOrTokenUnionType {
    I32(i32),
    Token(Token),
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct SimpleContentTokenType {
    #[serde(rename = "@code")]
    pub code: Token,
    #[serde(default, rename = "$text")]
    pub content: Token,
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct SimpleContentNormalizedType {
    #[serde(rename = "@label")]
    pub label: NormalizedString,
    #[serde(default, rename = "$text")]
    pub content: NormalizedString,
}
pub type NmtokenType = Token;
pub type IdrefType = Token;
