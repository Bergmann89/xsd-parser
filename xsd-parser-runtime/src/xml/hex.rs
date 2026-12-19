use std::borrow::Cow;

use crate::quick_xml::{
    DeserializeBytes, DeserializeHelper, Error, SerializeBytes, SerializeHelper,
    WithDeserializerFromBytes, WithSerializeToBytes,
};

use super::whitespace::trim_xml_whitespace_bytes;
use super::{HexBinary, HexString};

impl SerializeBytes for HexString {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}

impl DeserializeBytes for HexString {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let inner = String::deserialize_bytes(helper, trim_xml_whitespace_bytes(bytes))?;
        Ok(Self(inner))
    }
}

impl WithSerializeToBytes for HexString {}

impl WithDeserializerFromBytes for HexString {}

impl SerializeBytes for HexBinary {
    fn serialize_bytes(
        &self,
        _helper: &mut SerializeHelper,
    ) -> Result<Option<Cow<'_, str>>, Error> {
        let hex_string = const_hex::encode(&self.0);
        Ok(Some(Cow::Owned(hex_string)))
    }
}

impl DeserializeBytes for HexBinary {
    fn deserialize_bytes(_helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let inner = const_hex::decode(trim_xml_whitespace_bytes(bytes)).map_err(Error::custom)?;
        Ok(Self(inner))
    }
}

impl WithSerializeToBytes for HexBinary {}

impl WithDeserializerFromBytes for HexBinary {}
