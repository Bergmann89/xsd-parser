use xsd_parser::{config::OptimizerFlags, Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default()
        .without_optimizer_flags(OptimizerFlags::USE_UNRESTRICTED_BASE_TYPE_SIMPLE)
        .with_generate([
            (IdentType::Type, "tns:StringLen"),
            (IdentType::Type, "tns:TokenLen"),
            (IdentType::Type, "tns:UriLen"),
            (IdentType::Type, "tns:DerivedLen"),
        ])
}

#[test]
fn generate_default() {
    generate_test(
        "tests/feature/facets_length/schema.xsd",
        "tests/feature/facets_length/expected/default.rs",
        config(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod default {
    #![allow(unused_imports)]

    include!("expected/default.rs");
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn length_counts_characters() {
    use default::{DerivedLenType, StringLenType, TokenLenType, UriLenType};
    use xsd_parser_types::xml::Token;

    // 4 characters, 8 bytes
    assert!(StringLenType::validate_value(&"Äöüß".into()).is_err());
    // 10 characters, 11 bytes
    assert!(StringLenType::validate_value(&"Äbcdefghij".into()).is_ok());

    // 3 characters, 6 bytes
    assert!(TokenLenType::validate_value(&Token::from("äöü")).is_ok());
    assert!(UriLenType::validate_value(&Token::from("äöü")).is_ok());

    // 6 characters, 7 bytes
    assert!(DerivedLenType::validate_value(&"Äbcdef".into()).is_ok());
    // 7 characters, 8 bytes
    assert!(DerivedLenType::validate_value(&"Äbcdefg".into()).is_err());
}
