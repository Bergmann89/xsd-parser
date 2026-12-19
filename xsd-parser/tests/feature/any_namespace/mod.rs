use xsd_parser::{config::GeneratorFlags, Config};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default().with_generator_flags(GeneratorFlags::FLATTEN_CONTENT)
}

/* quick_xml */

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/any_namespace/schema.xsd",
        "tests/feature/any_namespace/expected/quick_xml.rs",
        config().with_any_type_support().with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    #![allow(unused_imports)]

    include!("expected/quick_xml.rs");
}

/* quick_xml (content types are not flattened) */

#[test]
fn generate_quick_xml_content() {
    generate_test(
        "tests/feature/any_namespace/schema.xsd",
        "tests/feature/any_namespace/expected/quick_xml_content.rs",
        Config::test_default()
            .with_any_type_support()
            .with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_content {
    #![allow(unused_imports)]

    include!("expected/quick_xml_content.rs");
}

/* quick_xml (the elements are skipped, because the wildcards have no field) */

#[test]
fn generate_quick_xml_skip() {
    generate_test(
        "tests/feature/any_namespace/schema.xsd",
        "tests/feature/any_namespace/expected/quick_xml_skip.rs",
        config().with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_skip {
    #![allow(unused_imports, unreachable_code)]

    include!("expected/quick_xml_skip.rs");
}

/* quick_xml (unknown elements are skipped) */

#[test]
fn generate_quick_xml_skip_unknown() {
    generate_test(
        "tests/feature/any_namespace/schema.xsd",
        "tests/feature/any_namespace/expected/quick_xml_skip_unknown.rs",
        config()
            .with_any_type_support()
            .with_quick_xml_deserialize_config(false, true),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_skip_unknown {
    #![allow(unused_imports)]

    include!("expected/quick_xml_skip_unknown.rs");
}

/* chameleon schema on its own */

#[test]
fn generate_quick_xml_local() {
    generate_test(
        "tests/feature/any_namespace/chameleon.xsd",
        "tests/feature/any_namespace/expected/quick_xml_local.rs",
        config().with_any_type_support().with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_local {
    #![allow(unused_imports)]

    include!("expected/quick_xml_local.rs");
}

/* read */

/* quick_xml (wildcards in nested groups) */

#[test]
fn generate_quick_xml_nested() {
    generate_test(
        "tests/feature/any_namespace/nested.xsd",
        "tests/feature/any_namespace/expected/quick_xml_nested.rs",
        Config::test_default()
            .with_any_type_support()
            .with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_nested {
    #![allow(unused_imports)]

    include!("expected/quick_xml_nested.rs");
}

#[test]
fn generate_quick_xml_nested_skip() {
    generate_test(
        "tests/feature/any_namespace/nested.xsd",
        "tests/feature/any_namespace/expected/quick_xml_nested_skip.rs",
        Config::test_default().with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_nested_skip {
    #![allow(unused_imports, unreachable_code)]

    include!("expected/quick_xml_nested_skip.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read {
    use xsd_parser_runtime::quick_xml::{DeserializeSync, ErrorKind, SliceReader};

    use super::{
        quick_xml, quick_xml_content, quick_xml_local, quick_xml_nested, quick_xml_nested_skip,
        quick_xml_skip, quick_xml_skip_unknown,
    };

    macro_rules! read {
        ($module:ident :: $ty:ident, $content:expr) => {{
            let xml = format!(
                "<t:{name} xmlns:t=\"http://example.com\" xmlns:o=\"urn:o\" xmlns:a=\"urn:a\" \
                    xmlns:g=\"urn:g\">{content}</t:{name}>",
                name = stringify!($ty),
                content = $content
            );

            $module::$ty::deserialize(&mut SliceReader::new(&xml))
        }};
    }

    macro_rules! assert_accepted {
        ($module:ident :: $ty:ident, [$( $content:literal ),* $(,)?]) => {{
            $(
                let result = read!($module::$ty, $content);
                assert!(result.is_ok(), "{}: {result:?}", $content);
            )*
        }};
    }

    macro_rules! assert_unexpected {
        ($module:ident :: $ty:ident, [$( $content:literal ),* $(,)?]) => {{
            $(
                let result = read!($module::$ty, $content).map_err(|err| err.kind);
                assert!(
                    matches!(result, Err(ErrorKind::UnexpectedEvent(_))),
                    "{}: {result:?}",
                    $content
                );
            )*
        }};
    }

    #[test]
    fn other() {
        assert_accepted!(quick_xml::Root, ["", "<o:a/>", "<o:a/><a:b>x</a:b>"]);
        assert_unexpected!(
            quick_xml::Root,
            ["<a/>", "<t:a/>", "<o:a/><t:a/>", "<a>x</a>"]
        );

        assert_accepted!(
            quick_xml_content::Root,
            ["", "<o:a/>", "<o:a/><a:b>x</a:b>"]
        );
        assert_unexpected!(quick_xml_content::Root, ["<a/>", "<t:a/>", "<o:a/><t:a/>"]);

        assert_accepted!(quick_xml_skip::Root, ["", "<o:a/>", "<o:a/><a:b>x</a:b>"]);
        assert_unexpected!(quick_xml_skip::Root, ["<a/>", "<t:a/>", "<o:a/><t:a/>"]);
    }

    #[test]
    fn unprefixed_element_is_in_the_default_namespace() {
        assert_accepted!(quick_xml::Root, ["<a xmlns=\"urn:o\"/>"]);
        assert_unexpected!(quick_xml::Root, ["<a xmlns=\"http://example.com\"/>"]);

        let root = |content: &str| {
            let xml = format!("<Root xmlns=\"http://example.com\">{content}</Root>");

            quick_xml::Root::deserialize(&mut SliceReader::new(&xml))
        };
        assert!(root("<a xmlns=\"urn:o\"/>").is_ok());
        assert!(root("<a/>").is_err());
        assert!(root("<a xmlns=\"\"/>").is_err());
    }

    #[test]
    fn unknown_prefix_is_rejected() {
        assert_unexpected!(quick_xml::Root, ["<x:a/>"]);
        assert_unexpected!(quick_xml_skip::Root, ["<x:a/>"]);
    }

    #[test]
    fn choice_takes_the_matching_variant() {
        use quick_xml::SplitTypeContent as Content;

        let obj = read!(quick_xml::Split, "<a/><o:b/><c xmlns=\"\"/>").unwrap();
        let [Content::Any1(a), Content::Any0(b), Content::Any1(c)] = &obj.content[..] else {
            panic!("unexpected variants: {obj:?}");
        };
        assert_eq!(a.name.as_ref(), b"a");
        assert_eq!(b.name.as_ref(), b"o:b");
        assert_eq!(c.name.as_ref(), b"c");

        assert_unexpected!(quick_xml::Split, ["<t:a/>"]);
        assert_unexpected!(quick_xml_content::Split, ["<t:a/>"]);

        assert_accepted!(quick_xml_skip::Split, ["<a/><o:b/>"]);
        assert_unexpected!(quick_xml_skip::Split, ["<t:a/>", "<a/><t:a/>"]);
    }

    #[test]
    fn repeated_wildcard_in_choice() {
        use quick_xml::RepeatType as Repeat;

        let obj = read!(quick_xml::Repeat, "<a/><b/>").unwrap();
        assert!(matches!(obj, Repeat::Any1(x) if x.len() == 2));
        let obj = read!(quick_xml::Repeat, "<o:a/><o:b/>").unwrap();
        assert!(matches!(obj, Repeat::Any0(x) if x.len() == 2));

        assert_unexpected!(quick_xml::Repeat, ["<a/><o:b/>", "<o:a/><b/>"]);
    }

    #[test]
    fn list_of_namespaces() {
        assert_accepted!(quick_xml::List, ["<t:a/><a:a/>"]);
        assert_unexpected!(quick_xml::List, ["<a/>", "<o:a/>"]);

        assert_accepted!(quick_xml_skip::List, ["<t:a/><a:a/>"]);
        assert_unexpected!(quick_xml_skip::List, ["<a/>", "<o:a/>"]);
    }

    #[test]
    fn not_namespace_and_not_q_name() {
        assert_accepted!(quick_xml::Not, ["<a/><o:a/>"]);
        assert_unexpected!(quick_xml::Not, ["<t:a/>", "<a:a/>", "<o:no/>"]);
    }

    #[test]
    fn defined_elements_are_excluded() {
        assert_accepted!(quick_xml::Defined, ["<t:a/><Root/><o:Root/>"]);
        assert_unexpected!(quick_xml::Defined, ["<t:Root/>"]);

        assert_accepted!(quick_xml_skip::Defined, ["<t:a/><Root/><o:Root/>"]);
        assert_unexpected!(quick_xml_skip::Defined, ["<t:Root/>"]);
    }

    #[test]
    fn siblings_are_excluded() {
        assert_accepted!(quick_xml::Sibling, ["<t:Name>n</t:Name><t:a/><o:Name/>"]);
        assert_unexpected!(quick_xml::Sibling, ["<t:Name>n</t:Name><t:Name>n</t:Name>"]);
    }

    #[test]
    fn required_wildcard() {
        assert_accepted!(quick_xml::Required, ["<o:a/>"]);
        assert_unexpected!(quick_xml::Required, ["<a/>"]);
        assert!(read!(quick_xml::Required, "").is_err());
    }

    #[test]
    fn wildcard_of_child_does_not_apply_to_parent() {
        assert_accepted!(
            quick_xml::Mid,
            ["<t:Name>n</t:Name><o:a/><t:Child><o:a/></t:Child>"]
        );
        assert_unexpected!(
            quick_xml::Mid,
            ["<t:Name>n</t:Name><a/>", "<t:Name>n</t:Name><o:a/><a/>"]
        );

        let obj = read!(
            quick_xml_skip::Mid,
            "<t:Name>n</t:Name><o:a/><t:Child><o:a/></t:Child>"
        );
        assert!(obj.unwrap().child.is_some());
        assert_unexpected!(quick_xml_skip::Mid, ["<t:Name>n</t:Name><a/>"]);
    }

    #[test]
    fn second_wildcard_of_a_sequence() {
        let obj = read!(quick_xml::Two, "<a/>").unwrap();
        assert!(obj.any_0.is_none());
        assert_eq!(obj.any_1.unwrap().name.as_ref(), b"a");

        let obj = read!(quick_xml::Two, "<o:a/><b/>").unwrap();
        assert_eq!(obj.any_0.unwrap().name.as_ref(), b"o:a");
        assert_eq!(obj.any_1.unwrap().name.as_ref(), b"b");

        assert_unexpected!(quick_xml::Two, ["<t:a/>", "<a/><t:a/>"]);
    }

    #[test]
    fn group_uses_its_own_target_namespace() {
        assert_accepted!(quick_xml::Group, ["<t:a/>", "<o:a/>"]);
        assert_unexpected!(quick_xml::Group, ["<g:a/>", "<a/>"]);
    }

    #[test]
    fn chameleon_include_uses_the_including_namespace() {
        assert_accepted!(quick_xml::Chameleon, ["<o:a/>"]);
        assert_unexpected!(quick_xml::Chameleon, ["<t:a/>", "<a/>"]);

        let local = |content: &str| {
            let xml = format!("<Chameleon xmlns:t=\"http://example.com\">{content}</Chameleon>");

            quick_xml_local::Chameleon::deserialize(&mut SliceReader::new(&xml))
        };
        assert!(local("<t:a/>").is_ok());
        assert!(local("<a/>").is_err());
    }

    #[test]
    fn skip_unknown_elements() {
        let obj = read!(
            quick_xml_skip_unknown::Root,
            "<a><o:x/></a><o:a/><t:a/><o:b/>"
        )
        .unwrap();
        assert_eq!(obj.any.len(), 2);

        // The second element matches a wildcard, but is one too many.
        assert_unexpected!(quick_xml_skip_unknown::Two, ["<o:a/><o:b/>"]);
    }

    #[test]
    fn nested_group_before_required_element() {
        const CONTENT: &str = "<t:Name>n</t:Name><o:x/><a:x/><t:Details/>";

        let obj = read!(quick_xml_nested_skip::Required, CONTENT).unwrap();
        assert_eq!(obj.common.name, "n");

        let obj = read!(quick_xml_nested_skip::RequiredAny, CONTENT).unwrap();
        assert_eq!(obj.common_any.name, "n");

        assert_unexpected!(
            quick_xml_nested_skip::Required,
            [
                "<t:Name>n</t:Name><x/><t:Details/>",
                "<t:Name>n</t:Name><t:Details><x/></t:Details>"
            ]
        );
    }

    #[test]
    fn nested_group_with_wildcard_only() {
        for content in [
            "<t:A>1</t:A><t:B>2</t:B>",
            "<t:A>1</t:A><o:x/><o:y/><t:B>2</t:B>",
        ] {
            let obj = read!(quick_xml_nested_skip::Extended, content).unwrap();
            assert_eq!((obj.a, obj.b), (1, Some(2)), "{content}");

            let obj = read!(quick_xml_nested::Extended, content).unwrap();
            assert_eq!((obj.a, obj.b), (1, Some(2)), "{content}");
        }

        let content = "<t:A>1</t:A><t:A>2</t:A><o:x/><t:A>3</t:A>";
        let obj = read!(quick_xml_nested_skip::ExtendedList, content).unwrap();
        let values = obj.content.iter().map(|x| x.a).collect::<Vec<_>>();
        assert_eq!(values, [1, 2, 3]);

        assert_unexpected!(
            quick_xml_nested_skip::Extended,
            ["<t:A>1</t:A><x/>", "<t:A>1</t:A><t:C/>"]
        );
    }

    #[test]
    fn wildcard_before_nested_group() {
        assert_accepted!(
            quick_xml_nested_skip::Before,
            [
                "<o:x/><t:A>1</t:A>",
                "<a:x/><t:A>1</t:A>",
                "<o:x/><a:x/><t:A>1</t:A>"
            ]
        );
        assert_unexpected!(quick_xml_nested_skip::Before, ["<x/><t:A>1</t:A>"]);

        let obj = read!(quick_xml_nested::Before, "<o:x/><a:x/><t:A>1</t:A>").unwrap();
        assert!(obj.any.is_some() && obj.inner.any.is_some());

        let obj = read!(quick_xml_nested::Before, "<o:x/><t:A>1</t:A>").unwrap();
        assert!(obj.any.is_some() && obj.inner.any.is_none());

        assert_unexpected!(quick_xml_nested::Before, ["<x/><t:A>1</t:A>"]);
    }

    #[test]
    fn skipped_element_between_known_elements() {
        let content = "<t:A>1</t:A><o:x/><t:B>2</t:B>";
        let obj = read!(quick_xml_nested_skip::Between, content).unwrap();
        assert_eq!((obj.a, obj.b), (Some(1), Some(2)));
    }

    #[test]
    fn unexpected_element_after_skipped_wildcard_in_choice() {
        assert_accepted!(
            quick_xml_nested_skip::Choice,
            ["<o:x/>", "<o:x/><o:y/>", "<t:A>1</t:A>"]
        );
        assert_unexpected!(quick_xml_nested_skip::Choice, ["<o:x/><t:C/>"]);
    }
}
