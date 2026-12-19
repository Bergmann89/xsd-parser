#![allow(missing_docs)]

use std::borrow::Cow;
use std::str::from_utf8;

use quick_xml::events::{BytesStart, Event};

use crate::{
    misc::{Namespace, NamespacePrefix},
    quick_xml::{
        CollectNamespaces, ContentDeserializer, DeserializeBytes, DeserializeHelper, Deserializer,
        DeserializerArtifact, DeserializerEvent, DeserializerOutput, DeserializerResult,
        ElementNamespace, Error, ErrorKind, SerializeBytes, SerializeHelper, Serializer,
        WithDeserializer, WithSerializer,
    },
};

use super::{AnySimpleType, BuiltInType, DataTypeError, QName, SimpleValue, TypedValue};

/// Declares nothing in advance: an element declares the namespaces of its `xsi:type` and of a
/// name it holds when it is written. A name in a namespace that is not declared where it is
/// written as an attribute is an error, and never a wrong document.
impl CollectNamespaces for AnySimpleType {
    fn collect_namespaces(&self, _: &mut SerializeHelper, _: &mut BytesStart<'_>) {}
}

impl WithSerializer for AnySimpleType {
    type Serializer<'x>
        = AnySimpleTypeSerializer<'x>
    where
        Self: 'x;

    fn serializer<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, crate::quick_xml::Error> {
        self.serializer_with_namespace(name, ElementNamespace::Unknown, is_root)
    }

    fn serializer_with_namespace<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        namespace: ElementNamespace,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, crate::quick_xml::Error> {
        let _is_root = is_root;

        Ok(AnySimpleTypeSerializer::Begin {
            name: name.unwrap_or("Value"),
            namespace,
            value: self,
        })
    }
}

impl WithDeserializer for AnySimpleType {
    type Deserializer = AnySimpleTypeDeserializer;
}

impl SerializeBytes for AnySimpleType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        if let Self::Typed(value) = self {
            if let SimpleValue::QName(name) | SimpleValue::Notation(name) = value.value() {
                check_not_in_default_namespace(helper, name)?;

                return name.serialize_bytes(helper);
            }
        }

        Ok(Some(self.to_str()))
    }
}

impl DeserializeBytes for AnySimpleType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Self::deserialize_str(helper, from_utf8(bytes)?)
    }

    fn deserialize_str(helper: &mut DeserializeHelper, s: &str) -> Result<Self, Error> {
        Ok(Self::Unknown {
            type_: None,
            content: s.to_string(),
            namespaces: helper.namespaces().clone(),
        })
    }
}

#[derive(Debug)]
pub enum AnySimpleTypeSerializer<'ser> {
    Begin {
        name: &'ser str,
        namespace: ElementNamespace,
        value: &'ser AnySimpleType,
    },
    Content {
        name: &'ser str,
        content: String,
    },
    End {
        name: &'ser str,
    },
    Done,
}

impl<'ser> Serializer<'ser> for AnySimpleTypeSerializer<'ser> {
    fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
        use core::mem::replace;
        use quick_xml::{
            escape::escape,
            events::{BytesEnd, BytesText},
        };

        match replace(self, Self::Done) {
            Self::Begin {
                name,
                namespace,
                value,
            } => {
                let (type_, mut content, qname) = match value {
                    AnySimpleType::Typed(value) => {
                        let type_ =
                            QName::from_bytes(format!("xs:{}", value.type_().name()).into_bytes())
                                .with_namespace(Namespace::XS);
                        let qname = match value.value() {
                            SimpleValue::QName(x) | SimpleValue::Notation(x) => Some((**x).clone()),
                            _ => None,
                        };

                        (Some(type_), value.to_string(), qname)
                    }
                    AnySimpleType::Unknown {
                        type_,
                        content,
                        namespaces: _,
                    } => (type_.clone(), content.clone(), None),
                };

                let name = helper.element_name(name, &namespace);
                let mut bytes = BytesStart::new(name);

                helper.begin_ns_scope();
                helper.write_xmlns_for_element(&mut bytes, name, &namespace);

                if let Some(type_) = type_ {
                    // Declare `xsi` first, so the type can not take the prefix.
                    helper.write_xmlns(&mut bytes, Some(&NamespacePrefix::XSI), &Namespace::XSI);

                    let type_ = helper.add_qname_namespace(&mut bytes, type_);
                    let type_ = match from_utf8(type_.as_ref()) {
                        Ok(type_) => type_,
                        Err(err) => return Some(Err(err.into())),
                    };
                    bytes.push_attribute(("xsi:type", type_));
                }

                if let Some(qname) = qname {
                    if let Err(err) = check_not_in_default_namespace(helper, &qname) {
                        return Some(Err(err));
                    }

                    let qname = helper.add_qname_namespace(&mut bytes, qname);
                    content = match from_utf8(qname.as_ref()) {
                        Ok(qname) => qname.to_owned(),
                        Err(err) => return Some(Err(err.into())),
                    };
                }

                *self = Self::Content { name, content };

                Some(Ok(Event::Start(bytes)))
            }
            Self::Content { name, content } => {
                *self = Self::End { name };

                Some(Ok(Event::Text(BytesText::from_escaped(escape(content)))))
            }
            Self::End { name } => {
                helper.end_ns_scope();

                Some(Ok(Event::End(BytesEnd::new(name))))
            }
            Self::Done => None,
        }
    }
}

#[derive(Debug)]
pub struct AnySimpleTypeDeserializer {
    type_: Option<String>,
    content: ContentDeserializer<String>,
}

impl AnySimpleTypeDeserializer {
    fn handle_content_output<'a>(
        helper: &mut DeserializeHelper,
        type_: Option<String>,
        output: DeserializerOutput<'a, String>,
    ) -> DeserializerResult<'a, AnySimpleType> {
        match output.artifact {
            DeserializerArtifact::Deserializer(content) => Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(Self { type_, content }),
                event: output.event,
                allow_any: false,
            }),
            DeserializerArtifact::Data(content) => {
                let any_simple_type = Self::finish_content(helper, type_.as_deref(), content)?;

                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(any_simple_type),
                    event: output.event,
                    allow_any: false,
                })
            }
            DeserializerArtifact::None => Ok(DeserializerOutput {
                artifact: DeserializerArtifact::None,
                event: output.event,
                allow_any: false,
            }),
        }
    }

    fn finish_content(
        helper: &mut DeserializeHelper,
        type_: Option<&str>,
        content: String,
    ) -> Result<AnySimpleType, Error> {
        let type_ = type_.map(|name| helper.resolve_qname(name.as_bytes().trim_ascii()));
        let built_in = type_
            .as_ref()
            .filter(|name| name.namespace() == Some(&Namespace::XS))
            .and_then(|name| from_utf8(name.local_name()).ok())
            .and_then(BuiltInType::from_name);
        let namespaces = helper.namespaces();

        let Some(built_in) = built_in else {
            return Ok(AnySimpleType::Unknown {
                type_,
                content,
                namespaces,
            });
        };

        let names = |prefix: &str| {
            if prefix == "xml" {
                return Some(Namespace::XML);
            }

            namespaces
                .get(prefix.as_bytes())
                .filter(|namespace| !namespace.is_empty())
                .map(|namespace| Namespace::new(namespace.0.to_vec()))
        };

        match TypedValue::parse(built_in, &content, names) {
            Ok(value) => Ok(AnySimpleType::Typed(value)),
            Err(DataTypeError::Invalid | DataTypeError::UnknownPrefix) => {
                Err(ErrorKind::InvalidData(content.into_bytes().into()).into())
            }
            Err(DataTypeError::NotSupported) => {
                Err(ErrorKind::ValueNotSupported(content.into_bytes().into()).into())
            }
        }
    }
}

impl<'de> Deserializer<'de, AnySimpleType> for AnySimpleTypeDeserializer {
    fn init(
        helper: &mut DeserializeHelper,
        event: Event<'de>,
    ) -> DeserializerResult<'de, AnySimpleType> {
        let bytes = match &event {
            Event::Start(bytes) => bytes,
            Event::Empty(bytes) => bytes,
            _ => {
                return Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::None,
                    event: DeserializerEvent::Continue(event),
                    allow_any: false,
                })
            }
        };

        let mut type_ = None;
        for attrib in bytes.attributes() {
            let attrib = attrib?;

            if matches!(
                helper.resolve_attrib_local_name(attrib.key, &Namespace::XSI),
                Some(b"type")
            ) {
                helper.read_attrib(&mut type_, b"type", &attrib.value)?;
            }
        }

        let output = ContentDeserializer::init(helper, event)?;

        AnySimpleTypeDeserializer::handle_content_output(helper, type_, output)
    }

    fn next(
        self,
        helper: &mut DeserializeHelper,
        event: Event<'de>,
    ) -> DeserializerResult<'de, AnySimpleType> {
        let output = self.content.next(helper, event)?;
        AnySimpleTypeDeserializer::handle_content_output(helper, self.type_, output)
    }

    fn finish(self, helper: &mut DeserializeHelper) -> Result<AnySimpleType, Error> {
        let content = self.content.finish(helper)?;

        AnySimpleTypeDeserializer::finish_content(helper, self.type_.as_deref(), content)
    }
}

/// A name without namespace and prefix is read in the default namespace, so it can not be
/// written where one is declared.
fn check_not_in_default_namespace(helper: &SerializeHelper, name: &QName) -> Result<(), Error> {
    let unqualified = name.namespace().is_none() && name.prefix().is_none_or(<[u8]>::is_empty);

    if unqualified && !helper.is_bound(None, &Namespace::EMPTY) {
        Err(ErrorKind::InvalidData(name.as_bytes().to_vec().into()).into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::quick_xml::{DeserializeSync, ErrorKind, SliceReader};

    use super::{AnySimpleType, SimpleValue};

    fn hex_binary(content: &str) -> String {
        format!(
            r#"<v xmlns:xs="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:type="xs:hexBinary">{content}</v>"#
        )
    }

    #[test]
    fn hex_binary_rejects_odd_length_and_non_ascii_without_panicking() {
        let parsed =
            AnySimpleType::deserialize(&mut SliceReader::new(&hex_binary("0aFF"))).unwrap();
        assert!(
            matches!(&parsed, AnySimpleType::Typed(x) if matches!(x.value(), SimpleValue::HexBinary(x) if x.0 == [0x0a, 0xff])),
            "unexpected value: {parsed:?}"
        );

        for bad in ["abc", "a", "a\u{e9}", "\u{e9}", "zz"] {
            let err =
                AnySimpleType::deserialize(&mut SliceReader::new(&hex_binary(bad))).unwrap_err();
            assert!(
                matches!(err.kind, ErrorKind::InvalidData(_)),
                "input {bad:?}: unexpected error {err:?}"
            );
        }
    }
}
