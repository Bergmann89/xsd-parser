use xsd_parser::{config::GeneratorFlags, Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default()
        .with_generator_flags(GeneratorFlags::FLATTEN_CONTENT)
        .with_generate([(IdentType::Element, "tns:Foo")])
        .with_any_type_support()
}

#[cfg(not(feature = "update-expectations"))]
macro_rules! check_obj {
    ($module:ident, $obj:expr) => {{
        use $module::ChoiceTypeContent;

        let obj = $obj;

        // <tns:Name />
        assert_eq!("abc", obj.name);
        assert_eq!(1, obj.any_attribute.len());
        assert_eq!(
            b"fuu",
            obj.any_attribute.get(b"xml:lang".as_ref()).unwrap().as_ref()
        );

        // <xs:any />
        assert_eq!(2, obj.any_0.len());
        assert_eq!(b"AnyElement", obj.any_0[0].name.as_ref());
        assert_eq!(b"AnotherElement", obj.any_0[1].name.as_ref());

        // <tns:Choice />
        assert_eq!(3, obj.choice.len());
        assert_eq!(
            b"bar",
            obj.choice[0]
                .any_attribute
                .get(b"xml:lang".as_ref())
                .unwrap()
                .as_ref()
        );
        assert!(matches!(&obj.choice[0].content, ChoiceTypeContent::Name(name) if name == "def"));
        assert!(
            matches!(&obj.choice[1].content, ChoiceTypeContent::Any(x) if x.name.as_ref() == b"AnyElement2")
        );
        assert!(
            matches!(&obj.choice[2].content, ChoiceTypeContent::Any(x) if x.name.as_ref() == b"AnotherElement2")
        );

        // <xs:any />
        assert_eq!(1, obj.any_1.len());
        assert_eq!(b"LastElement", obj.any_1[0].name.as_ref());
    }};
}

#[cfg(not(feature = "update-expectations"))]
macro_rules! test_obj {
    ($module:ident) => {{
        use $module::{ChoiceType, ChoiceTypeContent, FooType};

        use xsd_parser_runtime::xml::{AnyAttributes, AttributeKey, AttributeValue, Element};

        FooType {
            any_attribute: AnyAttributes::from_iter([(
                AttributeKey(b"xml:lang".into()),
                AttributeValue(b"fuu".into()),
            )]),
            name: "abc".into(),
            any_0: vec![
                Element::default().name(b"AnyElement"),
                Element::default().name(b"AnotherElement"),
            ],
            choice: vec![
                ChoiceType {
                    any_attribute: AnyAttributes::from_iter([(
                        AttributeKey(b"xml:lang".into()),
                        AttributeValue(b"bar".into()),
                    )]),
                    content: ChoiceTypeContent::Name("def".into()),
                },
                ChoiceType {
                    any_attribute: AnyAttributes::default(),
                    content: ChoiceTypeContent::Any(
                        Element::default()
                            .name(b"AnyElement2")
                            .namespace(b"tns", b"http://example.com")
                            .namespace(b"anyNs", b"http://example.com/anyNs"),
                    ),
                },
                ChoiceType {
                    any_attribute: AnyAttributes::default(),
                    content: ChoiceTypeContent::Any(Element::default().name(b"AnotherElement2")),
                },
            ],
            any_1: vec![Element::default().name(b"LastElement")],
        }
    }};
}

/* default */

#[test]
fn generate_default() {
    generate_test(
        "tests/feature/any/schema.xsd",
        "tests/feature/any/expected/default.rs",
        config(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod default {
    #![allow(unused_imports)]

    include!("expected/default.rs");
}

/* quick_xml */

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/any/schema.xsd",
        "tests/feature/any/expected/quick_xml.rs",
        config().with_quick_xml(),
    );
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_quick_xml() {
    use quick_xml::Foo;

    let obj = crate::utils::quick_xml_read_test::<Foo, _>("tests/feature/any/example/default.xml");

    check_obj!(quick_xml, obj);
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn write_quick_xml() {
    let obj = test_obj!(quick_xml);

    crate::utils::quick_xml_write_test(&obj, "tns:Foo", "tests/feature/any/example/default.xml");
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    #![allow(unused_imports)]

    include!("expected/quick_xml.rs");
}
