use xsd_parser_runtime::xml::Token;
pub enum MyUnionType {
    Language(LanguageType),
    String(StringType),
}
pub type LanguageType = TokenType;
pub type StringType = String;
pub type TokenType = Token;
