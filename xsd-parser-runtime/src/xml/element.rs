use std::borrow::Cow;
use std::mem::replace;
use std::slice::Iter;
use std::str::{from_utf8, Utf8Error};

use quick_xml::{
    events::{attributes::Attribute, BytesEnd, BytesStart},
    name::QName,
};

use crate::misc::{Namespace, NamespacePrefix};
use crate::quick_xml::{
    CollectNamespaces, DeserializeHelper, Deserializer, DeserializerArtifact, DeserializerEvent,
    DeserializerOutput, DeserializerResult, Error, Event, SerializeHelper, Serializer,
    WithDeserializer, WithSerializer,
};

use super::{Attributes, Element, NamespacesShared, Value};

impl<'el> WithSerializer for Element<'el> {
    type Serializer<'x>
        = ElementSerializer<'x, 'el>
    where
        'el: 'x;

    fn serializer<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        let _is_root = is_root;

        Ok(ElementSerializer::new(self, name))
    }
}

/// The element declares its own namespaces when it is serialized.
impl CollectNamespaces for Element<'_> {
    fn collect_namespaces(&self, _: &mut SerializeHelper, _: &mut BytesStart<'_>) {}
}

impl WithDeserializer for Element<'static> {
    type Deserializer = ElementDeserializer;
}

#[derive(Debug)]
pub enum ElementSerializer<'ser, 'el> {
    Start {
        name: Option<&'ser str>,
        element: &'ser Element<'el>,
    },
    End {
        name: Option<&'ser str>,
        element: &'ser Element<'el>,
    },
    NextValue {
        name: Option<&'ser str>,
        element: &'ser Element<'el>,
        values: Iter<'ser, Value<'el>>,
    },
    SubElement {
        name: Option<&'ser str>,
        element: &'ser Element<'el>,
        values: Iter<'ser, Value<'el>>,
        serializer: Box<ElementSerializer<'ser, 'el>>,
    },
    Done,
}

impl<'ser, 'el> ElementSerializer<'ser, 'el> {
    fn new(element: &'ser Element<'el>, name: Option<&'ser str>) -> Self {
        Self::Start { name, element }
    }

    #[allow(clippy::too_many_lines)]
    fn next_item(&mut self, helper: &mut SerializeHelper) -> Result<Option<Event<'ser>>, Error> {
        loop {
            match replace(self, Self::Done) {
                Self::Start { name, element } => {
                    let element_name = name.map_or_else(|| from_utf8(&element.name), Ok)?;
                    let mut start = BytesStart::new(element_name);

                    helper.begin_ns_scope();
                    for (prefix, ns) in &**element.namespaces {
                        let ns = Namespace::new(ns.0.clone().into_owned());
                        let prefix = if prefix.0.is_empty() {
                            None
                        } else {
                            Some(NamespacePrefix::new(prefix.0.clone().into_owned()))
                        };

                        helper.write_xmlns(&mut start, prefix.as_ref(), &ns);
                    }

                    // Unprefixed without own default namespace means no namespace; the
                    // reader keeps `xmlns=""` only as attribute, so it counts as one.
                    let default_attrib = element.attributes.get(&b"xmlns"[..]);
                    let in_no_namespace = !element_name.contains(':')
                        && match element.namespaces.get(&b""[..]) {
                            Some(ns) => ns.0.is_empty(),
                            None => default_attrib.is_none_or(|ns| ns.0.is_empty()),
                        };
                    if in_no_namespace {
                        helper.write_xmlns(&mut start, None, &Namespace::EMPTY);
                    }

                    // Skip xmlns attributes that already have a corresponding
                    // namespaces entry (emitted above via write_xmlns) to avoid
                    // duplicates.
                    let attributes = element
                        .attributes
                        .iter()
                        .filter(|(k, _)| {
                            if *k.0 == b"xmlns"[..] {
                                !(element.namespaces.contains_key(&b""[..])
                                    || (in_no_namespace && default_attrib.is_some()))
                            } else if let Some(prefix) = k.0.strip_prefix(b"xmlns:") {
                                !element.namespaces.contains_key(prefix)
                            } else {
                                true
                            }
                        })
                        .map(|(k, v)| {
                            Ok(Attribute {
                                key: QName(from_utf8(k)?),
                                value: Cow::Borrowed(from_utf8(&v.0)?),
                            })
                        })
                        .collect::<Result<Vec<_>, Utf8Error>>()?;
                    start.extend_attributes(attributes);

                    let event = if element.values.is_empty() {
                        helper.end_ns_scope();

                        Event::Empty(start)
                    } else {
                        let values = element.values.iter();

                        *self = Self::NextValue {
                            name,
                            element,
                            values,
                        };

                        Event::Start(start)
                    };

                    return Ok(Some(event));
                }
                Self::End { name, element } => {
                    let element_name = name.map_or_else(|| from_utf8(&element.name), Ok)?;
                    let end = BytesEnd::new(element_name);
                    let event = Event::End(end);

                    helper.end_ns_scope();

                    return Ok(Some(event));
                }
                Self::NextValue {
                    name,
                    element,
                    mut values,
                } => match values.next() {
                    None => *self = Self::End { name, element },
                    Some(Value::Element(sub)) => {
                        let serializer = Box::new(Self::new(sub, None));

                        *self = Self::SubElement {
                            name,
                            element,
                            values,
                            serializer,
                        };
                    }
                    Some(Value::Comment(comment)) => {
                        *self = Self::NextValue {
                            name,
                            element,
                            values,
                        };

                        return Ok(Some(Event::Comment(comment.borrow())));
                    }
                    Some(Value::CData(cdata)) => {
                        *self = Self::NextValue {
                            name,
                            element,
                            values,
                        };

                        return Ok(Some(Event::CData(cdata.borrow())));
                    }
                    Some(Value::Text(text)) => {
                        *self = Self::NextValue {
                            name,
                            element,
                            values,
                        };

                        return Ok(Some(Event::Text(text.borrow())));
                    }
                },
                Self::SubElement {
                    name,
                    element,
                    values,
                    mut serializer,
                } => match serializer.next(helper) {
                    None => {
                        *self = Self::NextValue {
                            name,
                            element,
                            values,
                        }
                    }
                    Some(event) => {
                        *self = Self::SubElement {
                            name,
                            element,
                            values,
                            serializer,
                        };

                        return event.map(Some);
                    }
                },
                Self::Done => return Ok(None),
            }
        }
    }
}

impl<'ser> Serializer<'ser> for ElementSerializer<'ser, '_> {
    fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
        self.next_item(helper).transpose()
    }
}

#[derive(Debug)]
pub struct ElementDeserializer {
    element: Element<'static>,
    sub: Box<Option<ElementDeserializer>>,
}

impl ElementDeserializer {
    fn new(element: Element<'static>) -> Self {
        Self {
            element,
            sub: Box::new(None),
        }
    }

    fn create_element(
        start: &BytesStart<'_>,
        namespaces: NamespacesShared<'static>,
    ) -> Result<Element<'static>, Error> {
        let name = Cow::Owned(start.name().0.as_bytes().to_owned());
        let mut attributes = Attributes::default();
        for attrib in start.attributes() {
            let attrib = attrib?;
            // `namespaces` has no entry for `xmlns=""`
            if attrib.key.as_namespace_binding().is_none() || attrib.value.is_empty() {
                attributes.push(attrib)?;
            }
        }

        Ok(Element {
            name,
            attributes,
            namespaces,
            values: Vec::new(),
        })
    }
}

impl<'de> Deserializer<'de, Element<'static>> for ElementDeserializer {
    fn init(
        helper: &mut DeserializeHelper,
        event: Event<'de>,
    ) -> DeserializerResult<'de, Element<'static>> {
        match event {
            Event::Start(start) => {
                let namespaces = helper.namespaces();
                let element = Self::create_element(&start, namespaces)?;
                let deserializer = Self::new(element);

                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(deserializer),
                    event: DeserializerEvent::None,
                    allow_any: true,
                })
            }
            Event::Empty(start) => {
                let namespaces = helper.namespaces();
                let element = Self::create_element(&start, namespaces)?;

                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(element),
                    event: DeserializerEvent::None,
                    allow_any: true,
                })
            }
            event => Ok(DeserializerOutput {
                artifact: DeserializerArtifact::None,
                event: DeserializerEvent::Continue(event),
                allow_any: true,
            }),
        }
    }

    fn next(
        mut self,
        helper: &mut DeserializeHelper,
        event: Event<'de>,
    ) -> DeserializerResult<'de, Element<'static>> {
        macro_rules! handle_output {
            ($output:expr) => {{
                let output = $output;

                match output.artifact {
                    DeserializerArtifact::None => (),
                    DeserializerArtifact::Data(element) => {
                        let value = Value::Element(element);

                        self.element.values.push(value);
                    }
                    DeserializerArtifact::Deserializer(sub) => {
                        *self.sub = Some(sub);
                    }
                }

                match output.event {
                    DeserializerEvent::None => None,
                    DeserializerEvent::Break(event) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Deserializer(self),
                            event: DeserializerEvent::Break(event),
                            allow_any: true,
                        })
                    }
                    DeserializerEvent::Continue(event) => Some(event),
                }
            }};
        }

        let event = if let Some(sub) = self.sub.take() {
            let output = sub.next(helper, event)?;

            handle_output!(output)
        } else {
            Some(event)
        };

        let event = match event {
            None => None,
            Some(event @ (Event::Start(_) | Event::Empty(_))) => {
                let output = Self::init(helper, event)?;

                handle_output!(output)
            }
            Some(Event::End(_)) => {
                return Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(self.element),
                    event: DeserializerEvent::None,
                    allow_any: true,
                })
            }
            Some(Event::Text(text)) => {
                let value = Value::Text(text.into_owned());

                self.element.values.push(value);

                None
            }
            Some(Event::CData(cdata)) => {
                let value = Value::CData(cdata.into_owned());

                self.element.values.push(value);

                None
            }
            Some(Event::Comment(comment)) => {
                let value = Value::Comment(comment.into_owned());

                self.element.values.push(value);

                None
            }
            event => event,
        };

        Ok(DeserializerOutput {
            artifact: DeserializerArtifact::Deserializer(self),
            event: event.map_or(DeserializerEvent::None, DeserializerEvent::Break),
            allow_any: true,
        })
    }

    #[allow(clippy::only_used_in_recursion)]
    fn finish(mut self, helper: &mut DeserializeHelper) -> Result<Element<'static>, Error> {
        if let Some(sub) = self.sub.take() {
            let element = sub.finish(helper)?;
            let value = Value::Element(element);

            self.element.values.push(value);
        }

        Ok(self.element)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::str::from_utf8;
    use std::sync::Arc;

    use quick_xml::{events::BytesText, Writer};

    use crate::quick_xml::{DeserializeSync, SerializeSync, SliceReader};
    use crate::xml::Value;

    use super::Element;

    macro_rules! assert_entry {
        ($map:expr, $key:expr, $val:expr) => {
            assert_eq!($map.get(&$key[..]).unwrap().as_ref(), $val);
        };
    }

    macro_rules! assert_element {
        ($value:expr) => {
            if let Value::Element(element) = $value {
                element
            } else {
                panic!("Unexpected value")
            }
        };
    }

    macro_rules! assert_text {
        ($value:expr, $text:expr) => {
            assert!(matches!($value, Value::Text(x) if &**x == $text));
        };
    }

    #[test]
    fn serialize() {
        let mut root = Element::new();
        root.name = b"root".into();

        root.values.push(Value::Text(BytesText::new("\n    ")));

        let mut element = Element::new();
        element.name = b"name".into();
        element.attributes.insert(b"xmlns:ns", b"test");
        element.attributes.insert(b"ns:first", b"bob");
        element.attributes.insert(b"last", b"jones");
        root.values.push(Value::Element(element));

        root.values.push(Value::Text(BytesText::new("\n    ")));

        let mut element = Element::new();
        element.name = b"name".into();
        element.attributes.insert(b"first", b"elizabeth");
        element.attributes.insert(b"last", b"smith");
        root.values.push(Value::Element(element));

        root.values.push(Value::Text(BytesText::new("\n")));

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        root.serialize("names", &mut writer).unwrap();

        let xml = from_utf8(&buffer).unwrap();
        assert_eq!(xml, XML.trim());
    }

    #[test]
    fn deserialize() {
        let mut reader = SliceReader::new(XML.trim());
        let root = Element::deserialize(&mut reader).unwrap();

        assert_eq!(root.name.as_ref(), b"names");
        assert_eq!(root.values.len(), 5);
        assert!(root.attributes.is_empty());
        assert!(root.namespaces.is_empty());

        let mut iter = root.values.iter();

        let value = iter.next().unwrap();
        assert_text!(value, "\n    ");

        let value = iter.next().unwrap();
        let element = assert_element!(value);
        assert_eq!(element.name.as_ref(), b"name");
        assert!(element.values.is_empty());
        assert_eq!(element.attributes.len(), 2);
        assert_entry!(element.attributes, b"ns:first", b"bob");
        assert_entry!(element.attributes, b"last", b"jones");
        assert_eq!(element.namespaces.len(), 1);
        assert_entry!(element.namespaces, b"ns", b"test");

        let value = iter.next().unwrap();
        assert_text!(value, "\n    ");

        let value = iter.next().unwrap();
        let element = assert_element!(value);
        assert_eq!(element.name.as_ref(), b"name");
        assert!(element.values.is_empty());
        assert_eq!(element.attributes.len(), 2);
        assert_entry!(element.attributes, b"first", b"elizabeth");
        assert_entry!(element.attributes, b"last", b"smith");
        assert!(element.namespaces.is_empty());
        assert!(Arc::ptr_eq(&root.namespaces.0, &element.namespaces.0));

        let value = iter.next().unwrap();
        assert_text!(value, "\n");
    }

    const XML: &str = r#"
<names>
    <name xmlns:ns="test" ns:first="bob" last="jones"/>
    <name first="elizabeth" last="smith"/>
</names>
"#;

    #[test]
    fn roundtrip_with_default_namespace() {
        const INPUT: &str = r#"<root xmlns="http://example.com/ns" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><child><value>hello</value></child></root>"#;

        let mut reader = SliceReader::new(INPUT);
        let doc1 = Element::deserialize(&mut reader).unwrap();

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        doc1.serialize("root", &mut writer).unwrap();
        let output = from_utf8(&buffer).unwrap();

        assert!(
            !output.contains("xmlns:=\""),
            "must not produce invalid xmlns:= attribute, got: {output}"
        );
        assert_eq!(
            output.matches("xmlns=").count(),
            1,
            "default namespace xmlns= should appear exactly once, got: {output}"
        );
        assert_eq!(
            output.matches("xmlns:xsi=").count(),
            1,
            "xmlns:xsi= should appear exactly once, got: {output}"
        );

        let mut reader2 = SliceReader::new(output);
        let doc2 = Element::deserialize(&mut reader2).unwrap();
        assert_eq!(doc1, doc2, "round-trip should preserve element equality");
    }

    #[test]
    fn roundtrip_without_namespaces() {
        const INPUT: &str =
            r#"<root><child first="alice" last="jones"/><child first="bob"/></root>"#;

        let mut reader = SliceReader::new(INPUT);
        let doc1 = Element::deserialize(&mut reader).unwrap();

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        doc1.serialize("root", &mut writer).unwrap();
        let output = from_utf8(&buffer).unwrap();

        let mut reader2 = SliceReader::new(output);
        let doc2 = Element::deserialize(&mut reader2).unwrap();
        assert_eq!(doc1, doc2);
    }

    #[test]
    fn roundtrip_with_prefixed_namespace_only() {
        const INPUT: &str =
            r#"<root xmlns:ns="http://example.com/ns"><ns:child>text</ns:child></root>"#;

        let mut reader = SliceReader::new(INPUT);
        let doc1 = Element::deserialize(&mut reader).unwrap();

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        doc1.serialize("root", &mut writer).unwrap();
        let output = from_utf8(&buffer).unwrap();

        assert!(
            !output.contains("xmlns:=\""),
            "must not produce invalid xmlns:= attribute, got: {output}"
        );
        assert_eq!(
            output.matches("xmlns:ns=").count(),
            1,
            "xmlns:ns= should appear exactly once, got: {output}"
        );

        let mut reader2 = SliceReader::new(output);
        let doc2 = Element::deserialize(&mut reader2).unwrap();
        assert_eq!(doc1, doc2);
    }

    /// XML Namespaces 1.0 §6.2: `xmlns=""` undeclares the default namespace.
    #[test]
    fn roundtrip_default_namespace_undeclaration() {
        const INPUT: &str = r#"<root xmlns="http://example.com/ns"><child xmlns=""><value>plain</value></child></root>"#;

        let mut reader = SliceReader::new(INPUT);
        let doc1 = Element::deserialize(&mut reader).unwrap();

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        doc1.serialize("root", &mut writer).unwrap();
        let output = from_utf8(&buffer).unwrap();

        assert!(
            !output.contains("xmlns:=\""),
            "must not produce invalid xmlns:= attribute, got: {output}"
        );

        let mut reader2 = SliceReader::new(output);
        let doc2 = Element::deserialize(&mut reader2).unwrap();
        assert_eq!(doc1, doc2);
    }

    /// XML Namespaces 1.0 §6.1: inner declaration shadows outer with same prefix.
    #[test]
    fn roundtrip_prefix_rebinding() {
        const INPUT: &str = r#"<root xmlns:ns="http://ns1"><ns:child xmlns:ns="http://ns2"><ns:value>text</ns:value></ns:child></root>"#;

        let mut reader = SliceReader::new(INPUT);
        let doc1 = Element::deserialize(&mut reader).unwrap();

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        doc1.serialize("root", &mut writer).unwrap();
        let output = from_utf8(&buffer).unwrap();

        assert!(
            output.contains(r#"xmlns:ns="http://ns1""#),
            "parent ns binding must be present, got: {output}"
        );
        assert!(
            output.contains(r#"xmlns:ns="http://ns2""#),
            "child ns rebinding must be present, got: {output}"
        );

        let mut reader2 = SliceReader::new(output);
        let doc2 = Element::deserialize(&mut reader2).unwrap();
        assert_eq!(doc1, doc2);
    }

    /// Inherited namespaces must not be re-declared on child elements.
    #[test]
    fn roundtrip_inherited_namespace_not_redeclared() {
        const INPUT: &str = r#"<root xmlns:ns="http://example.com"><ns:child><ns:value>text</ns:value></ns:child></root>"#;

        let mut reader = SliceReader::new(INPUT);
        let doc1 = Element::deserialize(&mut reader).unwrap();

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        doc1.serialize("root", &mut writer).unwrap();
        let output = from_utf8(&buffer).unwrap();

        assert_eq!(
            output.matches(r"xmlns:ns=").count(),
            1,
            "xmlns:ns= should appear only on root, not redeclared on children, got: {output}"
        );

        let mut reader2 = SliceReader::new(output);
        let doc2 = Element::deserialize(&mut reader2).unwrap();
        assert_eq!(doc1, doc2);
    }

    /// Xmlns declarations added only via `.attribute()` (without a
    /// corresponding `.namespace()` entry) must be emitted verbatim.
    #[test]
    fn attribute_only_xmlns_is_preserved() {
        let el = Element::new()
            .name(b"root".as_ref())
            .attribute(b"xmlns:foo".as_ref(), b"http://foo.example".as_ref())
            .attribute(b"foo:bar".as_ref(), b"value".as_ref());

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        el.serialize("root", &mut writer).unwrap();
        let output = from_utf8(&buffer).unwrap();

        assert!(
            output.contains(r#"xmlns:foo="http://foo.example""#),
            "xmlns:foo must be preserved, got: {output}"
        );
        assert!(
            output.contains(r#"foo:bar="value""#),
            "foo:bar attribute must be preserved, got: {output}"
        );
    }

    /// Namespace values are stored as raw (still escaped) attribute values and
    /// must not be escaped a second time on serialization.
    #[test]
    fn roundtrip_namespace_with_entity() {
        const INPUT: &str = r#"<root xmlns:a="urn:x?a&amp;b"><a:child/></root>"#;

        let mut reader = SliceReader::new(INPUT);
        let doc1 = Element::deserialize(&mut reader).unwrap();

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);
        doc1.serialize("root", &mut writer).unwrap();
        let output = from_utf8(&buffer).unwrap();

        assert!(
            output.contains(r#"xmlns:a="urn:x?a&amp;b""#),
            "namespace must not be escaped twice, got: {output}"
        );
    }

    /// Attributes with a non-UTF-8 key must be reported, not dropped.
    #[test]
    fn serialize_invalid_utf8_attribute_key_fails() {
        let el = Element::new()
            .name(b"root".as_ref())
            .attribute(b"\xFF".as_ref(), b"value".as_ref());

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);

        assert!(el.serialize("root", &mut writer).is_err());
    }

    /// Attributes with a non-UTF-8 value must be reported, not replaced.
    #[test]
    fn serialize_invalid_utf8_attribute_value_fails() {
        let el = Element::new()
            .name(b"root".as_ref())
            .attribute(b"key".as_ref(), b"\xFF".as_ref());

        let mut buffer = Vec::new();
        let mut writer = Writer::new(&mut buffer);

        assert!(el.serialize("root", &mut writer).is_err());
    }

    const NESTED: &str = r#"<r xmlns:a="urn:a" xmlns:b="urn:b"><b:blob><b:inner/></b:blob></r>"#;

    /// Serializes the child of [`NESTED`] alone, so its inherited namespaces
    /// are not declared by a parent.
    fn write_nested_child() -> (Element<'static>, String) {
        let root = Element::deserialize(&mut SliceReader::new(NESTED)).unwrap();
        let child = assert_element!(root.values.into_iter().next().unwrap());

        let mut buffer = Vec::new();
        child
            .serialize("b:blob", &mut Writer::new(&mut buffer))
            .unwrap();

        (child, String::from_utf8(buffer).unwrap())
    }

    #[test]
    fn roundtrip_nested_element_with_inherited_namespaces() {
        let (child, output) = write_nested_child();
        let reread = Element::deserialize(&mut SliceReader::new(&output)).unwrap();

        assert_eq!(child, reread, "written: {output}");
    }

    #[test]
    fn nested_element_declares_inherited_namespaces() {
        let (_, output) = write_nested_child();

        assert!(output.contains(r#"xmlns:a="urn:a""#), "got: {output}");
        assert!(output.contains(r#"xmlns:b="urn:b""#), "got: {output}");
    }

    #[test]
    fn text_joins_text_and_cdata_without_comments_and_children() -> Result<(), Box<dyn Error>> {
        assert_eq!(accessors()?.text(), "onetwo & ");

        Ok(())
    }

    #[test]
    fn child_elements_skips_everything_else() -> Result<(), Box<dyn Error>> {
        let root = accessors()?;
        let names: Vec<_> = root
            .child_elements()
            .into_iter()
            .map(|x| x.name.as_ref())
            .collect();

        assert_eq!(names, [&b"a:k"[..], &b"b"[..]]);

        Ok(())
    }

    #[test]
    fn attribute_value_unescapes() -> Result<(), Box<dyn Error>> {
        let root = accessors()?;

        assert_eq!(root.attribute_value("x")?.as_deref(), Some("1 & 2"));
        assert_eq!(root.attribute_value("missing")?, None);
        assert!(root.attribute_value("bad").is_err());

        Ok(())
    }

    #[test]
    fn resolve_prefix_finds_bound_prefixes() -> Result<(), Box<dyn Error>> {
        let root = accessors()?;

        assert_eq!(root.resolve_prefix("a")?, Some("urn:a"));
        assert_eq!(root.resolve_prefix("")?, Some("urn:d"));
        assert_eq!(root.resolve_prefix("unbound")?, None);

        Ok(())
    }

    const ACCESSORS: &str = r#"<r xmlns="urn:d" xmlns:a="urn:a" x="1 &amp; 2" bad="&nope;">one<!--c--><a:k/>two<![CDATA[ & ]]><b/></r>"#;

    fn accessors() -> Result<Element<'static>, Box<dyn Error>> {
        Ok(Element::deserialize(&mut SliceReader::new(ACCESSORS))?)
    }
}
