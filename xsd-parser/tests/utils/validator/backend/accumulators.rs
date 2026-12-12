//! The rule stream on the projected tree with accumulators.

use std::error::Error;

use xsd_parser::models::meta::SchematronMeta;
use xsd_parser_types::quick_xml::validator::{Resolver, RuleResult};

/// Runs `meta` on `xml`, the results are not sorted.
pub(crate) fn run(
    meta: &SchematronMeta,
    xml: &str,
    resolver: &Resolver,
) -> Result<Vec<RuleResult>, Box<dyn Error>> {
    super::super::run_with(&meta.rule_set(resolver, true, None)?, Some(resolver), xml)
}

/// The peak of the projected tree while `meta` runs on `xml`.
pub(crate) fn peak_nodes(
    meta: &SchematronMeta,
    xml: &str,
    resolver: &Resolver,
) -> Result<usize, Box<dyn Error>> {
    super::super::peak_nodes(&meta.rule_set(resolver, true, None)?, Some(resolver), xml)
}
