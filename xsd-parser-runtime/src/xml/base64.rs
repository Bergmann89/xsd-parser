use std::borrow::Cow;

use crate::quick_xml::{
    DeserializeBytes, DeserializeHelper, Error, SerializeBytes, SerializeHelper,
    WithDeserializerFromBytes, WithSerializeToBytes,
};

use super::whitespace::trim_xml_whitespace_bytes;

#[cfg(feature = "base64")]
use base64::{engine::general_purpose, Engine as _};

use super::Base64String;

#[cfg(feature = "base64")]
use super::Base64Binary;

impl SerializeBytes for Base64String {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}

impl DeserializeBytes for Base64String {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let inner = String::deserialize_bytes(helper, trim_xml_whitespace_bytes(bytes))?;
        Ok(Self(inner))
    }
}

impl WithSerializeToBytes for Base64String {}

impl WithDeserializerFromBytes for Base64String {}

#[cfg(feature = "base64")]
impl SerializeBytes for Base64Binary {
    fn serialize_bytes(
        &self,
        _helper: &mut SerializeHelper,
    ) -> Result<Option<Cow<'_, str>>, Error> {
        let base64_string = general_purpose::STANDARD.encode(&self.0);
        Ok(Some(Cow::Owned(base64_string)))
    }
}

#[cfg(feature = "base64")]
impl DeserializeBytes for Base64Binary {
    fn deserialize_bytes(_helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let inner = general_purpose::STANDARD
            .decode(trim_xml_whitespace_bytes(bytes))
            .map_err(Error::custom)?;
        Ok(Self(inner))
    }
}

#[cfg(feature = "base64")]
impl WithSerializeToBytes for Base64Binary {}

#[cfg(feature = "base64")]
impl WithDeserializerFromBytes for Base64Binary {}
