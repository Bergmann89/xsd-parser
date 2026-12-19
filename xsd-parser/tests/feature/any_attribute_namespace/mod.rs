use xsd_parser::{config::GeneratorFlags, Config};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default().with_generator_flags(GeneratorFlags::FLATTEN_CONTENT)
}

/* quick_xml */

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/any_attribute_namespace/schema.xsd",
        "tests/feature/any_attribute_namespace/expected/quick_xml.rs",
        config().with_any_type_support().with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    #![allow(unused_imports)]

    include!("expected/quick_xml.rs");
}

/* quick_xml (the attributes are skipped, because the wildcards have no field) */

#[test]
fn generate_quick_xml_skip() {
    generate_test(
        "tests/feature/any_attribute_namespace/schema.xsd",
        "tests/feature/any_attribute_namespace/expected/quick_xml_skip.rs",
        config().with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_skip {
    #![allow(unused_imports)]

    include!("expected/quick_xml_skip.rs");
}

/* read */

#[cfg(not(feature = "update-expectations"))]
mod read {
    use xsd_parser_runtime::quick_xml::{DeserializeSync, ErrorKind, SliceReader};

    use super::{quick_xml, quick_xml_skip};

    macro_rules! read {
        ($module:ident :: $ty:ident, $attributes:expr, $content:expr) => {{
            let xml = format!(
                "<t:{name} xmlns:t=\"http://example.com\" xmlns:o=\"urn:o\" xmlns:a=\"urn:a\" \
                    xmlns:b=\"urn:b\" xmlns:c=\"urn:c\" \
                    xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" \
                    {attributes}>{content}</t:{name}>",
                name = stringify!($ty),
                attributes = $attributes,
                content = $content,
            );

            $module::$ty::deserialize(&mut SliceReader::new(&xml))
        }};
    }

    /// Checks the attributes with and without any type support.
    macro_rules! assert_attributes {
        ($ty:ident, $content:literal, accepted: [$( $accepted:literal ),* $(,)?], unexpected: [$( $unexpected:literal ),* $(,)?]) => {{
            assert_attributes!(@ quick_xml::$ty, $content, [$( $accepted ),*], [$( $unexpected ),*]);
            assert_attributes!(@ quick_xml_skip::$ty, $content, [$( $accepted ),*], [$( $unexpected ),*]);
        }};
        (@ $module:ident :: $ty:ident, $content:literal, [$( $accepted:literal ),*], [$( $unexpected:literal ),*]) => {{
            $(
                let result = read!($module::$ty, $accepted, $content);
                assert!(result.is_ok(), "{}: {result:?}", $accepted);
            )*
            $(
                let result = read!($module::$ty, $unexpected, $content).map_err(|err| err.kind);
                assert!(
                    matches!(result, Err(ErrorKind::UnexpectedAttribute(_))),
                    "{}: {result:?}",
                    $unexpected
                );
            )*
        }};
    }

    #[test]
    fn other() {
        assert_attributes!(
            Other, "",
            accepted: ["", "o:x=\"1\"", "Id=\"1\" o:x=\"1\"", "xsi:schemaLocation=\"a b\""],
            unexpected: ["x=\"1\"", "t:x=\"1\"", "o:x=\"1\" x=\"1\"", "unknown:x=\"1\""]
        );

        let obj = read!(quick_xml::Other, "Id=\"1\" o:x=\"2\"", "").unwrap();
        assert_eq!(obj.id.as_deref(), Some("1"));
        assert_eq!(obj.any_attribute.len(), 1);
        assert_eq!(
            obj.any_attribute.get(b"o:x".as_ref()).unwrap().as_ref(),
            b"2"
        );
    }

    #[test]
    fn unprefixed_attribute_is_not_in_the_default_namespace() {
        let xml = "<Other xmlns=\"http://example.com\" x=\"1\"/>";
        assert!(quick_xml::Other::deserialize(&mut SliceReader::new(xml)).is_err());

        let xml = "<Local xmlns=\"http://example.com\" x=\"1\"/>";
        assert!(quick_xml::Local::deserialize(&mut SliceReader::new(xml)).is_ok());
    }

    #[test]
    fn local() {
        assert_attributes!(
            Local, "",
            accepted: ["x=\"1\"", "xsi:type=\"t:LocalType\""],
            unexpected: ["o:x=\"1\"", "t:x=\"1\""]
        );

        let obj = read!(quick_xml::Local, "x=\"1\" xsi:type=\"t:LocalType\"", "").unwrap();
        assert_eq!(obj.any_attribute.len(), 1);
    }

    #[test]
    fn not_namespace_and_not_q_name() {
        assert_attributes!(
            Not, "",
            accepted: ["o:x=\"1\"", "t:x=\"1\"", "o:Global=\"1\""],
            unexpected: ["x=\"1\"", "o:no=\"1\"", "t:Global=\"1\""]
        );
    }

    #[test]
    fn choice() {
        assert_attributes!(
            Choice, "<t:A>a</t:A>",
            accepted: ["o:x=\"1\""],
            unexpected: ["x=\"1\"", "t:x=\"1\""]
        );
    }

    #[test]
    fn attribute_groups_are_intersected() {
        assert_attributes!(
            Groups, "",
            accepted: ["b:x=\"1\""],
            unexpected: ["a:x=\"1\"", "c:x=\"1\""]
        );
    }

    #[test]
    fn extension_accepts_the_names_of_both() {
        assert_attributes!(
            Ext, "",
            accepted: ["a:x=\"1\" b:x=\"1\""],
            unexpected: ["c:x=\"1\"", "x=\"1\""]
        );
        assert_attributes!(
            ExtInherit, "",
            accepted: ["a:x=\"1\" Id=\"1\""],
            unexpected: ["b:x=\"1\""]
        );
    }

    #[test]
    fn restriction_does_not_inherit() {
        assert_attributes!(Res, "", accepted: [""], unexpected: ["a:x=\"1\""]);
        assert_attributes!(
            ResOwn, "",
            accepted: ["b:x=\"1\""],
            unexpected: ["a:x=\"1\""]
        );
    }
}
