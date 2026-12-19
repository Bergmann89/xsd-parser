use xsd_parser::{config::Schema, generate, Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/boolean_lexical_space/schema.xsd",
        "tests/feature/boolean_lexical_space/expected/quick_xml.rs",
        Config::test_default()
            .with_quick_xml_deserialize()
            .with_generate([(IdentType::Element, "tns:Root")]),
    );
}

#[test]
fn generator_accepts_only_xsd_boolean_defaults() {
    for valid in ["true", "1", "false", "0", " \ttrue\r\n ", " 0 "] {
        let schema = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:tns="http://example.com"
    targetNamespace="http://example.com">
    <xs:element name="Root">
        <xs:complexType>
            <xs:attribute name="flag" type="xs:boolean" default="{valid}" />
        </xs:complexType>
    </xs:element>
</xs:schema>"#
        );

        let config = Config::test_default()
            .with_schema(Schema::schema(schema))
            .with_generate([(IdentType::Element, "tns:Root")]);

        assert!(
            generate(config).is_ok(),
            "valid xs:boolean default {valid:?} was rejected"
        );
    }

    for invalid in ["Yes", "yes", "No", "no", "TRUE", "True", "FALSE", "False"] {
        let schema = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:tns="http://example.com"
    targetNamespace="http://example.com">
    <xs:element name="Root">
        <xs:complexType>
            <xs:attribute name="flag" type="xs:boolean" default="{invalid}" />
        </xs:complexType>
    </xs:element>
</xs:schema>"#
        );

        let config = Config::test_default()
            .with_schema(Schema::schema(schema))
            .with_generate([(IdentType::Element, "tns:Root")]);

        assert!(
            generate(config).is_err(),
            "invalid xs:boolean default {invalid:?} was accepted"
        );
    }
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read {
    use xsd_parser_runtime::quick_xml::{DeserializeSync, ErrorKind, SliceReader};

    use super::quick_xml::Root;

    #[test]
    fn accepts_xsd_boolean_literals() {
        for (raw, expected) in [
            ("true", true),
            ("1", true),
            ("false", false),
            ("0", false),
            (" \ttrue\r\n ", true),
            (" \n0\t ", false),
        ] {
            let xml = format!(
                r#"<tns:Root xmlns:tns="http://example.com" enabled="{raw}"><tns:Flag>{raw}</tns:Flag></tns:Root>"#
            );
            let root = Root::deserialize(&mut SliceReader::new(&xml)).unwrap();
            assert_eq!(root.flag, expected, "element input {raw:?}");
            assert_eq!(root.enabled, Some(expected), "attribute input {raw:?}");
        }
    }

    #[test]
    fn rejects_non_xsd_boolean_literals() {
        for bad in [
            "TRUE", "True", "FALSE", "False", "yes", "YES", "Yes", "no", "NO", "No", "2", "",
        ] {
            let elem_xml = format!(
                r#"<tns:Root xmlns:tns="http://example.com"><tns:Flag>{bad}</tns:Flag></tns:Root>"#
            );
            let err = Root::deserialize(&mut SliceReader::new(&elem_xml)).unwrap_err();
            assert!(
                matches!(err.kind, ErrorKind::UnknownOrInvalidValue(_)),
                "element input {bad:?}: unexpected error {err:?}"
            );

            let attr_xml = format!(
                r#"<tns:Root xmlns:tns="http://example.com" enabled="{bad}"><tns:Flag>true</tns:Flag></tns:Root>"#
            );
            let err = Root::deserialize(&mut SliceReader::new(&attr_xml)).unwrap_err();
            assert!(
                matches!(err.kind, ErrorKind::UnknownOrInvalidValue(_)),
                "attribute input {bad:?}: unexpected error {err:?}"
            );
        }
    }
}
