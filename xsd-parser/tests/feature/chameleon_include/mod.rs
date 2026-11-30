use std::path::Path;

use url::Url;
use xsd_parser::config::{GeneratorFlags, IdentQuadruple, NamespaceIdent, Schema, SchemaIdent};
use xsd_parser::pipeline::parser::Error as ParserError;
use xsd_parser::{exec_interpreter, exec_parser, Config, IdentType, Name, Parser};

use crate::utils::{generate_test, ConfigEx};

fn config() -> Config {
    Config::test_default()
        .with_generator_flags(GeneratorFlags::USE_MODULES)
        .with_generate([(
            IdentType::Element,
            Some(NamespaceIdent::namespace(b"http://example.com/a")),
            "Root",
        )])
}

/* default */

#[test]
fn generate_default() {
    generate_test(
        "tests/feature/chameleon_include/schema.xsd",
        "tests/feature/chameleon_include/expected/default.rs",
        config(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod default {
    #![allow(unused_imports)]

    include!("expected/default.rs");
}

/* chameleon types exist in every including namespace */

#[test]
fn chameleon_type_exists_in_both_namespaces() {
    let mut config = config();
    let path = Path::new("tests/feature/chameleon_include/schema.xsd")
        .canonicalize()
        .unwrap();
    config.parser.schemas.push(Schema::File(path));

    let schemas = exec_parser(config.parser).unwrap();
    let meta = exec_interpreter(config.interpreter, &schemas).unwrap();

    let mut namespaces: Vec<_> = meta
        .items
        .keys()
        .filter(|ident| ident.name == Name::new_named("CommonType"))
        .filter_map(|ident| schemas.get_namespace_info(&ident.ns))
        .filter_map(|info| info.namespace.as_ref().map(ToString::to_string))
        .collect();
    namespaces.sort();

    assert_eq!(namespaces, ["http://example.com/a", "http://example.com/b"]);
}

/* mismatching target namespace of a cached include */

#[test]
fn include_with_mismatching_namespace_is_rejected() {
    let result = Parser::new()
        .with_default_resolver()
        .add_schema_from_file("tests/feature/chameleon_include/mismatch_a.xsd")
        .unwrap()
        .add_schema_from_file("tests/feature/chameleon_include/mismatch_b.xsd");

    assert!(
        matches!(result, Err(ParserError::MismatchingTargetNamespace { .. })),
        "expected MismatchingTargetNamespace, got: {:?}",
        result.map(|_| ())
    );
}

/* schema location of a chameleon resolves to the instance of the requested namespace */

#[test]
fn chameleon_location_resolves_per_namespace() {
    let mut config = config();
    let path = Path::new("tests/feature/chameleon_include/schema.xsd")
        .canonicalize()
        .unwrap();
    config.parser.schemas.push(Schema::File(path));

    let schemas = exec_parser(config.parser).unwrap();

    let common = Url::from_file_path(
        Path::new("tests/feature/chameleon_include/common.xsd")
            .canonicalize()
            .unwrap(),
    )
    .unwrap();
    let ident = IdentQuadruple::new("CommonType", IdentType::Type)
        .with_ns(NamespaceIdent::namespace(b"http://example.com/b"))
        .with_schema(SchemaIdent::Location(common))
        .resolve(&schemas)
        .unwrap();

    let info = schemas.get_namespace_info(&ident.ns).unwrap();
    assert!(info.schemas.contains(&ident.schema));
}
