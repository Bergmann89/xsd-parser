pub mod backend;
pub mod schematron;

use std::error::Error;
use std::sync::LazyLock;

use quick_xml::events::Event;
use quick_xml::Reader;
use roxmltree::Document as RoxDocument;
use xsd_parser_runtime::document::{Document, Node};
use xsd_parser_runtime::quick_xml::validator::{
    Resolver, Rule, RuleResult, RuleSet, RuleSink, RuleStream,
};
use xsd_parser_xpath::stream::Pattern;
use xsd_parser_xpath::{
    DynamicContext, EvalError, Expr, FunctionResolver, FunctionSignatures, Program, QName, RoxNode,
    Sequence, StaticContext, XNode, FN_NAMESPACE,
};

use self::schematron::{RAM, RSM};

/// Compiles `pattern` as context and every entry of `tests` into a rule.
pub(crate) fn rule(pattern: &str, tests: &[&str]) -> Rule {
    let ctx = StaticContext::new()
        .namespace("rsm", RSM)
        .namespace("ram", RAM)
        .resolver(&*RESOLVER);
    let context = Pattern::compile(&Expr::parse(pattern).unwrap(), &ctx).unwrap();

    tests.iter().fold(Rule::new(context), |rule, test| {
        rule.with_test(program(test, &ctx).unwrap())
    })
}

/// Compiles `source` in `ctx`.
pub(crate) fn program(source: &str, ctx: &StaticContext<'_>) -> Result<Program, Box<dyn Error>> {
    Ok(Program::compile(&Expr::parse(source)?, ctx)?)
}

/// What a rule set streams: the keyed accumulators (indexes) and the expressions that have
/// streamed parts. Read from the `Debug` output of the set, which names no private item.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Streamed {
    pub(crate) indexes: usize,
    pub(crate) expressions: usize,
}

impl Streamed {
    /// Counts the streamed parts of `set`, which has to be planned with accumulators.
    pub(crate) fn of(set: &RuleSet) -> Self {
        let text = format!("{set:#?}");
        let mut expressions = 0;
        let mut previous = "";
        for line in text.lines().map(str::trim) {
            expressions += usize::from(previous.starts_with("pin:") && line == "slots: [");
            previous = line;
        }

        Self {
            indexes: text.matches("key: Some(").count(),
            expressions,
        }
    }
}

/// Evaluates `source` with `root` as the context node and `resolver` as host functions, and
/// returns the atomized items as text.
pub(crate) fn eval_on<'a, TNode, TResolver>(
    resolver: &'a TResolver,
    root: TNode,
    source: &str,
) -> Result<Vec<String>, EvalError>
where
    TNode: XNode<'a>,
    TResolver: FunctionResolver<'a, TNode>,
{
    let ctx = StaticContext::new().resolver(resolver);
    let program =
        program(source, &ctx).map_err(|error| EvalError::new("TEST", error.to_string()))?;
    let dynamic = DynamicContext::new(root).resolver(resolver);
    let items = program.evaluate(&dynamic)?;

    Ok(items.atomize().iter().map(ToString::to_string).collect())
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
    Ok(feed(set, resolver, Vec::new(), xml)?.finish()?)
}

/// Feeds `xml` to a stream over `set` and returns `peak_nodes` before the stream finishes.
pub(crate) fn peak_nodes(
    set: &RuleSet,
    resolver: Option<&Resolver>,
    xml: &str,
) -> Result<usize, Box<dyn Error>> {
    let stream = feed(set, resolver, Vec::<RuleResult>::new(), xml)?;
    let peak = stream.peak_nodes();
    stream.finish()?;

    Ok(peak)
}

/// Reads `xml` with quick-xml and feeds the events to a stream over `set` that collects into
/// `sink`, the stream is not finished yet.
pub(crate) fn feed<'r, TSink>(
    set: &'r RuleSet,
    resolver: Option<&'r Resolver>,
    sink: TSink,
    xml: &str,
) -> Result<RuleStream<'r, TSink>, Box<dyn Error>>
where
    TSink: RuleSink,
{
    let mut reader = Reader::from_str(xml);
    let mut stream = RuleStream::new(set, resolver, sink);
    loop {
        match reader.read_event()? {
            Event::Eof => break,
            event => stream.event(&event)?,
        }
    }

    Ok(stream)
}

/// Orders results by `(rule, location, test)` so the stream and the oracle can be compared.
pub(crate) fn sort(results: &mut [RuleResult]) {
    results.sort_by(|a, b| (a.0, &a.2, a.1).cmp(&(b.0, &b.2, b.1)));
}

/// Whether `name` with `arity` arguments is `document#1`.
fn is_document(name: &QName, arity: usize) -> bool {
    *name == QName::new(FN_NAMESPACE, "document") && arity == 1
}

/// The hand-written code list [`TestResolver`] returns for every `document()` argument.
const CODE_LISTS: &str = r#"<codedb>
  <cl id="1"><enumeration value="urn:factur-x.eu:1p0:minimum"/><enumeration value="urn:factur-x.eu:1p0:basic"/></cl>
  <cl id="2"><enumeration value="380"/><enumeration value="381"/></cl>
  <cl id="3"><enumeration value="102"/></cl>
  <cl id="8"><enumeration value="EUR"/><enumeration value="USD"/></cl>
</codedb>"#;

/// `document()` over [`CODE_LISTS`] for every uri, as an arena document for the stream and as a
/// `roxmltree` document for the oracle.
#[derive(Debug)]
pub(crate) struct TestResolver {
    codedb: Document,
    codedb_rox: RoxDocument<'static>,
}

/// The shared resolver of the hand-written cases.
pub(crate) static RESOLVER: LazyLock<TestResolver> = LazyLock::new(|| TestResolver {
    codedb: Document::from_reader(CODE_LISTS.as_bytes()).unwrap(),
    codedb_rox: RoxDocument::parse(CODE_LISTS).unwrap(),
});

impl FunctionSignatures for TestResolver {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        is_document(name, arity)
    }
}

impl<'a> FunctionResolver<'a, Node<'a>> for TestResolver {
    fn call(
        &'a self,
        _name: &QName,
        _args: &[Sequence<Node<'a>>],
        _ctx: &DynamicContext<'a, Node<'a>>,
    ) -> Result<Sequence<Node<'a>>, EvalError> {
        Ok(Sequence::from(self.codedb.root_node()))
    }
}

impl<'a, 'input: 'a> FunctionResolver<'a, RoxNode<'a, 'input>> for TestResolver {
    fn call(
        &'a self,
        _name: &QName,
        _args: &[Sequence<RoxNode<'a, 'input>>],
        _ctx: &DynamicContext<'a, RoxNode<'a, 'input>>,
    ) -> Result<Sequence<RoxNode<'a, 'input>>, EvalError> {
        Ok(Sequence::from(RoxNode::root(&self.codedb_rox)))
    }
}

/// The `document()` of the oracle, the counterpart of [`Resolver`] for `roxmltree` nodes.
pub(crate) type OracleResolver = dyn for<'a> FunctionResolver<'a, RoxNode<'a, 'a>>;

/// `document()` for the oracle: the file `name`, given as its parsed text. Any other uri is
/// FODC0002, like in the `FileResolver` of the streams.
#[derive(Debug)]
pub(crate) struct OracleFile {
    name: String,
    document: RoxDocument<'static>,
}

impl OracleFile {
    /// Parses `text`, served as the document `name`.
    pub(crate) fn new(name: &str, text: &'static str) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            name: name.to_owned(),
            document: RoxDocument::parse(text)?,
        })
    }
}

impl FunctionSignatures for OracleFile {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        is_document(name, arity)
    }
}

impl<'a, 'input: 'a> FunctionResolver<'a, RoxNode<'a, 'input>> for OracleFile {
    fn call(
        &'a self,
        _name: &QName,
        args: &[Sequence<RoxNode<'a, 'input>>],
        _ctx: &DynamicContext<'a, RoxNode<'a, 'input>>,
    ) -> Result<Sequence<RoxNode<'a, 'input>>, EvalError> {
        let uri = args.iter().flat_map(Sequence::atomize).next();

        match uri.map(|uri| uri.to_string()) {
            Some(uri) if uri == self.name => Ok(Sequence::from(RoxNode::root(&self.document))),
            other => Err(EvalError::new(
                "FODC0002",
                format!("document `{}` was not loaded", other.unwrap_or_default()),
            )),
        }
    }
}
