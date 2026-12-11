use xsd_parser::{Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/vec_occurrence_bounds/schema.xsd",
        "tests/feature/vec_occurrence_bounds/expected/quick_xml.rs",
        Config::test_default()
            .with_quick_xml_deserialize()
            .with_generate([
                (IdentType::Element, "tns:Bounded"),
                (IdentType::Element, "tns:Unbounded"),
            ]),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read {
    use xsd_parser_types::quick_xml::{DeserializeSync, ErrorKind, SliceReader};

    use super::quick_xml::{Bounded, Unbounded};

    #[test]
    fn accepts_valid_occurrence_counts() {
        let xml = r#"<tns:Bounded xmlns:tns="http://example.com">
            <tns:Item>1</tns:Item>
            <tns:Item>2</tns:Item>
        </tns:Bounded>"#;
        let bounded = Bounded::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert_eq!(bounded.item, vec![1, 2]);

        let xml = r#"<tns:Unbounded xmlns:tns="http://example.com">
            <tns:Tag>a</tns:Tag>
        </tns:Unbounded>"#;
        let unbounded = Unbounded::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert_eq!(unbounded.tag, vec!["a"]);
    }

    #[test]
    fn rejects_fewer_than_min_occurs_with_max() {
        let xml = r#"<tns:Bounded xmlns:tns="http://example.com">
            <tns:Item>1</tns:Item>
        </tns:Bounded>"#;

        let err = Bounded::deserialize(&mut SliceReader::new(xml)).unwrap_err();
        assert!(
            matches!(
                err.kind,
                ErrorKind::InsufficientSize {
                    min: 2,
                    max: Some(3),
                    actual: 1,
                }
            ),
            "unexpected error: {err:?}"
        );
    }

    #[test]
    fn rejects_fewer_than_min_occurs_unbounded() {
        let xml = r#"<tns:Unbounded xmlns:tns="http://example.com"/>"#;

        let err = Unbounded::deserialize(&mut SliceReader::new(xml)).unwrap_err();
        assert!(
            matches!(
                err.kind,
                ErrorKind::InsufficientSize {
                    min: 1,
                    max: None,
                    actual: 0,
                }
            ),
            "unexpected error: {err:?}"
        );
    }

    #[test]
    fn rejects_more_than_max_occurs() {
        let xml = r#"<tns:Bounded xmlns:tns="http://example.com">
            <tns:Item>1</tns:Item>
            <tns:Item>2</tns:Item>
            <tns:Item>3</tns:Item>
            <tns:Item>4</tns:Item>
        </tns:Bounded>"#;

        let err = Bounded::deserialize(&mut SliceReader::new(xml)).unwrap_err();
        assert!(
            matches!(err.kind, ErrorKind::UnexpectedEvent(_)),
            "unexpected error: {err:?}"
        );
    }
}
