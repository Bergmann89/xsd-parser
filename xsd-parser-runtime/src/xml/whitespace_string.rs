use std::borrow::Cow;
use std::str::from_utf8;

use crate::quick_xml::{
    DeserializeBytes, DeserializeHelper, Error, SerializeBytes, SerializeHelper,
    WithDeserializerFromBytes, WithSerializeToBytes,
};

use super::{NormalizedString, Token};

/// Implements the byte conversions of the string wrappers that handle white space.
macro_rules! impl_bytes {
    ($ty:ident) => {
        impl SerializeBytes for $ty {
            fn serialize_bytes(
                &self,
                _helper: &mut SerializeHelper,
            ) -> Result<Option<Cow<'_, str>>, Error> {
                Ok(Some(Cow::Borrowed(self.as_str())))
            }
        }

        impl WithSerializeToBytes for $ty {}

        impl DeserializeBytes for $ty {
            fn deserialize_bytes(
                helper: &mut DeserializeHelper,
                bytes: &[u8],
            ) -> Result<Self, Error> {
                Self::deserialize_str(helper, from_utf8(bytes)?)
            }

            fn deserialize_str(_helper: &mut DeserializeHelper, s: &str) -> Result<Self, Error> {
                Ok(Self::new(s))
            }
        }

        impl WithDeserializerFromBytes for $ty {}
    };
}

impl_bytes!(NormalizedString);
impl_bytes!(Token);

#[cfg(test)]
mod tests {
    use crate::quick_xml::{DeserializeBytes, DeserializeHelper, SerializeBytes, SerializeHelper};

    use super::{NormalizedString, Token};

    #[test]
    fn normalized_string_roundtrip() {
        let mut de = DeserializeHelper::default();
        let mut ser = SerializeHelper::default();

        let ns = NormalizedString::deserialize_bytes(&mut de, b" \ta\r\nb ").unwrap();
        assert_eq!(ns, "  a  b ");
        assert_eq!(
            ns.serialize_bytes(&mut ser).unwrap().as_deref(),
            Some("  a  b ")
        );
    }

    #[test]
    fn token_roundtrip() {
        let mut de = DeserializeHelper::default();
        let mut ser = SerializeHelper::default();

        let token = Token::deserialize_bytes(&mut de, b" \ta\r\n  b ").unwrap();
        assert_eq!(token, "a b");
        assert_eq!(
            token.serialize_bytes(&mut ser).unwrap().as_deref(),
            Some("a b")
        );
    }
}
