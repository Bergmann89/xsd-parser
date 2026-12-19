use xsd_parser::Config;

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/derived_content_model/schema.xsd",
        "tests/feature/derived_content_model/expected/quick_xml.rs",
        Config::test_default().with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read_write {
    use xsd_parser_runtime::quick_xml::{DeserializeSync, SliceReader};

    use crate::utils::check_children;

    use super::quick_xml::{
        AllExtended, ChoiceChoice, ChoiceEmpty, ChoiceExtended, ChoiceRestricted, ChoiceTwice,
        GroupExtended, RepeatExtended, SequenceExtended, SequenceRestricted,
        SequenceRestrictedEmpty,
    };

    #[test]
    fn extended_choice() {
        check_children::<ChoiceExtended>("ChoiceExtended", &["A C", "B C"], &["A", "C", "C A", ""]);
        check_children::<ChoiceTwice>("ChoiceTwice", &["A C D", "B C D"], &["A C", "C D", "A D"]);
        check_children::<ChoiceChoice>("ChoiceChoice", &["A C", "B D"], &["A", "C", "A B", "C D"]);
        check_children::<ChoiceEmpty>("ChoiceEmpty", &["A", "B"], &["", "A B"]);
    }

    #[test]
    fn restricted_choice() {
        check_children::<ChoiceRestricted>("ChoiceRestricted", &["A"], &["B", ""]);
    }

    #[test]
    fn extended_sequence() {
        check_children::<SequenceExtended>(
            "SequenceExtended",
            &["x z", "x z e e", "x y z z e e e"],
            &["", "e", "x z e e e e", "x z e x z e"],
        );
        check_children::<RepeatExtended>(
            "RepeatExtended",
            &["c", "a b c", "a b a b c"],
            &["", "a b", "a c", "a b c a b c"],
        );
    }

    #[test]
    fn extended_group() {
        check_children::<GroupExtended>(
            "GroupExtended",
            &["A", "B C D"],
            &["", "C D", "A C", "A C D C D"],
        );
    }

    #[test]
    fn extended_all() {
        check_children::<AllExtended>("AllExtended", &["x z", "x y z"], &["x", "z", "x z z"]);
    }

    #[test]
    fn restricted_sequence() {
        check_children::<SequenceRestricted>(
            "SequenceRestricted",
            &["x z"],
            &["x", "z", "x y z", "x z x z"],
        );
        check_children::<SequenceRestrictedEmpty>("SequenceRestrictedEmpty", &[""], &["x z"]);
    }

    #[test]
    fn restriction_inherits_the_attributes() {
        let xml = r#"<SequenceRestricted xmlns="http://example.com" id="1"><x>1</x><z>1</z></SequenceRestricted>"#;
        let value = SequenceRestricted::deserialize(&mut SliceReader::new(xml)).unwrap();

        assert_eq!(value.id.as_deref(), Some("1"));
    }
}
