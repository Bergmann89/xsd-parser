use core::{ops::Deref, str::from_utf8};
use regex::Regex;
use std::sync::LazyLock;
use xsd_parser_runtime::{
    facets::ValidateError,
    misc::Namespace,
    quick_xml::{
        whitespace_collapse, DeserializeBytes, DeserializeHelper, Error, RootNames,
        WithDeserializerFromBytes,
    },
    xml::Token,
};
pub const NS_XS: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema");
pub const NS_XML: Namespace = Namespace::new_const(b"http://www.w3.org/XML/1998/namespace");
pub const NS_XSI: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema-instance");
pub const NS_TNS: Namespace = Namespace::new_const(b"http://example.com");
pub type Root = LowerTokensType;
#[derive(Debug)]
pub struct LowerTokensType(pub Vec<NmtokenType>);
impl LowerTokensType {
    pub fn new(inner: Vec<NmtokenType>) -> Result<Self, ValidateError> {
        Self::validate_value(&inner)?;
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> Vec<NmtokenType> {
        self.0
    }
    pub fn validate_str(s: &str) -> Result<(), ValidateError> {
        static PATTERNS: LazyLock<[(&str, Regex); 1usize]> = LazyLock::new(|| {
            [(
                "[a-z]+( [a-z]+)*",
                Regex::new("^(?:[a-z]+( [a-z]+)*)$").unwrap(),
            )]
        });
        if !PATTERNS.iter().any(|(_, regex)| regex.is_match(s)) {
            return Err(ValidateError::Pattern(PATTERNS[0usize].0));
        }
        Ok(())
    }
    pub fn validate_value(value: &Vec<NmtokenType>) -> Result<(), ValidateError> {
        Ok(())
    }
}
impl From<LowerTokensType> for Vec<NmtokenType> {
    fn from(value: LowerTokensType) -> Vec<NmtokenType> {
        value.0
    }
}
impl TryFrom<Vec<NmtokenType>> for LowerTokensType {
    type Error = ValidateError;
    fn try_from(value: Vec<NmtokenType>) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for LowerTokensType {
    type Target = Vec<NmtokenType>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DeserializeBytes for LowerTokensType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        Self::validate_str(s).map_err(|error| (bytes, error))?;
        let inner = helper.deserialize_list(s.as_bytes())?;
        Ok(Self::new(inner).map_err(|error| (bytes, error))?)
    }
}
impl WithDeserializerFromBytes for LowerTokensType {
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Root")];
}
pub type NmtokenType = Token;
