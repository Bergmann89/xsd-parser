#![allow(dead_code, missing_docs, unreachable_pub)]
#![cfg_attr(feature = "update-expectations", allow(unused_imports))]

mod generator;
mod optimizer;
mod quick_xml;
mod serde;

#[cfg(feature = "validator")]
pub mod validator;

use xsd_parser::config::{Config, Generate, GeneratorFlags, OptimizerFlags};

pub use self::generator::*;
pub use self::optimizer::*;
pub use self::quick_xml::*;
pub use self::serde::*;

pub trait ConfigEx {
    fn test_default() -> Self;
}

impl ConfigEx for Config {
    fn test_default() -> Self {
        let mut config = Config::default();

        config.optimizer.flags |= OptimizerFlags::RESOLVE_TYPEDEFS;
        config.optimizer.flags |= OptimizerFlags::USE_UNRESTRICTED_BASE_TYPE_SIMPLE;

        config.generator.generate = Generate::Named;
        config.generator.type_postfix.element_type = "Type".into();
        config.generator.flags |= GeneratorFlags::FLATTEN_STRUCT_CONTENT;

        config
    }
}
