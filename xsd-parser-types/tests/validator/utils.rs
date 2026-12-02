use std::error::Error;
use std::sync::LazyLock;

use quick_xml::events::Event;
use quick_xml::Reader;
use roxmltree::Document as RoxDocument;
use xsd_parser_document::{Document, Node};
use xsd_parser_types::quick_xml::validator::{Resolver, Rule, RuleResult, RuleSet, RuleStream};
use xsd_parser_xpath::stream::Pattern;
use xsd_parser_xpath::{
    AtomicValue, DynamicContext, EvalError, Expr, FunctionResolver, FunctionSignatures, Item,
    Program, QName, RoxNode, Sequence, StaticContext, XNode, FN_NAMESPACE,
};

pub(crate) const RSM: &str = "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100";
pub(crate) const RAM: &str =
    "urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100";

pub(crate) fn context() -> StaticContext<'static> {
    StaticContext::new()
        .namespace("rsm", RSM)
        .namespace("ram", RAM)
        .resolver(&*RESOLVER)
}

/// Compiles `pattern` as context and every entry of `tests` into a rule.
pub(crate) fn rule(pattern: &str, tests: &[&str]) -> Rule {
    rule_with_lets(pattern, &[], tests)
}

/// Like [`rule`], with the variables `lets` as `(name, expression)`, declared for all programs.
pub(crate) fn rule_with_lets(pattern: &str, lets: &[(&str, &str)], tests: &[&str]) -> Rule {
    let ctx = lets.iter().fold(context(), |ctx, (name, _)| {
        ctx.variable(QName::local(*name))
    });
    let compile = |source: &str| Program::compile(&Expr::parse(source).unwrap(), &ctx).unwrap();
    let context = Pattern::compile(&Expr::parse(pattern).unwrap(), &ctx).unwrap();
    let rule = lets.iter().fold(Rule::new(context), |rule, (name, value)| {
        rule.with_let(QName::local(*name), compile(value))
    });

    tests
        .iter()
        .fold(rule, |rule, test| rule.with_test(compile(test)))
}

/// Reads `xml` with quick-xml and feeds the events to a stream over `set`.
pub(crate) fn run(set: &RuleSet, xml: &str) -> Result<Vec<RuleResult>, Box<dyn Error>> {
    run_with(set, None, xml)
}

/// Like [`run`], with the host functions of `resolver`.
pub(crate) fn run_with(
    set: &RuleSet,
    resolver: Option<&Resolver>,
    xml: &str,
) -> Result<Vec<RuleResult>, Box<dyn Error>> {
    let mut reader = Reader::from_str(xml);
    let mut stream = RuleStream::new(set, resolver, Vec::new());
    loop {
        match reader.read_event()? {
            Event::Eof => break,
            event => stream.event(&event)?,
        }
    }

    Ok(stream.finish()?)
}

/// Feeds `xml` to a stream over `set` and returns `peak_nodes` before the stream finishes.
pub(crate) fn peak_nodes(
    set: &RuleSet,
    resolver: Option<&Resolver>,
    xml: &str,
) -> Result<usize, Box<dyn Error>> {
    let mut reader = Reader::from_str(xml);
    let mut stream = RuleStream::new(set, resolver, Vec::new());
    loop {
        match reader.read_event()? {
            Event::Eof => break,
            event => stream.event(&event)?,
        }
    }
    let peak = stream.peak_nodes();
    stream.finish()?;

    Ok(peak)
}

/// Orders results by `(rule, location, test)` so the stream and the oracle can be compared.
pub(crate) fn sort(results: &mut [RuleResult]) {
    results.sort_by(|a, b| (a.0, &a.2, a.1).cmp(&(b.0, &b.2, b.1)));
}

/// The hand-written code list `document()` returns for every argument.
const CODE_LISTS: &str = r#"<codedb>
  <cl id="1"><enumeration value="urn:factur-x.eu:1p0:minimum"/><enumeration value="urn:factur-x.eu:1p0:basic"/></cl>
  <cl id="2"><enumeration value="380"/><enumeration value="381"/></cl>
  <cl id="3"><enumeration value="102"/></cl>
  <cl id="8"><enumeration value="EUR"/><enumeration value="USD"/></cl>
</codedb>"#;

/// Factur-X `document()` over [`CODE_LISTS`], and `tokenize` with the pattern `\s` only. The code
/// lists are kept as an arena document for the stream and as a `roxmltree` document for the oracle.
#[derive(Debug)]
pub(crate) struct TestResolver {
    codedb: Document,
    codedb_rox: RoxDocument<'static>,
}

/// The shared resolver of the Factur-X tests.
pub(crate) static RESOLVER: LazyLock<TestResolver> = LazyLock::new(|| TestResolver {
    codedb: Document::from_reader(CODE_LISTS.as_bytes()).unwrap(),
    codedb_rox: RoxDocument::parse(CODE_LISTS).unwrap(),
});

impl FunctionSignatures for TestResolver {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(FN_NAMESPACE, "document") && arity == 1
            || *name == QName::new(FN_NAMESPACE, "tokenize") && arity == 2
    }
}

impl<'a> FunctionResolver<'a, Node<'a>> for TestResolver {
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

impl<'a, 'input: 'a> FunctionResolver<'a, RoxNode<'a, 'input>> for TestResolver {
    fn call(
        &'a self,
        name: &QName,
        args: &[Sequence<RoxNode<'a, 'input>>],
        _ctx: &DynamicContext<'a, RoxNode<'a, 'input>>,
    ) -> Result<Sequence<RoxNode<'a, 'input>>, EvalError> {
        if name.local == "document" {
            return Ok(Sequence::from(RoxNode::root(&self.codedb_rox)));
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
            "the test resolver tokenizes with the pattern \\s only",
        )),
    }
}
