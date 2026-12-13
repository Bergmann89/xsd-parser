//! The query stream against the plain evaluator on the full tree.

use std::error::Error;
use std::iter::successors;

use quick_xml::events::Event;
use quick_xml::Reader;
use xsd_parser_document::{
    Document, EventTarget, Node, NodeId, ProjectedBuilder, QueryResult, QueryStream,
};
use xsd_parser_xpath::stream::{
    NodeType, Outcome as Detailed, Pattern, Query, QueryId, QueryPlan, QuerySink,
};
use xsd_parser_xpath::{
    AtomicValue, DynamicContext, Expr, NodeKind, Program, QName, StaticContext, XNode,
};

const XML: &str = r#"<r xmlns:p="urn:p"><a n="1"><b x="1">10</b><x/><b/></a><a n="x"><b><b>20</b></b><l/></a><p:e><b>30</b></p:e></r>"#;

const SPECS: &[Spec] = &[
    spec(Some("//b"), &[], &[], &["string(.)", "count(b)"]),
    spec(Some("//b"), &["//b[../@n = '1']"], &[], &["name(..)"]),
    spec(Some("//a"), &[], &[("n", "xs:integer(@n)")], &["$n + 1"]),
    spec(Some("//a"), &[], &[], &["count(//b) > 3", "count(//l)"]),
    spec(
        None,
        &[],
        &[],
        &["string(/)", "count(//l)", "sum(//b[not(b)])"],
    ),
];

#[test]
fn query_stream_equals_the_full_tree_reference() -> Result<(), Box<dyn Error>> {
    let expected = reference(SPECS, &Document::from_reader(XML.as_bytes())?)?;
    for accumulators in [false, true] {
        let plan = plan(SPECS, accumulators)?;
        let mut stream = QueryStream::new(&plan, None, Located::default());
        feed(&mut stream, XML)?;

        assert_eq!(stream.finish()?.sorted(), expected);
    }

    Ok(())
}

#[test]
fn query_results_carry_the_atomic_values() -> Result<(), Box<dyn Error>> {
    let plan = plan(
        &[
            spec(None, &[], &[], &["count(//b)"]),
            spec(Some("//a"), &[], &[], &["string(@n)"]),
        ],
        true,
    )?;
    let mut stream = QueryStream::new(&plan, None, Vec::<QueryResult>::new());
    feed(&mut stream, XML)?;
    let mut results = stream.finish()?;
    results.sort_by_key(|(query, expression, node, _)| (*query, *expression, *node));
    let values: Vec<_> = results
        .into_iter()
        .map(|(query, _, node, outcome)| (query.0, node.index() == 0, outcome))
        .collect();

    assert_eq!(
        values,
        [
            (0, true, Ok(vec![AtomicValue::Integer(5)])),
            (1, false, Ok(vec![AtomicValue::String("1".into())])),
            (1, false, Ok(vec![AtomicValue::String("x".into())])),
        ]
    );

    Ok(())
}

#[test]
fn malformed_xml_is_a_build_error() -> Result<(), Box<dyn Error>> {
    let plan = plan(SPECS, true)?;
    for xml in ["<r>", "<r></r></r>", "<r/><r/>", "<r><p:x/></r>"] {
        let mut stream = QueryStream::new(&plan, None, Vec::<QueryResult>::new());
        let outcome =
            feed(&mut stream, xml).and_then(|()| stream.finish().map(drop).map_err(Into::into));

        assert!(outcome.is_err(), "{xml}");
    }

    Ok(())
}

/// The source of one query: patterns, lets and expressions as `XPath` text.
struct Spec {
    context: Option<&'static str>,
    excluding: &'static [&'static str],
    lets: &'static [(&'static str, &'static str)],
    expressions: &'static [&'static str],
}

const fn spec(
    context: Option<&'static str>,
    excluding: &'static [&'static str],
    lets: &'static [(&'static str, &'static str)],
    expressions: &'static [&'static str],
) -> Spec {
    Spec {
        context,
        excluding,
        lets,
        expressions,
    }
}

/// A [`Spec`] compiled, the parts the reference evaluates.
struct Compiled {
    context: Option<Pattern>,
    excluding: Vec<Pattern>,
    lets: Vec<(QName, Program)>,
    expressions: Vec<Program>,
}

impl Spec {
    fn compile(&self) -> Result<Compiled, Box<dyn Error>> {
        let ctx = self
            .lets
            .iter()
            .fold(StaticContext::new(), |ctx, (name, _)| {
                ctx.variable(QName::local(*name))
            });

        Ok(Compiled {
            context: self
                .context
                .map(|source| pattern(source, &ctx))
                .transpose()?,
            excluding: self
                .excluding
                .iter()
                .map(|source| pattern(source, &ctx))
                .collect::<Result<_, _>>()?,
            lets: self
                .lets
                .iter()
                .map(|(name, source)| Ok((QName::local(*name), program(source, &ctx)?)))
                .collect::<Result<_, Box<dyn Error>>>()?,
            expressions: self
                .expressions
                .iter()
                .map(|source| program(source, &ctx))
                .collect::<Result<_, _>>()?,
        })
    }
}

impl Compiled {
    fn query(&self) -> Query {
        let query = Query::new();
        let query = match &self.context {
            Some(context) => query.with_context(context.clone()),
            None => query,
        };
        let query = self
            .excluding
            .iter()
            .fold(query, |query, pattern| query.excluding(pattern.clone()));
        let query = self.lets.iter().fold(query, |query, (name, value)| {
            query.with_let(name.clone(), value.clone())
        });

        self.expressions.iter().fold(query, |query, expression| {
            query.with_expression(expression.clone())
        })
    }

    /// The outcome of every expression with `node` as context, lets first.
    fn outcomes(&self, node: Node<'_>) -> Vec<Outcome> {
        let mut ctx = DynamicContext::new(node);
        let mut failed = None;
        for (name, value) in &self.lets {
            match value.evaluate(&ctx) {
                Ok(value) => ctx = ctx.variable(name.clone(), value),
                Err(error) => {
                    failed = Some(error);
                    break;
                }
            }
        }

        self.expressions
            .iter()
            .map(|expression| match &failed {
                Some(error) => Err(error.code),
                None => expression
                    .evaluate(&ctx)
                    .map(|sequence| sequence.atomize())
                    .map_err(|error| error.code),
            })
            .collect()
    }
}

type Outcome = Result<Vec<AtomicValue>, &'static str>;

type Row = (usize, usize, String, Outcome);

fn plan(specs: &[Spec], accumulators: bool) -> Result<QueryPlan, Box<dyn Error>> {
    let queries = specs
        .iter()
        .map(|spec| Ok(spec.compile()?.query()))
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    Ok(if accumulators {
        QueryPlan::with_accumulators(queries)
    } else {
        QueryPlan::new(queries)
    })
}

fn pattern(source: &str, ctx: &StaticContext<'_>) -> Result<Pattern, Box<dyn Error>> {
    Ok(Pattern::compile(&Expr::parse(source)?, ctx)?)
}

fn program(source: &str, ctx: &StaticContext<'_>) -> Result<Program, Box<dyn Error>> {
    Ok(Program::compile(&Expr::parse(source)?, ctx)?)
}

fn feed<T: EventTarget>(target: &mut T, xml: &str) -> Result<(), Box<dyn Error>> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event()? {
            Event::Eof => return Ok(()),
            event => target.event(&event)?,
        }
    }
}

/// Every row of the plain evaluator on the full tree, in the order of [`Located::sorted`]. The
/// location counts the preceding siblings with the same expanded name instead of reading
/// [`Node::position`].
fn reference(specs: &[Spec], doc: &Document) -> Result<Vec<Row>, Box<dyn Error>> {
    let mut rows = Vec::new();
    for (query, spec) in specs.iter().enumerate() {
        let compiled = spec.compile()?;
        let contexts: Vec<Node<'_>> = match &compiled.context {
            None => vec![doc.root_node()],
            Some(context) => descendants(doc.root_node())
                .into_iter()
                .filter(|node| node.kind() == NodeKind::Element)
                .filter(|&node| {
                    let ctx = DynamicContext::new(node);

                    context.evaluate(&ctx) == Ok(true)
                        && compiled
                            .excluding
                            .iter()
                            .all(|excluding| excluding.evaluate(&ctx) != Ok(true))
                })
                .collect(),
        };
        for node in contexts {
            for (expression, outcome) in compiled.outcomes(node).into_iter().enumerate() {
                rows.push((query, expression, counted_path(node), outcome));
            }
        }
    }
    rows.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));

    Ok(rows)
}

fn descendants(node: Node<'_>) -> Vec<Node<'_>> {
    node.children()
        .flat_map(|child| [child].into_iter().chain(descendants(child)))
        .collect()
}

fn counted_path(node: Node<'_>) -> String {
    let mut segments: Vec<String> = successors(Some(node), |node| node.parent())
        .filter(|node| node.kind() == NodeKind::Element)
        .map(|node| {
            let name = node.qname();
            let before = node.parent().map_or(0, |parent| {
                parent
                    .children()
                    .take_while(|sibling| *sibling != node)
                    .filter(|sibling| {
                        sibling.kind() == NodeKind::Element && sibling.qname() == name
                    })
                    .count()
            });

            format!("/{}[{}]", name.map_or("", |name| &name.local), before + 1)
        })
        .collect();
    segments.reverse();

    if segments.is_empty() {
        String::from("/")
    } else {
        segments.concat()
    }
}

/// Reports the location of every candidate, built from [`Node::position`].
#[derive(Default)]
struct Located(Vec<Row>);

impl Located {
    fn sorted(mut self) -> Vec<Row> {
        self.0
            .sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));

        self.0
    }
}

impl QuerySink<ProjectedBuilder> for Located {
    type Tag = String;

    fn candidate(&mut self, _: QueryId, _: NodeId, node: NodeType<'_, ProjectedBuilder>) -> String {
        let mut segments: Vec<String> = successors(Some(node), |node| node.parent())
            .filter(|node| node.kind() == NodeKind::Element)
            .map(|node| {
                let local = node.qname().map_or("", |name| &name.local);

                format!("/{local}[{}]", node.position())
            })
            .collect();
        segments.reverse();

        if segments.is_empty() {
            String::from("/")
        } else {
            segments.concat()
        }
    }

    fn result<'n, N: XNode<'n>>(
        &mut self,
        query: QueryId,
        expression: usize,
        tag: &String,
        outcome: Detailed<'_, 'n, N>,
    ) {
        let outcome = outcome
            .into_value()
            .map(|sequence| sequence.atomize())
            .map_err(|error| error.code);
        self.0.push((query.0, expression, tag.clone(), outcome));
    }
}
