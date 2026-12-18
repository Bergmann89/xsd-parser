use xsd_parser::{Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default().with_generate([(IdentType::Element, "Kind")])
}

/* serde_quick_xml */

// The union of an enumeration and `xs:string` must not be merged into a
// single enum for serde: the merged enum would contain a typed
// `#[serde(other)]` fallback variant, which serde cannot derive, so the
// generated code would not compile. Including the expected file below
// proves that the generated code compiles.
#[test]
fn generate_serde_quick_xml() {
    generate_test(
        "tests/feature/serde_enum_union/schema.xsd",
        "tests/feature/serde_enum_union/expected/serde_quick_xml.rs",
        config().with_serde_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod serde_quick_xml {
    #![allow(unused_imports)]

    include!("expected/serde_quick_xml.rs");
}
