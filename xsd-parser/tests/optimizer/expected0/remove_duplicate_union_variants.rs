use xsd_parser_types::xml::Token;
pub enum MyUnionType {
    Language(LanguageType),
    Token(TokenType),
    String(StringType),
}
pub type LanguageType = TokenType;
pub type TokenType = Token;
pub type StringType = String;
