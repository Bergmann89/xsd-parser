//! The rule stream with the streamable parts computed on the fly.

use std::error::Error;

use xsd_parser_types::quick_xml::validator::{Hybrid, RuleResult};

use crate::schematron::Schema;
use crate::utils::{self, TestResolver};

/// Runs `schema` on `xml`, the results are not sorted.
pub(crate) fn run(
    schema: &Schema,
    xml: &str,
    resolver: &TestResolver,
) -> Result<Vec<RuleResult>, Box<dyn Error>> {
    utils::run_with(&schema.rule_set::<Hybrid>(resolver)?, Some(resolver), xml)
}

/// The peak of the projected tree while `schema` runs on `xml`.
pub(crate) fn peak_nodes(
    schema: &Schema,
    xml: &str,
    resolver: &TestResolver,
) -> Result<usize, Box<dyn Error>> {
    utils::peak_nodes(&schema.rule_set::<Hybrid>(resolver)?, Some(resolver), xml)
}
