//! The methods of the XML types that unescape or push attribute values return their errors
//! to the caller of the `quick_xml` module, where they have to arrive as the same
//! [`ErrorKind`] with the same text.

#![cfg(feature = "quick-xml")]

use std::borrow::Cow;

use encoding_rs::{UTF_16LE, UTF_8};
use quick_xml::{escape::resolve_predefined_entity, events::attributes::Attribute, name::QName};
use xsd_parser_runtime::{
    quick_xml::{Error, ErrorKind},
    xml::{AnyAttributes, AnyElement, AttributeValue},
};

const ESCAPE_TEXT: &str = "Escape Error: message=at 1..6: unrecognized entity `bogus`";
const ENCODING_TEXT_UTF_8: &str = "Encoding Error: message=cannot decode input using UTF-8";
const ENCODING_TEXT_UTF_16: &str = "Encoding Error: message=cannot decode input using UTF-16LE";

#[test]
fn push_duplicate_attribute() {
    let mut attributes = AnyAttributes::default();
    let attribute = || Attribute {
        key: QName("a"),
        value: Cow::Borrowed("1"),
    };

    attributes.push(attribute()).unwrap();
    let error = convert(attributes.push(attribute())).unwrap_err();

    assert!(matches!(error.kind, ErrorKind::DuplicateAttribute(_)));
    assert_eq!(error.to_string(), "Duplicated attribute: name=\"a\"");
    assert_eq!(attributes.len(), 1);
}

#[test]
fn unescape_methods_report_the_escape_error() {
    let value = AttributeValue(Cow::Borrowed(b"&bogus;"));

    let errors = [
        value.unescape(),
        value.unescape_with(|_| None),
        value.decode_and_unescape(UTF_8),
        value.decode_and_unescape_with(UTF_8, resolve_predefined_entity),
    ]
    .map(|result| convert(result).unwrap_err());

    for error in errors {
        assert!(matches!(error.kind, ErrorKind::EscapeError(_)));
        assert_eq!(error.to_string(), ESCAPE_TEXT);
    }
}

#[test]
fn unescape_methods_report_the_encoding_error() {
    let value = AttributeValue(Cow::Borrowed(b"\xFF"));

    let errors = [
        value.unescape(),
        value.unescape_with(|_| None),
        value.decode_and_unescape(UTF_8),
        value.decode_and_unescape_with(UTF_8, resolve_predefined_entity),
    ]
    .map(|result| convert(result).unwrap_err());

    for error in errors {
        assert!(matches!(error.kind, ErrorKind::EncodingError(_)));
        assert_eq!(error.to_string(), ENCODING_TEXT_UTF_8);
    }

    let odd_length = AttributeValue(Cow::Borrowed(b"a"));
    let error = convert(odd_length.decode_and_unescape(UTF_16LE)).unwrap_err();

    assert!(matches!(error.kind, ErrorKind::EncodingError(_)));
    assert_eq!(error.to_string(), ENCODING_TEXT_UTF_16);
}

#[test]
fn attribute_value_reports_the_escape_and_the_encoding_error() {
    let mut element = AnyElement::new();
    element.attributes.insert(&b"escape"[..], &b"&bogus;"[..]);
    element.attributes.insert(&b"encoding"[..], &b"\xFF"[..]);

    let error = convert(element.attribute_value("escape")).unwrap_err();

    assert!(matches!(error.kind, ErrorKind::EscapeError(_)));
    assert_eq!(error.to_string(), ESCAPE_TEXT);

    let error = convert(element.attribute_value("encoding")).unwrap_err();

    assert!(matches!(error.kind, ErrorKind::EncodingError(_)));
    assert_eq!(error.to_string(), ENCODING_TEXT_UTF_8);
}

fn convert<T, E>(result: Result<T, E>) -> Result<T, Error>
where
    Error: From<E>,
{
    Ok(result?)
}
