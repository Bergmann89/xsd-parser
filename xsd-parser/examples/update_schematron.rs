//! This example is used to generate and update the Schematron types used in
//! `xsd-parser` (see `sch_generated.rs`).
//!
//! It generates types from the Schematron schema with deserialization support
//! enabled.

#![allow(missing_docs)]

use std::env::{args, current_dir};
use std::fs::write;
use std::path::PathBuf;

use anyhow::Error;
use quote::ToTokens;
use tracing_subscriber::{fmt, EnvFilter};

use xsd_parser::config::{
    Config, Generate, GeneratorFlags, IdentQuadruple, InterpreterFlags, OptimizerFlags,
    ParserFlags, Resolver, Schema,
};
use xsd_parser::models::meta::{ElementMeta, ElementMetaVariant, MetaTypeVariant};
use xsd_parser::models::schema::xs::{BasicNamespaceListItemType, NamespaceListType};
use xsd_parser::{
    exec_generator_with_ident_cache, exec_interpreter_with_ident_cache, exec_optimizer,
    exec_parser, exec_render, IdentType,
};

fn is_local_any(element: &ElementMeta) -> bool {
    let ElementMetaVariant::Any { meta } = &element.variant else {
        return false;
    };

    matches!(
        &meta.namespace,
        Some(NamespaceListType::BasicNamespaceList(list))
            if list.0 == [BasicNamespaceListItemType::Local]
    )
}

fn main() -> Result<(), Error> {
    // Initialize the logging framework. Log output can be controlled using the
    // `RUST_LOG` environment variable.
    fmt()
        .without_time()
        .with_file(true)
        .with_level(true)
        .with_line_number(true)
        .with_thread_ids(true)
        .with_thread_names(true)
        .pretty()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cwd = current_dir()?;
    let mut args = args().skip(1);

    // The XML schema is a second input, because `schematron.xsd` imports the XML
    // namespace without a location.
    let inputs = [
        cwd.join("schema/schematron.xsd"),
        cwd.join("schema/xml.xsd"),
    ];
    let output = match args.next() {
        Some(output) => PathBuf::from(output),
        None => cwd.join("src/models/schema/sch_generated_new.rs"),
    };

    tracing::info!("Generate Code for {inputs:#?} to {output:#?}");

    // Creates the default configuration and enables code generation for
    // `quick_xml` deserialization.
    let mut config = Config::default().with_quick_xml_deserialize_config(true, false);

    // Enables all parser flags (see the flags documentation for details), sets
    // the input file, and activates file resolvers to handle imports and includes.
    config.parser.flags = ParserFlags::all();
    config.parser.schemas = inputs.into_iter().map(Schema::File).collect();
    config.parser.resolver = vec![Resolver::File];

    config.interpreter.flags = InterpreterFlags::all() - InterpreterFlags::WITH_NUM_BIG_INT;

    // Enables all optimizer flags (refer to the flags documentation for details).
    config.optimizer.flags = OptimizerFlags::all() - OptimizerFlags::SIMPLIFY_MIXED_TYPES;

    // The generator configuration sets the following:
    //   -  Enables all generator flags except the separate modules per schema, the
    //      support types for `any`, mixed and nillable content, absolute paths, and
    //      advanced enums.
    //   -  Disables name postfixing for elements and element types, as the schema
    //      already uses distinct names.
    //   -  Instructs the generator to produce code for the sch:schema element and
    //      its dependent types.
    //   -  Derives the generated types from `Debug`, `Clone`, `Eq`, and `PartialEq`.
    config.generator.flags = GeneratorFlags::all()
        - GeneratorFlags::USE_MODULES
        - GeneratorFlags::USE_TYPE_MODULES
        - GeneratorFlags::NILLABLE_TYPE_SUPPORT
        - GeneratorFlags::BUILD_IN_ABSOLUTE_PATHS
        - GeneratorFlags::ABSOLUTE_PATHS_INSTEAD_USINGS
        - GeneratorFlags::ADVANCED_ENUMS;
    config.generator.type_postfix.element = String::default();
    config.generator.type_postfix.element_type = String::default();
    config.generator.generate = Generate::Types(vec![IdentQuadruple::from((
        IdentType::ElementType,
        "sch:schema",
    ))]);
    config.renderer.derive = Some(
        ["Debug", "Clone", "Eq", "PartialEq"]
            .into_iter()
            .map(String::from)
            .collect(),
    );

    let schemas = exec_parser(config.parser)?;
    let (meta_types, ident_cache) =
        exec_interpreter_with_ident_cache(config.interpreter, &schemas)?;
    let mut meta_types = meta_types;

    // The generated code does not check the namespace of `xs:any`, so the
    // `##local` wildcard of `sch:foreign-element` would only add a second,
    // identical variant to every content enum.
    for ty in meta_types.items.values_mut() {
        if let MetaTypeVariant::Choice(group) = &mut ty.variant {
            group.elements.0.retain(|element| !is_local_any(element));
        }
    }

    let meta_types = exec_optimizer(config.optimizer, meta_types)?;
    let data_types = exec_generator_with_ident_cache(
        config.generator,
        &schemas,
        Some(&ident_cache),
        &meta_types,
    )?;
    let module = exec_render(config.renderer, &data_types)?;
    let code = module.to_token_stream().to_string();

    tracing::info!("Write Code");
    write(output, &code)?;

    Ok(())
}
