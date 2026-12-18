use roxmltree::Document;
use xsd_parser_types::xml::{DateTime, DateTimeKind, SimpleValue};
use xsd_parser_xpath::stream::{
    evaluate_rox_with, NodeStore, NodeType, Outcome, Query, QueryId, QueryPlan, QuerySink, RoxStore,
};
use xsd_parser_xpath::{
    AtomicValue, DynamicContext, Expr, FunctionBody, FunctionDefinition, FunctionResult, Program,
    QName, RoxNode, StaticContext, XNode,
};

pub(crate) use crate::corpus::{corpus, factur_x_context, DocumentFunction, RAM, RSM};

/// The function `name` in `namespace` with untyped parameters, the declared `result` type and a
/// `body` that is one sequence expression.
pub(crate) fn function(
    namespace: &str,
    name: &str,
    params: &[&str],
    result: Option<&str>,
    body: &str,
) -> FunctionDefinition {
    FunctionDefinition {
        name: QName::new(namespace, name),
        params: params
            .iter()
            .map(|param| (QName::local(*param), None))
            .collect(),
        result: result.map(str::to_owned),
        body: FunctionBody {
            variables: Vec::new(),
            result: FunctionResult::Sequence {
                select: body.into(),
            },
        },
        namespaces: Vec::new(),
    }
}

/// The text of an `xs:string` value, `None` for a value of any other type.
pub(crate) fn as_string(value: &AtomicValue) -> Option<String> {
    match value {
        AtomicValue::Typed(typed) => match typed.value() {
            SimpleValue::String(text) => Some(text.clone()),
            _ => None,
        },
        AtomicValue::Untyped(_) => None,
    }
}

/// The value of an `xs:boolean`, `None` for a value of any other type.
pub(crate) fn as_boolean(value: &AtomicValue) -> Option<bool> {
    match value {
        AtomicValue::Typed(typed) => match typed.value() {
            SimpleValue::Boolean(boolean) => Some(*boolean),
            _ => None,
        },
        AtomicValue::Untyped(_) => None,
    }
}

/// The implicit time zone of the date checks, -05:00 like the examples of the specification.
pub(crate) const ZONE: i16 = -300;

/// The current date and time of the date checks, in UTC. It is the evening of the day before in
/// [`ZONE`].
pub(crate) const NOW: &str = "2024-03-02T02:30:00.25Z";

/// The outcome of an expression: its atomized values or the code of its error.
pub(crate) type Values = Result<Vec<AtomicValue>, &'static str>;

/// What an expression gives on the tree and while streaming.
#[derive(Debug)]
pub(crate) struct Runs {
    /// The plain evaluator on the full tree.
    pub(crate) tree: Values,
    /// The streaming evaluator without accumulators.
    pub(crate) stream: Values,
    /// The streaming evaluator with accumulators.
    pub(crate) accumulated: Values,
    /// Whether the plan with accumulators streams a part of the expression.
    pub(crate) streamed: bool,
}

impl Runs {
    /// Evaluates `expr` at the document node of `xml` in all three ways, with the implicit time
    /// zone [`ZONE`].
    pub(crate) fn of(xml: &str, expr: &str) -> Self {
        Self::run(xml, expr, true)
    }

    /// Like [`of`](Self::of), but with the implicit time zone and the current time left at what
    /// an unconfigured context has.
    pub(crate) fn unconfigured(xml: &str, expr: &str) -> Self {
        Self::run(xml, expr, false)
    }

    fn run(xml: &str, expr: &str, configured: bool) -> Self {
        let doc = Document::parse(xml).unwrap();
        let ctx = StaticContext::new()
            .namespace("p", "urn:p")
            .namespace("q", "urn:p");
        let program = Program::compile(&Expr::parse(expr).unwrap(), &ctx)
            .unwrap_or_else(|error| panic!("{expr}: {error}"));
        let mut ctx = DynamicContext::new(RoxNode::root(&doc));
        if configured {
            ctx = ctx
                .implicit_timezone(ZONE)
                .unwrap()
                .current_date_time(now())
                .unwrap();
        }
        let tree = program
            .evaluate(&ctx)
            .map(|sequence| sequence.atomize())
            .map_err(|error| error.code);
        let query = Query::new().with_expression(program);
        let plain = QueryPlan::new(vec![query.clone()]);
        let accumulating = QueryPlan::with_accumulators(vec![query]);

        Self {
            tree,
            stream: Self::stream(&plain, &doc, configured),
            accumulated: Self::stream(&accumulating, &doc, configured),
            streamed: accumulating.is_streamed(QueryId(0), 0) == Some(true),
        }
    }

    fn stream(plan: &QueryPlan, doc: &Document<'_>, configured: bool) -> Values {
        let mut sink = Collect(Vec::new());
        let mut evaluator = plan.evaluator();
        if configured {
            evaluator = evaluator
                .implicit_timezone(ZONE)
                .unwrap()
                .current_date_time(now())
                .unwrap();
        }

        evaluate_rox_with(
            evaluator,
            RoxNode::root(doc),
            &mut RoxStore::new(doc),
            &mut sink,
            None,
        );

        <[Values; 1]>::try_from(sink.0).map_or(Err("not exactly one result"), |[outcome]| outcome)
    }
}

/// The outcome of every expression of one streaming pass, in the order of `expressions`, with
/// the implicit time zone [`ZONE`] and the current time read from the system clock.
pub(crate) fn unset_clock(xml: &str, expressions: &[&str], accumulators: bool) -> Vec<Values> {
    let doc = Document::parse(xml).unwrap();
    let queries = expressions
        .iter()
        .map(|expr| {
            let program = Program::compile(&Expr::parse(expr).unwrap(), &StaticContext::new());

            Query::new().with_expression(program.unwrap())
        })
        .collect();
    let plan = if accumulators {
        QueryPlan::with_accumulators(queries)
    } else {
        QueryPlan::new(queries)
    };
    let mut sink = Collect(Vec::new());

    evaluate_rox_with(
        plan.evaluator().implicit_timezone(ZONE).unwrap(),
        RoxNode::root(&doc),
        &mut RoxStore::new(&doc),
        &mut sink,
        None,
    );

    sink.0
}

fn now() -> DateTime {
    DateTime::parse(DateTimeKind::DateTime, NOW).unwrap()
}

/// Collects the outcomes of a query.
struct Collect(Vec<Values>);

impl<TStore> QuerySink<TStore> for Collect
where
    TStore: NodeStore,
{
    type Tag = ();

    fn candidate(&mut self, _: QueryId, _: TStore::Handle, _: NodeType<'_, TStore>) {}

    fn result<'n, TNode>(&mut self, _: QueryId, _: usize, (): &(), outcome: Outcome<'_, 'n, TNode>)
    where
        TNode: XNode<'n>,
    {
        self.0.push(
            outcome
                .into_value()
                .map(|sequence| sequence.atomize())
                .map_err(|error| error.code),
        );
    }
}

/// The outcome of `$expr` on the document `$xml`, which is the same on the tree and while
/// streaming with and without accumulators, with the implicit time zone [`ZONE`].
macro_rules! everywhere {
    ($xml:expr, $expr:expr) => {{
        let expr: &str = $expr;
        let runs = $crate::utils::Runs::of($xml, expr);

        assert_eq!(runs.stream, runs.tree, "{expr}: streaming");
        assert_eq!(runs.accumulated, runs.tree, "{expr}: accumulators");

        runs.tree
    }};
}

/// The values of `$expr` on the `XML` constant of the calling module as text, or its error code.
macro_rules! texts {
    ($expr:expr) => {
        $crate::utils::everywhere!(XML, $expr)
            .map(|values| values.iter().map(ToString::to_string).collect::<Vec<_>>())
    };
}

/// The one value of `$expr` as text.
macro_rules! text {
    ($expr:expr) => {
        $crate::utils::texts!($expr).map(|mut values| values.remove(0))
    };
}

/// A successful `texts!` of one value.
macro_rules! ok {
    ($text:expr) => {
        Result::<String, &'static str>::Ok($text.to_owned())
    };
}

/// Evaluates `$expr` against the document `$xml`. `$configure` builds the dynamic context from
/// the default one, which it sees as `$ctx`. Yields `Result<Vec<AtomicValue>, EvalError>`; a node
/// in the result fails the calling test, node results are checked with the tests' own `names`.
macro_rules! eval_with {
    ($xml:expr, $expr:expr, $ctx:ident => $configure:expr) => {{
        let expr: &str = $expr;
        let doc = ::roxmltree::Document::parse($xml).unwrap();
        let ctx = $crate::utils::factur_x_context()
            .namespace("p", "urn:p")
            .namespace("q", "urn:q")
            .variable(xsd_parser_xpath::QName::local("v"));
        let program =
            xsd_parser_xpath::Program::compile(&xsd_parser_xpath::Expr::parse(expr).unwrap(), &ctx)
                .unwrap();
        let $ctx = xsd_parser_xpath::DynamicContext::new(xsd_parser_xpath::RoxNode::root(&doc));
        let context = $configure;
        let result = program.evaluate(&context);

        result.map(|sequence| {
            sequence
                .into_items()
                .into_iter()
                .map(|item| match item {
                    xsd_parser_xpath::Item::Atomic(value) => value,
                    xsd_parser_xpath::Item::Node(node) => {
                        panic!("{expr}: unexpected node {node:?}")
                    }
                })
                .collect::<Vec<_>>()
        })
    }};
}

/// Like `eval_with!` without configuring the context.
macro_rules! eval {
    ($xml:expr, $expr:expr) => {
        $crate::utils::eval_with!($xml, $expr, ctx => ctx)
    };
}

/// The values of `$expr` on the `XML` constant of the calling module; a dynamic error fails the
/// calling test.
macro_rules! value {
    ($expr:expr) => {{
        let expr: &str = $expr;

        $crate::utils::eval!(XML, expr).unwrap_or_else(|err| panic!("{expr}: {err}"))
    }};
}

/// The single value of `$expr` on the `XML` constant of the calling module.
macro_rules! one {
    ($expr:expr) => {{
        let expr: &str = $expr;
        let mut values = $crate::utils::value!(expr);
        assert_eq!(values.len(), 1, "{expr}: {values:?}");

        values.remove(0)
    }};
}

/// The string result of `$expr`.
macro_rules! string {
    ($expr:expr) => {{
        let value = $crate::utils::one!($expr);

        $crate::utils::as_string(&value).unwrap_or_else(|| panic!("{}: {value:?}", $expr))
    }};
}

/// The boolean result of `$expr`.
macro_rules! boolean {
    ($expr:expr) => {{
        let value = $crate::utils::one!($expr);

        $crate::utils::as_boolean(&value).unwrap_or_else(|| panic!("{}: {value:?}", $expr))
    }};
}

/// The error code `$expr` fails with on the `XML` constant of the calling module.
macro_rules! err {
    ($expr:expr) => {
        $crate::utils::eval!(XML, $expr).unwrap_err().code
    };
}

/// An `xs:decimal` value from its lexical form.
macro_rules! dec {
    ($text:expr) => {
        xsd_parser_xpath::AtomicValue::from(
            <xsd_parser_types::xml::Decimal as std::str::FromStr>::from_str($text).unwrap(),
        )
    };
}

pub(crate) use dec;
pub(crate) use {boolean, err, eval, eval_with, everywhere, ok, one, string, text, texts, value};
