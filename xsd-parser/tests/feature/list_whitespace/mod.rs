use xsd_parser::{Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/list_whitespace/schema.xsd",
        "tests/feature/list_whitespace/expected/quick_xml.rs",
        Config::test_default()
            .with_quick_xml_deserialize()
            .with_generate([(IdentType::Element, "tns:Root")]),
    );
}

#[test]
fn generate_quick_xml_pattern() {
    generate_test(
        "tests/feature/list_whitespace/schema_pattern.xsd",
        "tests/feature/list_whitespace/expected/quick_xml_pattern.rs",
        Config::test_default()
            .with_quick_xml_deserialize()
            .with_generate([(IdentType::Element, "tns:Root")]),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_pattern {
    include!("expected/quick_xml_pattern.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read {
    use xsd_parser_runtime::facets::ValidateError;
    use xsd_parser_runtime::quick_xml::{DeserializeSync, ErrorKind, SliceReader};

    use super::{quick_xml::Root, quick_xml_pattern::Root as PatternRoot};

    #[test]
    fn collapses_whitespace_runs_in_lists() {
        let xml = "<tns:Root xmlns:tns=\"http://example.com\" tokens=\"  one   two\t\nthree  \">\
            <tns:Refs>  a   b\t\r\n  c  </tns:Refs>\
            <tns:Numbers>  1   2\t\n3  </tns:Numbers>\
        </tns:Root>";

        let root = Root::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert_eq!(root.refs.0, vec!["a", "b", "c"]);
        assert_eq!(root.numbers.0, vec![1, 2, 3]);
        assert_eq!(
            root.tokens.map(|t| t.0),
            Some(vec!["one".into(), "two".into(), "three".into()])
        );
    }

    #[test]
    fn whitespace_only_list_is_empty() {
        let xml = "<tns:Root xmlns:tns=\"http://example.com\" tokens=\" \t\n \">\
            <tns:Refs>   \t\r\n  </tns:Refs>\
            <tns:Numbers>   </tns:Numbers>\
        </tns:Root>";

        let root = Root::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert!(root.refs.0.is_empty());
        assert!(root.numbers.0.is_empty());
        assert_eq!(root.tokens.map(|t| t.0), Some(Vec::new()));
    }

    #[test]
    fn restricted_list_with_pattern_validates_and_deserializes() {
        let ok_xml = r#"<tns:Root xmlns:tns="http://example.com">one two three</tns:Root>"#;
        let root = PatternRoot::deserialize(&mut SliceReader::new(ok_xml)).unwrap();
        assert_eq!(root.0, vec!["one", "two", "three"]);

        let padded_xml = r#"<tns:Root xmlns:tns="http://example.com">  one  two </tns:Root>"#;
        let root = PatternRoot::deserialize(&mut SliceReader::new(padded_xml)).unwrap();
        assert_eq!(root.0, vec!["one", "two"]);

        let bad_xml = r#"<tns:Root xmlns:tns="http://example.com">ONE TWO</tns:Root>"#;
        let err = PatternRoot::deserialize(&mut SliceReader::new(bad_xml)).unwrap_err();

        assert!(
            matches!(
                err.kind,
                ErrorKind::InvalidValue(_, ValidateError::Pattern(_))
            ),
            "{err:?}"
        );
    }
}
