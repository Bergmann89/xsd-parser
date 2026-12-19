use xsd_parser::{config::OptimizerFlags, Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

/// Typedefs are not resolved, so the content types stay references to
/// `xs:string` and `xs:token`. Their text content must still get a serde
/// default, like the one of `xs:hexBinary` and `xs:base64Binary`. The one of
/// `xs:int` must not.
fn config() -> Config {
    Config::test_default()
        .without_optimizer_flags(OptimizerFlags::RESOLVE_TYPEDEFS)
        .with_generate([(IdentType::Element, "tns:Root")])
        .with_serde_quick_xml()
}

#[test]
fn generate_serde_quick_xml() {
    generate_test(
        "tests/feature/serde_empty_text/schema.xsd",
        "tests/feature/serde_empty_text/expected/serde_quick_xml.rs",
        config(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod serde_quick_xml {
    #![allow(unused_imports)]

    include!("expected/serde_quick_xml.rs");
}
