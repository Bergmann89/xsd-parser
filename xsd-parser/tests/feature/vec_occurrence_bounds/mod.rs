use xsd_parser::{config::OptimizerFlags, Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/vec_occurrence_bounds/schema.xsd",
        "tests/feature/vec_occurrence_bounds/expected/quick_xml.rs",
        Config::test_default()
            .with_optimizer_flags(OptimizerFlags::FLATTEN_COMPLEX_TYPES)
            .with_quick_xml_deserialize()
            .with_generate([
                (IdentType::Element, "tns:Bounded"),
                (IdentType::Element, "tns:Unbounded"),
                (IdentType::Element, "tns:DirectOptSeq"),
                (IdentType::Element, "tns:NestedOptSeq"),
                (IdentType::Element, "tns:OptGroupRef"),
                (IdentType::Element, "tns:OptSeqWithChoice"),
            ]),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read {
    use xsd_parser_runtime::quick_xml::{DeserializeSync, ErrorKind, SliceReader};

    use super::quick_xml::{
        Bounded, DirectOptSeq, NestedOptSeq, OptGroupRef, OptSeqWithChoice, Unbounded,
    };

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

    #[test]
    fn accepts_absent_optional_group_with_flattened_repeated_element() {
        let xml = r#"<tns:DirectOptSeq xmlns:tns="http://example.com"/>"#;
        let direct = DirectOptSeq::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert!(direct.content.is_none());

        let xml = r#"<tns:NestedOptSeq xmlns:tns="http://example.com"/>"#;
        let nested = NestedOptSeq::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert!(nested.item.is_empty());

        let xml = r#"<tns:OptGroupRef xmlns:tns="http://example.com"/>"#;
        let group_ref = OptGroupRef::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert!(group_ref.item.is_empty());

        let xml = r#"<tns:OptSeqWithChoice xmlns:tns="http://example.com"/>"#;
        let choice = OptSeqWithChoice::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert!(choice.content.is_empty());
    }
}
