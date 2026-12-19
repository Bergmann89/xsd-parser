use xsd_parser::{Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/cdata_end_in_text/schema.xsd",
        "tests/feature/cdata_end_in_text/expected/quick_xml.rs",
        Config::test_default()
            .with_quick_xml()
            .with_generate([(IdentType::Element, "tns:Root")]),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read_write {
    use xsd_parser_runtime::quick_xml::{DeserializeSync, SerializeSync, SliceReader, Writer};

    use super::quick_xml::Root;

    #[test]
    fn escapes_cdata_end_sequence_in_text_content() {
        let root = Root {
            text: "a]]>b".into(),
        };

        let mut writer = Writer::new(Vec::new());
        root.serialize("tns:Root", &mut writer).unwrap();
        let xml = String::from_utf8(writer.into_inner()).unwrap();

        assert!(xml.contains("a]]&gt;b"), "xml: {xml}");
        assert!(!xml.contains("]]>"), "xml: {xml}");

        let roundtrip = Root::deserialize(&mut SliceReader::new(&xml)).unwrap();
        assert_eq!(roundtrip.text, "a]]>b");
    }
}
