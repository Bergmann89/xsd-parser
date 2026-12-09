use std::path::Path;

use xsd_parser::config::{
    Config, Generate, GeneratorFlags, IdentQuadruple, OptimizerFlags, Schema,
};

use super::generator::generate_test;
use super::ConfigEx;

pub fn optimizer_test<P1, P2, P3, T>(
    input_xsd: P1,
    expected_0: P2,
    expected_1: P3,
    types: T,
    flags: OptimizerFlags,
) where
    P1: AsRef<Path>,
    P2: AsRef<Path>,
    P3: AsRef<Path>,
    T: IntoIterator,
    T::Item: Into<IdentQuadruple>,
{
    let mut config = Config::test_default();

    config.optimizer.flags = OptimizerFlags::RESOLVE_TYPEDEFS;

    optimizer_test_with_config(input_xsd, expected_0, expected_1, types, flags, config);
}

pub fn optimizer_test_with_config<P1, P2, P3, T>(
    input_xsd: P1,
    expected_0: P2,
    expected_1: P3,
    types: T,
    flags: OptimizerFlags,
    mut config: Config,
) where
    P1: AsRef<Path>,
    P2: AsRef<Path>,
    P3: AsRef<Path>,
    T: IntoIterator,
    T::Item: Into<IdentQuadruple>,
{
    config
        .parser
        .schemas
        .push(Schema::File(input_xsd.as_ref().to_path_buf()));
    config.generator.generate = Generate::Types(types.into_iter().map(Into::into).collect());
    config.generator.flags -= GeneratorFlags::USE_MODULES;
    config.renderer.derive = Some(Vec::new());

    let input_xsd = input_xsd.as_ref();

    generate_test(input_xsd, expected_0, config.clone());

    config.optimizer.flags |= flags;

    generate_test(input_xsd, expected_1, config.clone());
}
