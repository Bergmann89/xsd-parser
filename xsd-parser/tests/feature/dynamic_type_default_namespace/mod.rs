//! The documents declare a default namespace that is not the namespace of the
//! dynamic type.

use xsd_parser::{
    config::{GeneratorFlags, OptimizerFlags},
    Config, IdentType,
};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default()
        .with_derive(["Debug"])
        .with_quick_xml()
        .with_generator_flags(GeneratorFlags::FLATTEN_CONTENT)
        .with_dynamic_type((IdentType::Type, "s:Point"))
        .with_generate([(IdentType::Element, "tns:Drawing")])
}

/* quick_xml */

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/dynamic_type_default_namespace/schema.xsd",
        "tests/feature/dynamic_type_default_namespace/expected/quick_xml.rs",
        config(),
    );
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_quick_xml() {
    use quick_xml::{ColoredPointType, Drawing, PointDyn};

    let obj = crate::utils::quick_xml_read_test::<Drawing, _>(
        "tests/feature/dynamic_type_default_namespace/example/default.xml",
    );

    let [point, colored] = obj.point.as_slice() else {
        panic!("Expected two points");
    };

    let point = point.0.as_any().downcast_ref::<PointDyn>().unwrap();
    assert_eq!(point.x, 1);

    let colored = colored.0.as_any();
    let colored = colored.downcast_ref::<ColoredPointType>().unwrap();
    assert_eq!(colored.x, 2);
    assert_eq!(colored.color, "red");
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_quick_xml_wrong_namespace() {
    crate::utils::quick_xml_read_test_result::<quick_xml::Drawing, _>(
        "tests/feature/dynamic_type_default_namespace/example/wrong_namespace.xml",
    )
    .unwrap_err();
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    #![allow(unused_imports)]

    include!("expected/quick_xml.rs");
}

/* quick_xml (optimized) */

#[test]
fn generate_quick_xml_optimized() {
    generate_test(
        "tests/feature/dynamic_type_default_namespace/schema.xsd",
        "tests/feature/dynamic_type_default_namespace/expected/quick_xml_optimized.rs",
        config().with_optimizer_flags(OptimizerFlags::all()),
    );
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_quick_xml_optimized() {
    use quick_xml_optimized::{Drawing, PointType};

    let obj = crate::utils::quick_xml_read_test::<Drawing, _>(
        "tests/feature/dynamic_type_default_namespace/example/default.xml",
    );

    let [PointType::Point(point), PointType::ColoredPoint(colored)] = obj.point.as_slice() else {
        panic!("Expected `PointType::Point` and `PointType::ColoredPoint`");
    };

    assert_eq!(point.x, 1);
    assert_eq!(colored.x, 2);
    assert_eq!(colored.color, "red");
}

#[test]
#[cfg(not(feature = "update-expectations"))]
fn read_quick_xml_optimized_wrong_namespace() {
    crate::utils::quick_xml_read_test_result::<quick_xml_optimized::Drawing, _>(
        "tests/feature/dynamic_type_default_namespace/example/wrong_namespace.xml",
    )
    .unwrap_err();
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_optimized {
    #![allow(unused_imports)]

    include!("expected/quick_xml_optimized.rs");
}
