use xsd_parser::{
    config::{GeneratorFlags, TypedefMode},
    Config,
};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default().with_generator_flags(
        GeneratorFlags::FLATTEN_CONTENT | GeneratorFlags::NILLABLE_TYPE_SUPPORT,
    )
}

/* quick_xml */

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/root_name/schema.xsd",
        "tests/feature/root_name/expected/quick_xml.rs",
        config().with_any_type_support().with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    #![allow(unused_imports)]

    include!("expected/quick_xml.rs");
}

/* quick_xml (elements are new types, wildcards have no field) */

#[test]
fn generate_quick_xml_new_type() {
    generate_test(
        "tests/feature/root_name/schema.xsd",
        "tests/feature/root_name/expected/quick_xml_new_type.rs",
        config()
            .with_typedef_mode(TypedefMode::NewType)
            .with_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_new_type {
    #![allow(unused_imports)]

    include!("expected/quick_xml_new_type.rs");
}

/* read */

#[cfg(not(feature = "update-expectations"))]
mod read {
    use xsd_parser_runtime::quick_xml::{
        AnyRoot, DeserializeAsync, DeserializeDocumentSync, DeserializeSync, Error, ErrorKind,
        SliceReader, WithDeserializer,
    };

    use super::{quick_xml, quick_xml_new_type};

    fn read<T: WithDeserializer>(root: &str, content: &str) -> Result<T, Error> {
        T::deserialize(&mut SliceReader::new(&xml(root, content)))
    }

    fn xml(root: &str, content: &str) -> String {
        format!(
            "<?xml version=\"1.0\"?>\n<!-- comment -->\n\
            <{root} xmlns:t=\"http://example.com\" xmlns:o=\"urn:o\">{content}</{root}>"
        )
    }

    macro_rules! assert_root {
        ($ty:ty, $content:literal, accepted: [$( $accepted:literal ),*], unexpected: [$( $unexpected:literal ),*]) => {{
            $(
                let result = read::<$ty>($accepted, $content);
                assert!(result.is_ok(), "{}: {result:?}", $accepted);
            )*
            $(
                let result = read::<$ty>($unexpected, $content).map_err(|err| err.kind);
                assert!(
                    matches!(&result, Err(ErrorKind::UnexpectedElement(x)) if x.to_string().contains($unexpected)),
                    "{}: {result:?}",
                    $unexpected
                );
            )*
        }};
    }

    #[test]
    fn element_with_wildcard() {
        assert_root!(
            quick_xml::Order, "<o:y/>",
            accepted: ["t:Order", "Order"],
            unexpected: ["Invoice", "o:X", "o:Order", "t:order"]
        );
        assert_root!(
            quick_xml_new_type::Order, "<o:y/>",
            accepted: ["t:Order", "Order"],
            unexpected: ["Invoice", "o:X", "o:Order"]
        );
    }

    #[test]
    fn element_with_optional_content() {
        assert_root!(quick_xml::Plain, "", accepted: ["t:Plain"], unexpected: ["Invoice", "t:Order"]);
        assert_root!(quick_xml_new_type::Plain, "", accepted: ["t:Plain"], unexpected: ["Invoice"]);
    }

    #[test]
    fn empty_tag_and_default_namespace() {
        let read = |xml: &str| quick_xml::Plain::deserialize(&mut SliceReader::new(xml));

        assert!(read("<Plain xmlns=\"http://example.com\"/>").is_ok());
        assert!(read("<Plain xmlns=\"urn:o\"/>").is_err());
        assert!(read("<Invoice xmlns=\"http://example.com\"/>").is_err());
    }

    /// An alias is the same rust type as its target, so it can not know which
    /// of the elements was meant.
    #[test]
    fn shared_type() {
        assert_root!(quick_xml::A, "", accepted: ["t:a", "t:b"], unexpected: ["t:c"]);
        assert_root!(quick_xml::SharedType, "", accepted: ["t:a", "t:b"], unexpected: ["t:c"]);

        assert_root!(quick_xml_new_type::A, "", accepted: ["t:a"], unexpected: ["t:b", "t:c"]);
        assert_root!(quick_xml_new_type::B, "", accepted: ["t:b"], unexpected: ["t:a", "t:c"]);
        assert_root!(quick_xml_new_type::SharedType, "", accepted: ["t:a", "t:c"], unexpected: []);
    }

    #[test]
    fn nillable() {
        assert_root!(quick_xml::Nil, "", accepted: ["t:Nil"], unexpected: ["t:Nix"]);
        assert_root!(quick_xml_new_type::Nil, "", accepted: ["t:Nil"], unexpected: ["t:Nix"]);
    }

    #[test]
    fn simple_content() {
        assert_root!(quick_xml::Color, "red", accepted: ["t:Color"], unexpected: ["t:Colour"]);
        assert_root!(quick_xml_new_type::Color, "red", accepted: ["t:Color"], unexpected: ["t:Colour"]);

        // `quick_xml::Title` is an alias of `String`.
        assert_root!(quick_xml::Title, "x", accepted: ["t:Title", "t:Other"], unexpected: []);
        assert_root!(quick_xml_new_type::Title, "x", accepted: ["t:Title"], unexpected: ["t:Other"]);
    }

    #[test]
    fn choice() {
        assert_root!(quick_xml::Choice, "<t:X>x</t:X>", accepted: ["t:Choice"], unexpected: ["t:X"]);
    }

    #[test]
    fn substitution_group() {
        assert_root!(quick_xml::Head, "", accepted: ["t:Member"], unexpected: []);
        assert!(read::<quick_xml::Head>("t:Other", "").is_err());

        assert_root!(quick_xml::Member, "", accepted: ["t:Member"], unexpected: ["t:Other"]);
    }

    /// Elements with a dynamic type are accepted by the types they resolve to.
    #[test]
    fn type_of_dynamic_element() {
        assert_root!(
            quick_xml::SameType, "",
            accepted: ["t:SameHead", "t:SameMember"],
            unexpected: ["t:Other"]
        );
        assert_root!(
            quick_xml::ConcreteType, "",
            accepted: ["t:Abstract", "t:Concrete"],
            unexpected: ["t:Other"]
        );
    }

    #[test]
    fn type_without_global_element() {
        assert_root!(quick_xml::NamedType, "", accepted: ["t:Named", "Invoice"], unexpected: []);
    }

    #[test]
    fn any_root() {
        let AnyRoot(obj) = read::<AnyRoot<quick_xml::Order>>("Invoice", "<o:y/>").unwrap();
        assert_eq!(obj.any.len(), 1);
    }

    #[test]
    fn nested_elements_are_not_affected() {
        let content = "<t:Named/><t:Shared><t:Item>x</t:Item></t:Shared>";

        let obj = read::<quick_xml::Parent>("t:Parent", content).unwrap();
        assert_eq!(obj.shared.item.as_deref(), Some("x"));
    }

    #[test]
    fn document() {
        let read = |root| {
            let xml = xml(root, "");

            quick_xml::Order::deserialize_document(&mut SliceReader::new(&xml))
        };

        assert!(read("t:Order").is_ok());
        assert!(matches!(
            read("Invoice").map_err(|err| err.kind),
            Err(ErrorKind::UnexpectedElement(_))
        ));
    }

    #[tokio::test]
    async fn asynchronous() {
        let xml = xml("t:Order", "");
        let mut reader = SliceReader::new(&xml);
        assert!(quick_xml::Order::deserialize_async(&mut reader)
            .await
            .is_ok());

        let xml = self::xml("Invoice", "");
        let mut reader = SliceReader::new(&xml);
        let result = quick_xml::Order::deserialize_async(&mut reader).await;
        assert!(matches!(
            result.map_err(|err| err.kind),
            Err(ErrorKind::UnexpectedElement(_))
        ));
    }
}
