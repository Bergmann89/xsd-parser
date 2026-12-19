use std::borrow::Cow;

use crate::quick_xml::{
    DeserializeBytes, DeserializeHelper, Error, SerializeBytes, SerializeHelper,
    WithDeserializerFromBytes, WithSerializeToBytes,
};

use super::whitespace::trim_xml_whitespace_bytes;
use super::QName;

impl SerializeBytes for QName {
    fn serialize_bytes(
        &self,
        helper: &mut SerializeHelper,
    ) -> Result<Option<Cow<'static, str>>, Error> {
        use std::str::from_utf8;

        let prefix = if let Some(ns) = self.namespace() {
            helper.get_namespace_prefix(ns)?
        } else {
            use crate::misc::NamespacePrefix;

            self.prefix().map(|x| NamespacePrefix::new(x.to_vec()))
        };
        let name = from_utf8(self.local_name())?;

        let value = if let Some(prefix) = prefix {
            format!("{prefix}:{name}")
        } else {
            name.to_string()
        };

        Ok(Some(Cow::Owned(value)))
    }
}

impl WithSerializeToBytes for QName {}

impl DeserializeBytes for QName {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(helper.resolve_qname(trim_xml_whitespace_bytes(bytes)))
    }
}

impl WithDeserializerFromBytes for QName {}
