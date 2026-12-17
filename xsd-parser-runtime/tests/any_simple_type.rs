//! [`AnySimpleType`] is written with the text and the `xsi:type` of its built-in type, and
//! the text is checked against the type on reading.

#![cfg(feature = "quick-xml")]

use std::collections::HashSet;
use std::error::Error;

use quick_xml::{events::BytesStart, Writer};
use xsd_parser_runtime::{
    misc::Namespace,
    quick_xml::{
        DeserializeSync, Error as XmlError, ErrorKind, SerializeBytes, SerializeHelper,
        SerializeSync, Serializer, SliceReader, WithSerializer,
    },
    xml::{AnySimpleType, BuiltInType, SimpleValue, TypedValue},
};

const XSI: &str = r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#;
const XS: &str = r#"xmlns:xs="http://www.w3.org/2001/XMLSchema""#;

/// The name of every built-in type, except `xs:anyAtomicType` which has no values, with a
/// text that is written back as it is.
const ROUND_TRIP: &[(&str, &str)] = &[
    ("anySimpleType", "a b"),
    ("string", "text"),
    ("normalizedString", "a b"),
    ("token", "a b"),
    ("language", "en-US"),
    ("NMTOKEN", "a:b"),
    ("NMTOKENS", "a b"),
    ("Name", "a:b"),
    ("NCName", "ab"),
    ("ID", "id1"),
    ("IDREF", "id1"),
    ("IDREFS", "a b"),
    ("ENTITY", "e1"),
    ("ENTITIES", "e1 e2"),
    ("anyURI", "http://x/y"),
    ("boolean", "true"),
    ("decimal", "1.5"),
    ("float", "1.5"),
    ("double", "1.0E6"),
    ("duration", "P1Y2M3DT4H5M6.5S"),
    ("yearMonthDuration", "P1Y2M"),
    ("dayTimeDuration", "P1DT2H"),
    ("dateTime", "2000-01-01T00:00:00Z"),
    ("dateTimeStamp", "2000-01-01T00:00:00+01:00"),
    ("date", "2000-01-01"),
    ("time", "12:30:00"),
    ("gYearMonth", "2000-01"),
    ("gYear", "2000"),
    ("gMonthDay", "--02-29"),
    ("gMonth", "--02"),
    ("gDay", "---31"),
    ("hexBinary", "0AFF"),
    ("base64Binary", "AQID"),
    ("QName", "xs:string"),
    ("NOTATION", "xs:note"),
    ("integer", "-12"),
    ("nonPositiveInteger", "-5"),
    ("negativeInteger", "-1"),
    ("nonNegativeInteger", "0"),
    ("positiveInteger", "1"),
    ("long", "9223372036854775807"),
    ("int", "-1"),
    ("short", "1"),
    ("byte", "-128"),
    ("unsignedLong", "18446744073709551615"),
    ("unsignedInt", "1"),
    ("unsignedShort", "1"),
    ("unsignedByte", "255"),
];

#[test]
fn binary_and_list_variants_are_written_with_text_and_type() -> Result<(), Box<dyn Error>> {
    let cases = [
        (BuiltInType::HexBinary, "0AFF", "0AFF"),
        (BuiltInType::Base64Binary, "AQID", "AQID"),
        (BuiltInType::NmTokens, "a  b", "a b"),
        (BuiltInType::IdRefs, "x y z", "x y z"),
        (BuiltInType::Entities, "e", "e"),
    ];

    for (type_, input, text) in cases {
        let value = AnySimpleType::from(TypedValue::parse(type_, input, |_| None)?);

        assert_eq!(
            write(&value)?,
            format!(
                r#"<root {XSI} {XS} xsi:type="xs:{}">{text}</root>"#,
                type_.name()
            ),
        );
    }

    Ok(())
}

#[test]
fn invalid_base64_binary_is_rejected() {
    let xml = format!(r#"<root {XSI} {XS} xsi:type="xs:base64Binary">!!!</root>"#);
    let error = AnySimpleType::deserialize(&mut SliceReader::new(&xml)).unwrap_err();

    assert!(matches!(error.kind, ErrorKind::InvalidData(_)));
    assert_eq!(error.to_string(), r#"Invalid data: `"!!!"`; position=141"#);
}

#[test]
fn decimal_keeps_every_digit() -> Result<(), Box<dyn Error>> {
    let xml =
        format!(r#"<root {XSI} {XS} xsi:type="xs:decimal">0.1000000000000000000000001</root>"#);
    let value = read(&xml)?;

    assert_eq!(write(&value)?, xml);

    Ok(())
}

#[test]
fn every_built_in_type_survives_writing_and_reading() -> Result<(), Box<dyn Error>> {
    assert_eq!(ROUND_TRIP.len() + 1, 49);
    let names = ROUND_TRIP.iter().map(|x| x.0).collect::<HashSet<_>>();
    assert_eq!(names.len(), ROUND_TRIP.len());

    for &(name, text) in ROUND_TRIP {
        let xml = format!(r#"<root {XSI} {XS} xsi:type="xs:{name}">{text}</root>"#);
        let value = read(&xml)?;

        let AnySimpleType::Typed(typed) = &value else {
            return Err(format!("xs:{name} was read as unknown").into());
        };
        assert_eq!(typed.type_().name(), name);
        assert_eq!(write(&value)?, xml);
        assert_eq!(read(&write(&value)?)?, value);
    }

    Ok(())
}

#[test]
fn text_is_normalized_by_the_type() -> Result<(), Box<dyn Error>> {
    let cases = [
        ("decimal", "1.50", "1.5"),
        ("integer", "+007", "7"),
        ("boolean", "1", "true"),
        ("token", " a   b ", "a b"),
        ("hexBinary", "0aff", "0AFF"),
        ("base64Binary", "AQ ID", "AQID"),
        ("dateTime", "2000-01-01T24:00:00", "2000-01-02T00:00:00"),
    ];

    for (name, text, written) in cases {
        let value = read(&format!(
            r#"<root {XSI} {XS} xsi:type="xs:{name}">{text}</root>"#
        ))?;

        assert_eq!(
            write(&value)?,
            format!(r#"<root {XSI} {XS} xsi:type="xs:{name}">{written}</root>"#)
        );
    }

    Ok(())
}

#[test]
fn value_without_a_built_in_type_stays_unknown() -> Result<(), Box<dyn Error>> {
    let cases = [
        format!(r#"<root {XSI} xmlns:my="urn:my" xsi:type="my:int">abc</root>"#),
        format!(r#"<root {XSI} {XS} xsi:type="xs:unknownType">1</root>"#),
        format!(r#"<root {XSI} {XS} xsi:type="xs:anyType">1</root>"#),
        format!(r#"<root {XSI} xmlns:xs="urn:other" xsi:type="xs:int">abc</root>"#),
        r"<root>abc</root>".to_string(),
    ];

    for xml in cases {
        let value = read(&xml)?;

        assert!(
            matches!(value, AnySimpleType::Unknown { .. }),
            "`{xml}` was not read as unknown"
        );
        assert_eq!(read(&write(&value)?)?, value);
    }

    let value = read(&format!(
        r#"<root {XSI} xmlns:my="urn:my" xsi:type="my:int">abc</root>"#
    ))?;
    let AnySimpleType::Unknown { type_, content, .. } = value else {
        return Err("not read as unknown".into());
    };

    assert_eq!(content, "abc");
    assert_eq!(
        type_.as_ref().and_then(|x| x.namespace()),
        Some(&Namespace::new_const(b"urn:my"))
    );

    Ok(())
}

#[test]
fn names_keep_their_namespace() -> Result<(), Box<dyn Error>> {
    for name in ["QName", "NOTATION"] {
        let value = read(&format!(
            r#"<root {XSI} {XS} xmlns:p="urn:p" xsi:type="xs:{name}">p:local</root>"#
        ))?;

        assert_eq!(namespace_of(&value)?, "urn:p");
        assert_eq!(local_name_of(&value)?, "local");

        let written = write(&value)?;
        let again = read(&written)?;

        assert_eq!(again, value);
        assert_eq!(namespace_of(&again)?, "urn:p");
    }

    Ok(())
}

#[test]
fn prefix_xml_is_bound_in_a_name() -> Result<(), Box<dyn Error>> {
    for name in ["QName", "NOTATION"] {
        let value = read(&format!(
            r#"<root {XSI} {XS} xsi:type="xs:{name}">xml:lang</root>"#
        ))?;

        assert_eq!(
            namespace_of(&value)?,
            "http://www.w3.org/XML/1998/namespace"
        );
        assert_eq!(local_name_of(&value)?, "lang");
    }

    Ok(())
}

#[test]
fn type_is_read_without_the_white_space_around_it() -> Result<(), Box<dyn Error>> {
    let value = read(&format!(r#"<root {XSI} {XS} xsi:type=" xs:int ">5</root>"#))?;

    assert!(matches!(&value, AnySimpleType::Typed(x) if x.type_() == BuiltInType::Int));

    Ok(())
}

#[test]
fn name_without_namespace_is_not_written_in_a_declared_default_namespace(
) -> Result<(), Box<dyn Error>> {
    let namespace = Namespace::new_const(b"urn:d");
    let declared = |inner_empty: bool| {
        let mut helper = SerializeHelper::default();
        helper.begin_ns_scope();
        helper.write_xmlns(&mut BytesStart::new("outer"), None, &namespace);
        if inner_empty {
            helper.begin_ns_scope();
            helper.write_xmlns(&mut BytesStart::new("inner"), None, &Namespace::EMPTY);
        }

        helper
    };
    let configured = || SerializeHelper::default().with_default_namespace(namespace.clone());

    for type_ in [BuiltInType::QName, BuiltInType::Notation] {
        let value = AnySimpleType::from(TypedValue::parse(type_, "b", |_| None)?);

        let error = write_element(&value, &mut declared(false)).unwrap_err();
        assert!(matches!(error.kind, ErrorKind::InvalidData(_)), "{error}");
        let error = value.serialize_bytes(&mut declared(false)).unwrap_err();
        assert!(matches!(error.kind, ErrorKind::InvalidData(_)), "{error}");

        for mut helper in [SerializeHelper::default(), configured(), declared(true)] {
            assert!(write_element(&value, &mut helper)?.ends_with(">b</v>"));
        }
        for mut helper in [SerializeHelper::default(), configured(), declared(true)] {
            assert_eq!(value.serialize_bytes(&mut helper)?, Some("b".into()));
        }
    }

    Ok(())
}

#[test]
fn name_with_a_prefix_that_is_taken_is_written_with_a_new_prefix() -> Result<(), Box<dyn Error>> {
    let namespace = |_: &str| Some(Namespace::new_const(b"urn:p"));
    let value = AnySimpleType::from(TypedValue::parse(
        BuiltInType::QName,
        "xsi:local",
        namespace,
    )?);

    let written = write(&value)?;
    let again = read(&written)?;

    assert!(!written.contains(">xsi:local<"), "{written}");
    assert_eq!(again, value);
    assert_eq!(namespace_of(&again)?, "urn:p");
    assert_eq!(local_name_of(&again)?, "local");

    Ok(())
}

#[test]
fn unbound_prefix_of_a_name_is_rejected() {
    let xml = format!(r#"<root {XSI} {XS} xsi:type="xs:QName">q:local</root>"#);
    let error = AnySimpleType::deserialize(&mut SliceReader::new(&xml)).unwrap_err();

    assert!(matches!(error.kind, ErrorKind::InvalidData(_)));
}

#[test]
fn text_that_is_no_value_of_the_type_is_rejected() {
    let cases = [
        ("byte", "200"),
        ("boolean", "yes"),
        ("integer", "1.5"),
        ("decimal", "1e3"),
        ("date", "2000-13-01"),
        ("hexBinary", "0AF"),
        ("NCName", "a:b"),
        ("anyAtomicType", "1"),
    ];

    for (name, text) in cases {
        let xml = format!(r#"<root {XSI} {XS} xsi:type="xs:{name}">{text}</root>"#);
        let error = AnySimpleType::deserialize(&mut SliceReader::new(&xml)).unwrap_err();

        assert!(
            matches!(error.kind, ErrorKind::InvalidData(_)),
            "xs:{name} `{text}`: {error}"
        );
    }
}

#[test]
fn value_beyond_a_limit_is_rejected_as_not_supported() {
    let digits = "1".repeat(10_001);
    let cases = [("integer", digits.as_str()), ("gYear", "10000")];

    for (name, text) in cases {
        let xml = format!(r#"<root {XSI} {XS} xsi:type="xs:{name}">{text}</root>"#);
        let error = AnySimpleType::deserialize(&mut SliceReader::new(&xml)).unwrap_err();

        assert!(
            matches!(error.kind, ErrorKind::ValueNotSupported(_)),
            "xs:{name} `{text}`: {error}"
        );
    }
}

fn read(xml: &str) -> Result<AnySimpleType, Box<dyn Error>> {
    Ok(AnySimpleType::deserialize(&mut SliceReader::new(xml))?)
}

fn write(value: &AnySimpleType) -> Result<String, Box<dyn Error>> {
    let mut buffer = Vec::new();
    value.serialize("root", &mut Writer::new(&mut buffer))?;

    Ok(String::from_utf8(buffer)?)
}

fn write_element(value: &AnySimpleType, helper: &mut SerializeHelper) -> Result<String, XmlError> {
    let mut serializer = value.serializer(Some("v"), false)?;
    let mut writer = Writer::new(Vec::new());
    while let Some(event) = serializer.next(helper) {
        writer.write_event(event?).map_err(XmlError::from)?;
    }

    Ok(String::from_utf8_lossy(&writer.into_inner()).into_owned())
}

fn namespace_of(value: &AnySimpleType) -> Result<String, Box<dyn Error>> {
    let name = name_of(value)?;
    let namespace = name.namespace().ok_or("the name has no namespace")?;

    Ok(String::from_utf8(namespace.as_ref().to_vec())?)
}

fn local_name_of(value: &AnySimpleType) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(name_of(value)?.local_name().to_vec())?)
}

fn name_of(value: &AnySimpleType) -> Result<&xsd_parser_runtime::xml::QName, Box<dyn Error>> {
    match value {
        AnySimpleType::Typed(typed) => match typed.value() {
            SimpleValue::QName(name) | SimpleValue::Notation(name) => Ok(name),
            _ => Err("not a name".into()),
        },
        AnySimpleType::Unknown { .. } => Err("unknown value".into()),
    }
}
