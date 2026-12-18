#![cfg(not(feature = "base64"))]

use xsd_parser::{
    config::{OptimizerFlags, SerdeXmlRsVersion},
    Config, IdentType,
};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default()
        .without_optimizer_flags(OptimizerFlags::USE_UNRESTRICTED_BASE_TYPE_SIMPLE)
        .with_generate([(IdentType::Element, "tns:Root")])
}

/// The serde tests also cover the string types that are no build-in types.
fn serde_config() -> Config {
    config().with_generate([
        (IdentType::Element, "tns:Root"),
        (IdentType::Element, "tns:Code"),
        (IdentType::Element, "tns:Label"),
    ])
}

#[cfg(not(feature = "update-expectations"))]
macro_rules! check_obj {
    ($module:ident, $obj:expr) => {{
        use $module::RootTypeContent;

        let obj = $obj;

        let mut it = obj.content.into_iter();
        assert!(matches!(it.next(), Some(RootTypeContent::NegativeDecimal(x)) if x.eq(&-1234.56_f64)));
        assert!(matches!(it.next(), Some(RootTypeContent::PositiveDecimal(x)) if x.eq(&0.01_f64)));
        assert!(matches!(it.next(), Some(RootTypeContent::RestrictedString(x)) if *x == "Abcdef"));
        assert!(matches!(it.next(), Some(RootTypeContent::HexType(x)) if x.as_str() == "a1f3e8b2c9d4f6e7a2b3c4d5e6f7a8b9"));
        assert!(matches!(it.next(), Some(RootTypeContent::Base64Type(x)) if x.as_str() == "QUJDREVGR0hJSktMTU5PUA=="));
        assert!(it.next().is_none());
    }};
}

#[cfg(not(feature = "update-expectations"))]
macro_rules! test_obj {
    ($module:ident) => {{
        use $module::{Base64Type, HexType, RootType, RootTypeContent};

        RootType {
            content: vec![
                RootTypeContent::NegativeDecimal((-1234.56_f64).try_into().unwrap()),
                RootTypeContent::PositiveDecimal(0.011_f64.try_into().unwrap()),
                RootTypeContent::RestrictedString(String::from("Abcdef").try_into().unwrap()),
                RootTypeContent::HexType(HexType(xsd_parser_types::xml::HexString(String::from(
                    "a1f3e8b2c9d4f6e7a2b3c4d5e6f7a8b9",
                )))),
                RootTypeContent::Base64Type(Base64Type(xsd_parser_types::xml::Base64String(
                    String::from("QUJDREVGR0hJSktMTU5PUA=="),
                ))),
            ],
        }
    }};
}

/* default */

#[test]
fn generate_default() {
    generate_test(
        "tests/feature/facets/schema.xsd",
        "tests/feature/facets/expected/default.rs",
        config(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod default {
    #![allow(unused_imports)]

    include!("expected/default.rs");
}

/* quick_xml */

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/facets/schema.xsd",
        "tests/feature/facets/expected/quick_xml.rs",
        config().with_quick_xml(),
    );
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_quick_xml() {
    use quick_xml::RootType;

    let obj = crate::utils::quick_xml_read_test::<RootType, _>(
        "tests/feature/facets/example/default.xml",
    );

    check_obj!(quick_xml, obj);
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn write_quick_xml() {
    let obj = test_obj!(quick_xml);

    crate::utils::quick_xml_write_test(&obj, "Values", "tests/feature/facets/example/default.xml");
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_quick_xml_collapses_whitespace_before_validation() {
    use quick_xml::NegativeDecimalType;
    use xsd_parser_types::quick_xml::{DeserializeBytes, DeserializeHelper};

    // `xs:decimal` collapses whitespace, so the facets are checked on the
    // collapsed value.
    let mut helper = DeserializeHelper::default();
    let value = NegativeDecimalType::deserialize_bytes(&mut helper, b" \t-1234.56\n ");

    assert!(matches!(value, Ok(x) if *x == -1234.56_f64));
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    #![allow(unused_imports)]

    include!("expected/quick_xml.rs");
}

/* serde_xml_rs */

#[test]
fn generate_serde_xml_rs() {
    generate_test(
        "tests/feature/facets/schema.xsd",
        "tests/feature/facets/expected/serde_xml_rs.rs",
        serde_config().with_serde_xml_rs(SerdeXmlRsVersion::Version08AndAbove),
    );
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_serde_xml_rs() {
    use serde_xml_rs::RootType;

    let obj = crate::utils::serde_xml_rs_read_test::<RootType, _>(
        "tests/feature/facets/example/default.xml",
    );

    check_obj!(serde_xml_rs, obj);
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_serde_xml_rs_checks_facets() {
    use serde_xml_rs::{Code, Label, RestrictedStringType};

    let value = ::serde_xml_rs::from_str::<RestrictedStringType>(
        "<RestrictedString>Abcdefghijkl</RestrictedString>",
    );

    assert!(value.is_err());

    let value = ::serde_xml_rs::from_str::<RestrictedStringType>(
        "<RestrictedString>abcdef</RestrictedString>",
    );

    assert!(value.is_err());

    let value = ::serde_xml_rs::from_str::<Code>("<Code>ABC</Code>");

    assert!(matches!(value, Ok(x) if *x == "ABC"));

    let value = ::serde_xml_rs::from_str::<Code>("<Code>abc</Code>");

    assert!(value.is_err());

    let value = ::serde_xml_rs::from_str::<Label>("<Label>a b</Label>");

    assert!(matches!(value, Ok(x) if *x == "a b"));

    let value = ::serde_xml_rs::from_str::<Label>("<Label>A</Label>");

    assert!(value.is_err());
}

#[cfg(not(feature = "update-expectations"))]
mod serde_xml_rs {
    #![allow(unused_imports)]

    include!("expected/serde_xml_rs.rs");
}

/* serde_quick_xml */

#[test]
fn generate_serde_quick_xml() {
    generate_test(
        "tests/feature/facets/schema.xsd",
        "tests/feature/facets/expected/serde_quick_xml.rs",
        serde_config().with_serde_quick_xml(),
    );
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_serde_quick_xml_checks_facets() {
    use serde_quick_xml::{Code, Label, RestrictedStringType};

    let value = ::quick_xml::de::from_str::<RestrictedStringType>(
        "<RestrictedString>Abcdefghijkl</RestrictedString>",
    );

    assert!(value.is_err());

    let value = ::quick_xml::de::from_str::<RestrictedStringType>(
        "<RestrictedString>abcdef</RestrictedString>",
    );

    assert!(value.is_err());

    let value = ::quick_xml::de::from_str::<RestrictedStringType>(
        "<RestrictedString>  Abcdef  </RestrictedString>",
    );

    assert!(matches!(value, Ok(x) if *x == "Abcdef"));

    let value = ::quick_xml::de::from_str::<Code>("<Code>ABC</Code>");

    assert!(matches!(value, Ok(x) if *x == "ABC"));

    let value = ::quick_xml::de::from_str::<Code>("<Code>abc</Code>");

    assert!(value.is_err());

    let value = ::quick_xml::de::from_str::<Label>("<Label>a b</Label>");

    assert!(matches!(value, Ok(x) if *x == "a b"));

    let value = ::quick_xml::de::from_str::<Label>("<Label>A</Label>");

    assert!(value.is_err());
}

#[cfg(not(feature = "update-expectations"))]
mod serde_quick_xml {
    #![allow(unused_imports)]

    include!("expected/serde_quick_xml.rs");
}
