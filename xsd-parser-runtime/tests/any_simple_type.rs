//! The list and binary variants of [`AnySimpleType`] are written with the text and the
//! `xsi:type` of their `XSD` type, and the text of `xs:base64Binary` is checked on reading.

#![cfg(feature = "quick-xml")]

use std::error::Error;

use quick_xml::Writer;
use xsd_parser_runtime::{
    quick_xml::{DeserializeSync, ErrorKind, SerializeSync, SliceReader},
    xml::AnySimpleType,
};

const XSI: &str = r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#;
const XS: &str = r#"xmlns:xs="http://www.w3.org/2001/XMLSchema""#;

#[test]
fn binary_and_list_variants_are_written_with_text_and_type() -> Result<(), Box<dyn Error>> {
    let list = |x: &[&str]| x.iter().map(ToString::to_string).collect::<Vec<_>>();
    let cases = [
        (
            AnySimpleType::HexBinary(vec![0x0A, 0xFF]),
            "hexBinary",
            "0AFF",
        ),
        (
            AnySimpleType::from_base64_str("AQID").ok_or("not accepted")?,
            "base64Binary",
            "AQID",
        ),
        (
            AnySimpleType::NmTokens(list(&["a", "b"])),
            "NMTOKENS",
            "a b",
        ),
        (
            AnySimpleType::IdRefs(list(&["x", "y", "z"])),
            "IDREFS",
            "x y z",
        ),
        (AnySimpleType::Entities(list(&["e"])), "ENTITIES", "e"),
    ];

    for (value, type_, text) in cases {
        let mut buffer = Vec::new();
        value.serialize("root", &mut Writer::new(&mut buffer))?;

        assert_eq!(
            String::from_utf8(buffer)?,
            format!(r#"<root {XSI} {XS} xsi:type="xs:{type_}">{text}</root>"#),
        );
    }

    Ok(())
}

#[test]
#[cfg(feature = "base64")]
fn invalid_base64_binary_is_rejected() {
    let xml = format!(r#"<root {XSI} {XS} xsi:type="xs:base64Binary">!!!</root>"#);
    let error = AnySimpleType::deserialize(&mut SliceReader::new(&xml)).unwrap_err();

    assert!(matches!(error.kind, ErrorKind::InvalidData(_)));
    assert_eq!(error.to_string(), r#"Invalid data: `"!!!"`; position=141"#);
}
