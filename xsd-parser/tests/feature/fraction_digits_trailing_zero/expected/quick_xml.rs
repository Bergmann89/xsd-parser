use core::{ops::Deref, str::from_utf8};
use std::borrow::Cow;
use xsd_parser_runtime::{
    facets::{fraction_digits, ValidateError},
    misc::{Namespace, NamespacePrefix},
    quick_xml::{
        whitespace_collapse, DeserializeBytes, DeserializeHelper, Error, RootNames, SerializeBytes,
        SerializeHelper, WithDeserializerFromBytes, WithSerializeToBytes,
    },
};
pub const NS_XS: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema");
pub const NS_XML: Namespace = Namespace::new_const(b"http://www.w3.org/XML/1998/namespace");
pub const NS_XSI: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema-instance");
pub const NS_TNS: Namespace = Namespace::new_const(b"http://example.com");
pub const PREFIX_XS: NamespacePrefix = NamespacePrefix::new_const(b"xs");
pub const PREFIX_XML: NamespacePrefix = NamespacePrefix::new_const(b"xml");
pub const PREFIX_XSI: NamespacePrefix = NamespacePrefix::new_const(b"xsi");
pub const PREFIX_TNS: NamespacePrefix = NamespacePrefix::new_const(b"tns");
pub type Price = PriceType;
#[derive(Debug)]
pub struct PriceType(pub f64);
impl PriceType {
    pub fn new(inner: f64) -> Result<Self, ValidateError> {
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> f64 {
        self.0
    }
    pub fn validate_str(s: &str) -> Result<(), ValidateError> {
        fraction_digits(s, 1usize)?;
        Ok(())
    }
}
impl From<PriceType> for f64 {
    fn from(value: PriceType) -> f64 {
        value.0
    }
}
impl TryFrom<f64> for PriceType {
    type Error = ValidateError;
    fn try_from(value: f64) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for PriceType {
    type Target = f64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl SerializeBytes for PriceType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        let Self(inner) = self;
        Ok(Some(Cow::Owned(format!("{inner:.01}"))))
    }
}
impl WithSerializeToBytes for PriceType {}
impl DeserializeBytes for PriceType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        Self::validate_str(s).map_err(|error| (bytes, error))?;
        let inner = f64::deserialize_str(helper, s)?;
        Ok(Self::new(inner).map_err(|error| (bytes, error))?)
    }
}
impl WithDeserializerFromBytes for PriceType {
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Price")];
}
