//! Inputs of the rule-stream benchmark: the code lists and rule sets of the Factur-X rules and a
//! generator for invoices with many line items.

use std::ffi::OsStr;
use std::path::Path;

use anyhow::{anyhow, Context, Error};
use xsd_parser::{Interpreter, Parser};
use xsd_parser_runtime::quick_xml::validator::{FileResolver, RuleSet, RuleSink, TestResult};

/// The code lists of the profile whose Schematron file is `schematron`: the file
/// `<name>_codedb.xml` next to it, loaded once.
pub fn code_lists(schematron: &Path) -> Result<FileResolver, Error> {
    let stem = schematron
        .file_stem()
        .and_then(OsStr::to_str)
        .with_context(|| format!("`{}` has no file name", schematron.display()))?;
    let dir = schematron.parent().unwrap_or_else(|| Path::new(""));

    Ok(FileResolver::new(dir).with_document(&format!("{stem}_codedb.xml"))?)
}

/// Compiles the `.sch` file at `path` into a rule set that declares the functions of `functions`,
/// planned with accumulators if `accumulators`.
pub fn rule_set(
    path: &Path,
    accumulators: bool,
    functions: &FileResolver,
) -> Result<RuleSet, Error> {
    compile(path, accumulators, functions)
        .map_err(|error| anyhow!("Unable to compile `{}`: {error}", path.display()))
}

fn compile(path: &Path, accumulators: bool, functions: &FileResolver) -> Result<RuleSet, Error> {
    let schemas = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file(path)?
        .finish();
    let (types, _) = Interpreter::new(&schemas).finish()?;
    let meta = types
        .schematrons
        .values()
        .next()
        .context("The file holds no Schematron schema")?;

    Ok(meta.rule_set(functions, accumulators, None)?)
}

/// `xml` with its line items repeated until it has about `total` of them.
pub fn with_line_items(xml: &str, total: usize) -> Result<String, Error> {
    const ITEM: &str = "ram:IncludedSupplyChainTradeLineItem>";
    let start = xml
        .find(&format!("<{ITEM}"))
        .context("The document has no line item")?;
    let end = xml
        .rfind(&format!("</{ITEM}"))
        .context("The document has no line item")?
        + ITEM.len()
        + 2;
    let items = &xml[start..end];
    let count = total / items.matches(&format!("<{ITEM}")).count();

    Ok(format!(
        "{}{}{}",
        &xml[..start],
        items.repeat(count),
        &xml[end..]
    ))
}

/// A [`RuleSink`] that drops the outcomes, so the measured heap is the stream's alone.
#[derive(Debug, Default)]
pub struct NullSink;

impl RuleSink for NullSink {
    fn result(&mut self, _result: &TestResult<'_>) {}
}
