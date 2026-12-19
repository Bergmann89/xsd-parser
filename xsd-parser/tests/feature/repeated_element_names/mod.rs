use xsd_parser::{config::OptimizerFlags, Config};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/repeated_element_names/schema.xsd",
        "tests/feature/repeated_element_names/expected/quick_xml.rs",
        Config::test_default().with_quick_xml(),
    );
}

#[test]
fn generate_flatten() {
    generate_test(
        "tests/feature/repeated_element_names/schema.xsd",
        "tests/feature/repeated_element_names/expected/flatten.rs",
        Config::test_default()
            .with_quick_xml()
            .with_optimizer_flags(OptimizerFlags::all()),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod flatten {
    include!("expected/flatten.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read_write {
    use xsd_parser_runtime::quick_xml::{DeserializeSync, Error, SliceReader};

    use crate::utils::check_children;

    use super::flatten;
    use super::quick_xml::{
        Inline, Mixed, Nested, Numbered, Ref, Repeat, RepeatExtended, RepeatOptional, Triple, Twice,
    };

    #[test]
    fn repeated_names() {
        check_children::<Repeat>("Repeat", &["a b a"], &["a b", "b a", "a b a a"]);
        check_children::<RepeatOptional>(
            "RepeatOptional",
            &["a b", "a b a", "a b a a"],
            &["b", "a b a a a"],
        );
        check_children::<Twice>("Twice", &["a a"], &["a", "a a a"]);
        check_children::<Triple>("Triple", &["a a a"], &["a a", "a a a a"]);
        check_children::<Nested>("Nested", &["a b a"], &["a b", "a a b"]);
        check_children::<RepeatExtended>("RepeatExtended", &["a a b a"], &["a a b", "a b a"]);
        check_children::<Numbered>("Numbered", &["a a2 a"], &["a a2", "a a a2"]);
        check_children::<Ref>("Ref", &["r b r"], &["r b", "b r"]);
        check_children::<Mixed>("Mixed", &["a b a"], &["a b"]);
    }

    #[test]
    fn repeated_names_flattened() {
        check_children::<flatten::Repeat>("Repeat", &["a b a"], &["a b"]);
        check_children::<flatten::NestedNumber>("NestedNumber", &["a a b a_2"], &["a a b"]);
        check_children::<flatten::Mixed>("Mixed", &["a b a"], &["a b"]);

        // The flattened content is a list of variants, so only the number of
        // elements is limited.
        check_children::<flatten::Nested>("Nested", &["a b a"], &["", "a b a a"]);
    }
    #[test]
    fn repeated_names_with_different_inline_types() {
        fn read(children: &str) -> Result<Inline, Error> {
            let xml = format!(r#"<Inline xmlns="http://example.com">{children}</Inline>"#);

            Inline::deserialize(&mut SliceReader::new(&xml))
        }

        let first = "<p><x>1</x></p>";
        let second = "<p><y>2</y><z>3</z></p>";

        assert!(read(&format!(r#"{first}<p2 id="4"/>{second}"#)).is_ok());
        assert!(read(&format!(r#"{second}<p2 id="4"/>{first}"#)).is_err());
        assert!(read(&format!(r#"{second}<p2 id="4"/>{second}"#)).is_err());
    }
}
