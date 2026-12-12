use std::convert::Infallible;
use std::ops::Deref;
use std::str::FromStr;
use std::{borrow::Cow, ops::DerefMut};

#[cfg(feature = "quick-xml")]
use crate::quick_xml::{
    DeserializeBytes, DeserializeHelper, Error, SerializeBytes, SerializeHelper,
    WithDeserializerFromBytes, WithSerializeToBytes,
};
#[cfg(feature = "quick-xml")]
use crate::xml::trim_xml_whitespace_bytes;

/// Wrapper for hexBinary encoded as String.
#[derive(Default, Debug, Clone, Hash, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HexString(pub String);

impl HexString {
    /// Returns the byte length of the decoded data, and not the length of the string.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len() / 2
    }

    /// Check emptyness
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Get the inner string as a &str.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl From<String> for HexString {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<HexString> for String {
    fn from(value: HexString) -> Self {
        value.0
    }
}

impl FromStr for HexString {
    type Err = Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self(value.to_owned()))
    }
}

impl Deref for HexString {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for HexString {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[cfg(feature = "quick-xml")]
impl SerializeBytes for HexString {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}

#[cfg(feature = "quick-xml")]
impl DeserializeBytes for HexString {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let inner = String::deserialize_bytes(helper, trim_xml_whitespace_bytes(bytes))?;
        Ok(Self(inner))
    }
}

#[cfg(feature = "quick-xml")]
impl WithSerializeToBytes for HexString {}

#[cfg(feature = "quick-xml")]
impl WithDeserializerFromBytes for HexString {}

/// Wrapper for hexBinary as decoded bytes.
#[derive(Debug, Clone, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct HexBinary(pub Vec<u8>);

impl Deref for HexBinary {
    type Target = Vec<u8>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for HexBinary {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[cfg(feature = "quick-xml")]
impl SerializeBytes for HexBinary {
    fn serialize_bytes(
        &self,
        _helper: &mut SerializeHelper,
    ) -> Result<Option<Cow<'_, str>>, Error> {
        let hex_string = const_hex::encode(&self.0);
        Ok(Some(Cow::Owned(hex_string)))
    }
}

#[cfg(feature = "quick-xml")]
impl DeserializeBytes for HexBinary {
    fn deserialize_bytes(_helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let inner = const_hex::decode(trim_xml_whitespace_bytes(bytes)).map_err(Error::custom)?;
        Ok(Self(inner))
    }
}

#[cfg(feature = "quick-xml")]
impl WithSerializeToBytes for HexBinary {}

#[cfg(feature = "quick-xml")]
impl WithDeserializerFromBytes for HexBinary {}

#[cfg(feature = "serde")]
impl serde::Serialize for HexBinary {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let hex_string = const_hex::encode(&self.0);
        serializer.serialize_str(&hex_string)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for HexBinary {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let hex_string = String::deserialize(deserializer)?;
        let bytes = const_hex::decode(hex_string.as_bytes())
            .map_err(|e| serde::de::Error::custom(format!("Invalid hex string: {}", e)))?;
        Ok(Self(bytes))
    }
}
