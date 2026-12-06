//! Inputs of the rule-stream benchmark: the host functions of the Factur-X rules and a generator
//! for invoices with many line items.

use std::path::Path;

use anyhow::{anyhow, Context, Error};
use xsd_parser_document::{Document, Node};
use xsd_parser_types::quick_xml::validator::{RuleId, RuleSet, RuleSink};
use xsd_parser_xpath::{
    AtomicValue, DynamicContext, EvalError, FunctionResolver, FunctionSignatures, Item, QName,
    Sequence, XNode, FN_NAMESPACE,
};

use crate::schematron::Schema;

/// The hand-written code list `document()` returns for every argument.
const CODE_LISTS: &str = r#"<codedb>
  <cl id="1"><enumeration value="urn:factur-x.eu:1p0:minimum"/><enumeration value="urn:factur-x.eu:1p0:basic"/></cl>
  <cl id="2"><enumeration value="380"/><enumeration value="381"/></cl>
  <cl id="3"><enumeration value="102"/></cl>
  <cl id="8"><enumeration value="EUR"/><enumeration value="USD"/></cl>
</codedb>"#;

/// Factur-X `document()` over [`CODE_LISTS`], and `tokenize` with the pattern `\s` only.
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
        Schema::read(path)
            .and_then(|schema| schema.rule_set(self, accumulators))
            .map_err(|error| anyhow!("Unable to compile `{}`: {error}", path.display()))
    }
}

impl FunctionSignatures for CodeLists {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(FN_NAMESPACE, "document") && arity == 1
            || *name == QName::new(FN_NAMESPACE, "tokenize") && arity == 2
    }
}

impl<'a> FunctionResolver<'a, Node<'a>> for CodeLists {
    fn call(
        &'a self,
        name: &QName,
        args: &[Sequence<Node<'a>>],
        _ctx: &DynamicContext<'a, Node<'a>>,
    ) -> Result<Sequence<Node<'a>>, EvalError> {
        if name.local == "document" {
            return Ok(Sequence::from(self.codedb.root_node()));
        }

        tokenize(args)
    }
}

/// `tokenize` with the pattern `\s` only.
fn tokenize<'a, N>(args: &[Sequence<N>]) -> Result<Sequence<N>, EvalError>
where
    N: XNode<'a>,
{
    let text = |arg: Option<&Sequence<N>>| {
        arg.map(Sequence::atomize)
            .and_then(|values| match values.as_slice() {
                [AtomicValue::String(s) | AtomicValue::UntypedAtomic(s)] => Some(s.clone()),
                _ => None,
            })
    };
    match (text(args.first()), text(args.get(1))) {
        (Some(input), Some(pattern)) if pattern == "\\s" && input.is_empty() => Ok(Sequence::new()),
        (Some(input), Some(pattern)) if pattern == "\\s" => Ok(input
            .split([' ', '\t', '\n', '\r'])
            .map(|token| Item::Atomic(AtomicValue::String(token.to_owned())))
            .collect()),
        _ => Err(EvalError::new(
            "FORX0002",
            "the benchmark resolver tokenizes with the pattern \\s only",
        )),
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
