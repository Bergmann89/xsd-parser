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

use super::{AnySimpleType, QName};

/// The value declares the namespaces of its `xsi:type` when it is serialized.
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
        let _helper = helper;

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
    #[allow(clippy::too_many_lines)]
    fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
        use core::mem::replace;
        use quick_xml::{
            escape::escape,
            events::{BytesEnd, BytesText},
        };

        let mut fixed_ns = false;

        match replace(self, Self::Done) {
            Self::Begin {
                name,
                namespace,
                value,
            } => {
                use AnySimpleType as S;

                let (type_, content): (Option<QName>, String) = match value {
                    S::String(x) => (Some(QName::from_bytes(b"xs:string")), x.clone()),
                    S::Boolean(x) => (Some(QName::from_bytes(b"xs:boolean")), x.to_string()),

                    S::Float(x) => (Some(QName::from_bytes(b"xs:float")), x.to_string()),
                    S::Double(x) => (Some(QName::from_bytes(b"xs:double")), x.to_string()),
                    S::Decimal(x) => (Some(QName::from_bytes(b"xs:decimal")), x.to_string()),

                    S::Duration(x) => (Some(QName::from_bytes(b"xs:duration")), x.clone()),
                    S::DateTime(x) => (Some(QName::from_bytes(b"xs:dateTime")), x.clone()),
                    S::Time(x) => (Some(QName::from_bytes(b"xs:time")), x.clone()),
                    S::Date(x) => (Some(QName::from_bytes(b"xs:date")), x.clone()),
                    S::GYearMonth(x) => (Some(QName::from_bytes(b"xs:gYearMonth")), x.clone()),
                    S::GYear(x) => (Some(QName::from_bytes(b"xs:gYear")), x.clone()),
                    S::GMonthDay(x) => (Some(QName::from_bytes(b"xs:gMonthDay")), x.clone()),
                    S::GMonth(x) => (Some(QName::from_bytes(b"xs:gMonth")), x.clone()),
                    S::GDay(x) => (Some(QName::from_bytes(b"xs:gDay")), x.clone()),

                    S::HexBinary(_) => (
                        Some(QName::from_bytes(b"xs:hexBinary")),
                        value.to_str().into_owned(),
                    ),
                    S::Base64Binary(_) => (
                        Some(QName::from_bytes(b"xs:base64Binary")),
                        value.to_str().into_owned(),
                    ),

                    S::AnyURI(x) => (Some(QName::from_bytes(b"xs:anyURI")), x.clone()),
                    S::QName(x) => (Some(QName::from_bytes(b"xs:QName")), x.to_string()),
                    S::Notation(x) => (Some(QName::from_bytes(b"xs:NOTATION")), x.clone()),

                    S::Integer(x) => (Some(QName::from_bytes(b"xs:integer")), x.to_string()),
                    S::PositiveInteger(x) => (
                        Some(QName::from_bytes(b"xs:positiveInteger")),
                        x.to_string(),
                    ),
                    S::NegativeInteger(x) => (
                        Some(QName::from_bytes(b"xs:negativeInteger")),
                        x.to_string(),
                    ),
                    S::NonNegativeInteger(x) => (
                        Some(QName::from_bytes(b"xs:nonNegativeInteger")),
                        x.to_string(),
                    ),
                    S::NonPositiveInteger(x) => (
                        Some(QName::from_bytes(b"xs:nonPositiveInteger")),
                        x.to_string(),
                    ),

                    S::Long(x) => (Some(QName::from_bytes(b"xs:long")), x.to_string()),
                    S::Int(x) => (Some(QName::from_bytes(b"xs:int")), x.to_string()),
                    S::Short(x) => (Some(QName::from_bytes(b"xs:short")), x.to_string()),
                    S::Byte(x) => (Some(QName::from_bytes(b"xs:byte")), x.to_string()),

                    S::UnsignedLong(x) => {
                        (Some(QName::from_bytes(b"xs:unsignedLong")), x.to_string())
                    }
                    S::UnsignedInt(x) => {
                        (Some(QName::from_bytes(b"xs:unsignedInt")), x.to_string())
                    }
                    S::UnsignedShort(x) => {
                        (Some(QName::from_bytes(b"xs:unsignedShort")), x.to_string())
                    }
                    S::UnsignedByte(x) => {
                        (Some(QName::from_bytes(b"xs:unsignedByte")), x.to_string())
                    }

                    S::NormalizedString(x) => {
                        (Some(QName::from_bytes(b"xs:normalizedString")), x.clone())
                    }
                    S::Token(x) => (Some(QName::from_bytes(b"xs:token")), x.clone()),
                    S::Language(x) => (Some(QName::from_bytes(b"xs:language")), x.clone()),
                    S::NmToken(x) => (Some(QName::from_bytes(b"xs:NMTOKEN")), x.clone()),
                    S::Name(x) => (Some(QName::from_bytes(b"xs:Name")), x.clone()),
                    S::NcName(x) => (Some(QName::from_bytes(b"xs:NCName")), x.clone()),
                    S::Id(x) => (Some(QName::from_bytes(b"xs:ID")), x.clone()),
                    S::IdRef(x) => (Some(QName::from_bytes(b"xs:IDREF")), x.clone()),
                    S::Entity(x) => (Some(QName::from_bytes(b"xs:ENTITY")), x.clone()),

                    S::NmTokens(_) => (
                        Some(QName::from_bytes(b"xs:NMTOKENS")),
                        value.to_str().into_owned(),
                    ),
                    S::IdRefs(_) => (
                        Some(QName::from_bytes(b"xs:IDREFS")),
                        value.to_str().into_owned(),
                    ),
                    S::Entities(_) => (
                        Some(QName::from_bytes(b"xs:ENTITIES")),
                        value.to_str().into_owned(),
                    ),

                    S::Unknown {
                        type_,
                        content,
                        namespaces: _,
                    } => {
                        fixed_ns = true;

                        (type_.clone(), content.clone())
                    }
                };

                let name = helper.element_name(name, &namespace);
                let mut bytes = BytesStart::new(name);

                helper.begin_ns_scope();
                helper.write_xmlns_for_element(&mut bytes, name, &namespace);

                if let Some(mut type_) = type_ {
                    if !fixed_ns && type_.namespace().is_none() {
                        type_ = type_.with_namespace(Namespace::XS);
                    }

                    // Declare `xsi` first, so the type can not take the prefix.
                    helper.write_xmlns(&mut bytes, Some(&NamespacePrefix::XSI), &Namespace::XSI);

                    let type_ = helper.add_qname_namespace(&mut bytes, type_);
                    let type_ = match from_utf8(type_.as_ref()) {
                        Ok(type_) => type_,
                        Err(err) => return Some(Err(err.into())),
                    };
                    bytes.push_attribute(("xsi:type", type_));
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
        use AnySimpleType as S;

        let type_ = type_
            .as_ref()
            .map(|name| helper.resolve_qname(name.as_bytes()));
        let x = type_.as_ref().map(QName::local_name);

        macro_rules! map_err {
            ($x:expr) => {
                $x.map_err(|_| ErrorKind::InvalidData(content.into_bytes().into()))?
            };
        }

        match x {
            Some(b"string") => Ok(S::String(content)),
            Some(b"boolean") => Ok(S::Boolean(map_err!(content.parse()))),

            Some(b"float") => Ok(S::Float(map_err!(content.parse()))),
            Some(b"double") => Ok(S::Double(map_err!(content.parse()))),
            Some(b"decimal") => Ok(S::Decimal(map_err!(content.parse()))),

            Some(b"duration") => Ok(S::Duration(content)),
            Some(b"dateTime") => Ok(S::DateTime(content)),
            Some(b"time") => Ok(S::Time(content)),
            Some(b"date") => Ok(S::Date(content)),
            Some(b"gYearMonth") => Ok(S::GYearMonth(content)),
            Some(b"gYear") => Ok(S::GYear(content)),
            Some(b"gMonthDay") => Ok(S::GMonthDay(content)),
            Some(b"gMonth") => Ok(S::GMonth(content)),
            Some(b"gDay") => Ok(S::GDay(content)),

            Some(b"hexBinary") => {
                let bytes = (0..content.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&content[i..i + 2], 16))
                    .collect::<Result<Vec<_>, _>>();

                Ok(S::HexBinary(map_err!(bytes)))
            }
            Some(b"base64Binary") => AnySimpleType::from_base64_str(&content)
                .ok_or_else(|| ErrorKind::InvalidData(content.as_bytes().to_vec().into()).into()),

            Some(b"anyURI") => Ok(S::AnyURI(content)),
            Some(b"QName") => Ok(S::QName(helper.resolve_qname(content.as_bytes()))),
            Some(b"NOTATION") => Ok(S::Notation(content)),

            Some(b"integer") => Ok(S::Integer(map_err!(content.parse()))),
            Some(b"positiveInteger") => Ok(S::PositiveInteger(map_err!(content.parse()))),
            Some(b"negativeInteger") => Ok(S::NegativeInteger(map_err!(content.parse()))),
            Some(b"nonNegativeInteger") => Ok(S::NonNegativeInteger(map_err!(content.parse()))),
            Some(b"nonPositiveInteger") => Ok(S::NonPositiveInteger(map_err!(content.parse()))),

            Some(b"long") => Ok(S::Long(map_err!(content.parse()))),
            Some(b"int") => Ok(S::Int(map_err!(content.parse()))),
            Some(b"short") => Ok(S::Short(map_err!(content.parse()))),
            Some(b"byte") => Ok(S::Byte(map_err!(content.parse()))),

            Some(b"unsignedLong") => Ok(S::UnsignedLong(map_err!(content.parse()))),
            Some(b"unsignedInt") => Ok(S::UnsignedInt(map_err!(content.parse()))),
            Some(b"unsignedShort") => Ok(S::UnsignedShort(map_err!(content.parse()))),
            Some(b"unsignedByte") => Ok(S::UnsignedByte(map_err!(content.parse()))),

            Some(b"normalizedString") => Ok(S::NormalizedString(content)),
            Some(b"token") => Ok(S::Token(content)),
            Some(b"language") => Ok(S::Language(content)),
            Some(b"NMTOKEN") => Ok(S::NmToken(content)),
            Some(b"Name") => Ok(S::Name(content)),
            Some(b"NCName") => Ok(S::NcName(content)),
            Some(b"ID") => Ok(S::Id(content)),
            Some(b"IDREF") => Ok(S::IdRef(content)),
            Some(b"ENTITY") => Ok(S::Entity(content)),

            Some(b"NMTOKENS") => Ok(S::NmTokens(parse_vec(&content))),
            Some(b"IDREFS") => Ok(S::IdRefs(parse_vec(&content))),
            Some(b"ENTITIES") => Ok(S::Entities(parse_vec(&content))),

            _ => Ok(S::Unknown {
                type_,
                content,
                namespaces: helper.namespaces(),
            }),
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

fn parse_vec(content: &str) -> Vec<String> {
    content
        .split_whitespace()
        .map(ToString::to_string)
        .collect()
}
