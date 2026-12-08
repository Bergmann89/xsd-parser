//! Inputs of the rule-stream benchmark: the host functions of the Factur-X rules and a generator
//! for invoices with many line items.

use std::path::Path;

use anyhow::{anyhow, Context, Error};
use xsd_parser::Parser;
use xsd_parser_document::{Document, Node};
use xsd_parser_types::quick_xml::validator::{RuleId, RuleSet, RuleSink};
use xsd_parser_xpath::{
    DynamicContext, EvalError, FunctionResolver, FunctionSignatures, QName, Sequence, FN_NAMESPACE,
};

/// The hand-written code list `document()` returns for every argument.
const CODE_LISTS: &str = r#"<codedb>
  <cl id="1"><enumeration value="urn:factur-x.eu:1p0:minimum"/><enumeration value="urn:factur-x.eu:1p0:basic"/></cl>
  <cl id="2"><enumeration value="380"/><enumeration value="381"/></cl>
  <cl id="3"><enumeration value="102"/></cl>
  <cl id="8"><enumeration value="EUR"/><enumeration value="USD"/></cl>
</codedb>"#;

/// Factur-X `document()` over [`CODE_LISTS`].
#[derive(Debug)]
pub struct CodeLists {
    codedb: Document,
}

impl CodeLists {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            codedb: Document::from_reader(CODE_LISTS.as_bytes())
                .context("Unable to parse the code lists")?,
        })
    }

    /// Compiles the `.sch` file at `path` into a rule set that declares the functions of `self`,
    /// planned with accumulators if `accumulators`.
    pub fn rule_set(&self, path: &Path, accumulators: bool) -> Result<RuleSet, Error> {
        let compile = || -> Result<RuleSet, Error> {
            let schemas = Parser::new()
                .with_default_resolver()
                .add_schematron_from_file(path)?
                .finish();
            let (_, info) = schemas
                .schematrons()
                .next()
                .context("The file holds no Schematron schema")?;

            Ok(info.schema.rule_set(self, accumulators)?)
        };

        compile().map_err(|error| anyhow!("Unable to compile `{}`: {error}", path.display()))
    }
}

impl FunctionSignatures for CodeLists {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(FN_NAMESPACE, "document") && arity == 1
    }
}

impl<'a> FunctionResolver<'a, Node<'a>> for CodeLists {
    fn call(
        &'a self,
        _name: &QName,
        _args: &[Sequence<Node<'a>>],
        _ctx: &DynamicContext<'a, Node<'a>>,
    ) -> Result<Sequence<Node<'a>>, EvalError> {
        Ok(Sequence::from(self.codedb.root_node()))
    }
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

/// A [`RuleSink`] that only counts the outcomes, so the measured heap is the stream's alone.
#[derive(Debug, Default)]
pub struct CountingSink {
    /// Number of reported outcomes.
    pub results: usize,
    /// Number of outcomes that are not `Ok(true)`.
    pub failed: usize,
}

impl RuleSink for CountingSink {
    fn result(
        &mut self,
        _rule: RuleId,
        _test: usize,
        _location: &str,
        outcome: Result<bool, EvalError>,
    ) {
        self.results += 1;
        self.failed += usize::from(!matches!(outcome, Ok(true)));
    }
}
