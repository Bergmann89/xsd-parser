//! The value `1.50` has one fraction digit, so it is valid for `fractionDigits="1"`.

use xsd_parser::{config::OptimizerFlags, Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default()
        .without_optimizer_flags(OptimizerFlags::USE_UNRESTRICTED_BASE_TYPE_SIMPLE)
        .with_generate([(IdentType::Element, "tns:Price")])
}

/* default */

#[test]
fn generate_default() {
    generate_test(
        "tests/feature/fraction_digits_trailing_zero/schema.xsd",
        "tests/feature/fraction_digits_trailing_zero/expected/default.rs",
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
        "tests/feature/fraction_digits_trailing_zero/schema.xsd",
        "tests/feature/fraction_digits_trailing_zero/expected/quick_xml.rs",
        config().with_quick_xml(),
    );
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_quick_xml() {
    use quick_xml::Price;

    let obj = crate::utils::quick_xml_read_test::<Price, _>(
        "tests/feature/fraction_digits_trailing_zero/example/default.xml",
    );

    assert_eq!(*obj, 1.5_f64);
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_quick_xml_invalid() {
    use quick_xml::Price;
    use xsd_parser_runtime::facets::ValidateError;
    use xsd_parser_runtime::quick_xml::ErrorKind;

    let err = crate::utils::quick_xml_read_test_result::<Price, _>(
        "tests/feature/fraction_digits_trailing_zero/example/invalid.xml",
    )
    .unwrap_err();

    assert!(matches!(
        err.kind,
        ErrorKind::InvalidValue(_, ValidateError::FractionDigits(1))
    ));
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    #![allow(unused_imports)]

    include!("expected/quick_xml.rs");
}
