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

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read {
    use xsd_parser_types::quick_xml::{DeserializeSync, SliceReader};

    use super::quick_xml::Root;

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
}
