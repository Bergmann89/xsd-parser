use xsd_parser::{config::SerdeXmlRsVersion, Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default().with_generate([(IdentType::Element, "Root")])
}

/* serde_xml_rs */

#[test]
fn generate_serde_xml_rs() {
    generate_test(
        "tests/feature/serde_enum_union/schema.xsd",
        "tests/feature/serde_enum_union/expected/serde_xml_rs.rs",
        config().with_serde_xml_rs(SerdeXmlRsVersion::Version08AndAbove),
    );
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_write_serde_xml_rs() {
    use serde_xml_rs::{Root, RootKindValue};

    let obj = ::serde_xml_rs::from_str::<Root>("<Root><Kind>a</Kind></Root>").unwrap();
    assert!(matches!(*obj.kind, RootKindValue::A));

    let obj = ::serde_xml_rs::from_str::<Root>("<Root><Kind>b</Kind></Root>").unwrap();
    assert!(matches!(&*obj.kind, RootKindValue::String(x) if x == "b"));

    let xml = ::serde_xml_rs::to_string(&obj).unwrap();
    assert!(xml.contains("<Kind>b</Kind>"));
}

#[cfg(not(feature = "update-expectations"))]
mod serde_xml_rs {
    #![allow(unused_imports)]

    include!("expected/serde_xml_rs.rs");
}

/* serde_xml_rs v0.7 */

#[test]
fn generate_serde_xml_rs_v7() {
    generate_test(
        "tests/feature/serde_enum_union/schema.xsd",
        "tests/feature/serde_enum_union/expected/serde_xml_rs_v7.rs",
        config().with_serde_xml_rs(SerdeXmlRsVersion::Version07AndBelow),
    );
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_write_serde_xml_rs_v7() {
    use serde_xml_rs_v7::{Root, RootKindType};

    let obj = ::serde_xml_rs_v7::from_str::<Root>("<Root><Kind>a</Kind></Root>").unwrap();
    assert!(matches!(obj.kind, RootKindType::A));

    let obj = ::serde_xml_rs_v7::from_str::<Root>("<Root><Kind>b</Kind></Root>").unwrap();
    assert!(matches!(&obj.kind, RootKindType::String(x) if x == "b"));

    let xml = ::serde_xml_rs_v7::to_string(&obj).unwrap();
    assert!(xml.contains("<Kind>b</Kind>"));
}

#[cfg(not(feature = "update-expectations"))]
mod serde_xml_rs_v7 {
    #![allow(unused_imports)]

    include!("expected/serde_xml_rs_v7.rs");
}

/* serde_quick_xml */

#[test]
fn generate_serde_quick_xml() {
    generate_test(
        "tests/feature/serde_enum_union/schema.xsd",
        "tests/feature/serde_enum_union/expected/serde_quick_xml.rs",
        config().with_serde_quick_xml(),
    );
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_write_serde_quick_xml() {
    use serde_quick_xml::{Root, RootKindType};

    let obj = ::quick_xml::de::from_str::<Root>("<Root><Kind>a</Kind></Root>").unwrap();
    assert!(matches!(obj.kind, RootKindType::A));

    let obj = ::quick_xml::de::from_str::<Root>("<Root><Kind>b</Kind></Root>").unwrap();
    assert!(matches!(&obj.kind, RootKindType::String(x) if x == "b"));

    let xml = ::quick_xml::se::to_string(&obj).unwrap();
    assert!(xml.contains("<Kind>b</Kind>"));
}

#[cfg(not(feature = "update-expectations"))]
mod serde_quick_xml {
    #![allow(unused_imports)]

    include!("expected/serde_quick_xml.rs");
}
