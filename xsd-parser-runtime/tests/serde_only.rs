//! A snapshot of generated `serde` code with facets compiles and runs with the features
//! `serde` and `xml` alone: the facet checks live in [`xsd_parser_runtime::facets`], so the
//! feature `quick-xml` is not needed.

#![cfg(all(feature = "serde", feature = "xml", not(feature = "quick-xml")))]

use std::error::Error;

const DOCUMENT: &str = include_str!("../../xsd-parser/tests/feature/facets/example/default.xml");

#[test]
fn generated_serde_code_reads_a_document_and_checks_facets() -> Result<(), Box<dyn Error>> {
    #[allow(clippy::pedantic, clippy::ptr_arg, unreachable_pub)]
    mod generated {
        include!("../../xsd-parser/tests/feature/facets/expected/serde_xml_rs.rs");
    }
    use generated::{NegativeDecimalType, Root, RootTypeContent};

    let root = serde_xml_rs::from_str::<Root>(DOCUMENT)?;

    assert_eq!(root.content.len(), 5);
    assert!(matches!(
        root.content.first(),
        Some(RootTypeContent::NegativeDecimal(x)) if x.0.eq(&-1234.56_f64)
    ));
    assert!(NegativeDecimalType::validate_str("-1234.56").is_ok());
    assert!(NegativeDecimalType::validate_str("-1234.567").is_err());

    Ok(())
}
