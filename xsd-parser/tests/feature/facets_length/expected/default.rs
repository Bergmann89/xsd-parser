use core::ops::Deref;
use xsd_parser_types::{
    quick_xml::{max_length, min_length, ValidateError},
    xml::Token,
};
#[derive(Debug)]
pub struct StringLenType(pub String);
impl StringLenType {
    pub fn new(inner: String) -> Result<Self, ValidateError> {
        Self::validate_value(&inner)?;
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> String {
        self.0
    }
    pub fn validate_value(value: &String) -> Result<(), ValidateError> {
        min_length(value, 5usize)?;
        max_length(value, 10usize)?;
        Ok(())
    }
}
impl From<StringLenType> for String {
    fn from(value: StringLenType) -> String {
        value.0
    }
}
impl TryFrom<String> for StringLenType {
    type Error = ValidateError;
    fn try_from(value: String) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for StringLenType {
    type Target = String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[derive(Debug)]
pub struct TokenLenType(pub Token);
impl TokenLenType {
    pub fn new(inner: Token) -> Result<Self, ValidateError> {
        Self::validate_value(&inner)?;
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> Token {
        self.0
    }
    pub fn validate_value(value: &Token) -> Result<(), ValidateError> {
        max_length(value, 3usize)?;
        Ok(())
    }
}
impl From<TokenLenType> for Token {
    fn from(value: TokenLenType) -> Token {
        value.0
    }
}
impl TryFrom<Token> for TokenLenType {
    type Error = ValidateError;
    fn try_from(value: Token) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for TokenLenType {
    type Target = Token;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[derive(Debug)]
pub struct UriLenType(pub TokenType);
impl UriLenType {
    pub fn new(inner: TokenType) -> Result<Self, ValidateError> {
        Self::validate_value(&inner)?;
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> TokenType {
        self.0
    }
    pub fn validate_value(value: &TokenType) -> Result<(), ValidateError> {
        max_length(value, 3usize)?;
        Ok(())
    }
}
impl From<UriLenType> for TokenType {
    fn from(value: UriLenType) -> TokenType {
        value.0
    }
}
impl TryFrom<TokenType> for UriLenType {
    type Error = ValidateError;
    fn try_from(value: TokenType) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for UriLenType {
    type Target = TokenType;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
pub type TokenType = Token;
#[derive(Debug)]
pub struct DerivedLenType(pub String);
impl DerivedLenType {
    pub fn new(inner: String) -> Result<Self, ValidateError> {
        Self::validate_value(&inner)?;
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> String {
        self.0
    }
    pub fn validate_value(value: &String) -> Result<(), ValidateError> {
        min_length(value, 5usize)?;
        max_length(value, 6usize)?;
        Ok(())
    }
}
impl From<DerivedLenType> for String {
    fn from(value: DerivedLenType) -> String {
        value.0
    }
}
impl TryFrom<String> for DerivedLenType {
    type Error = ValidateError;
    fn try_from(value: String) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for DerivedLenType {
    type Target = String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
