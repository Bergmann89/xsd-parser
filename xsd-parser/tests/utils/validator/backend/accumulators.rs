//! The rule stream on the projected tree with accumulators.

use std::error::Error;

use xsd_parser::models::schema::sch::Schema;
use xsd_parser_types::quick_xml::validator::{Resolver, RuleResult};

/// Runs `schema` on `xml`, the results are not sorted.
pub(crate) fn run(
    schema: &Schema,
    xml: &str,
    resolver: &Resolver,
) -> Result<Vec<RuleResult>, Box<dyn Error>> {
    super::super::run_with(&schema.rule_set(resolver, true)?, Some(resolver), xml)
}

/// The peak of the projected tree while `schema` runs on `xml`.
pub(crate) fn peak_nodes(
    schema: &Schema,
    xml: &str,
    resolver: &Resolver,
) -> Result<usize, Box<dyn Error>> {
    super::super::peak_nodes(&schema.rule_set(resolver, true)?, Some(resolver), xml)
}
