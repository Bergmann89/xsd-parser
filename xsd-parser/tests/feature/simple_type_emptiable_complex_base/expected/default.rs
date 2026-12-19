use xsd_parser_runtime::xml::Token;
#[derive(Debug)]
pub struct SimpleLiteralType {
    pub lang: Option<String>,
}
#[derive(Debug)]
pub struct W3CdtfType {
    pub content: Token,
}
