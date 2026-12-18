//! The query stream against the plain evaluator on the full tree.

use std::error::Error;

use crate::utils::{path, path_with, program};
use quick_xml::errors::{Error as QuickXmlError, IllFormedError};
use quick_xml::events::Event;
use quick_xml::Reader;
use xsd_parser_document::{
    BuildError, Document, EventTarget, Node, NodeId, ProjectedBuilder, QueryResult, QueryStream,
};
use xsd_parser_types::xml::{DateTime, DateTimeKind, OperationError};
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

/// Every query has a plan of its own, so no other one keeps the nodes it needs.
#[test]
fn a_simple_map_keeps_what_its_operands_reach() -> Result<(), Box<dyn Error>> {
    let xml = r"<r><a><b><x/><x/></b><b/><l>7</l></a><a><b><x/></b><l>8</l></a></r>";
    let document = Document::from_reader(xml.as_bytes())?;
    for specs in [
        [spec(Some("//a"), &[], &[], &["count(b ! x)"])],
        [spec(Some("//a"), &[], &[], &["string-join(b ! ../l, '-')"])],
        [spec(
            Some("//a"),
            &[],
            &[],
            &["string-join(b ! string(count(x)), '-')"],
        )],
        [spec(
            Some("//a"),
            &[],
            &[],
            &["string-join(b ! (position() || ../l), '-')"],
        )],
    ] {
        let expected = reference(&specs, &document)?;
        for accumulators in [false, true] {
            let plan = plan(&specs, accumulators)?;
            let mut stream = QueryStream::new(&plan, None, Located::default());
            feed(&mut stream, xml)?;

            assert_eq!(
                stream.finish()?.sorted(),
                expected,
                "accumulators: {accumulators}, {:?}",
                specs[0].expressions
            );
        }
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
            (0, true, Ok(vec![AtomicValue::from(5)])),
            (1, false, Ok(vec![AtomicValue::from("1".to_owned())])),
            (1, false, Ok(vec![AtomicValue::from("x".to_owned())])),
        ]
    );

    Ok(())
}

#[test]
fn the_implicit_time_zone_is_a_setting_of_the_stream() -> Result<(), Box<dyn Error>> {
    let plan = plan(
        &[spec(
            None,
            &[],
            &[],
            &["xs:dateTime('2024-03-01T10:00:00') eq xs:dateTime('2024-03-01T15:00:00Z')"],
        )],
        true,
    )?;
    let mut values = Vec::new();
    for minutes in [0, -300] {
        let mut stream =
            QueryStream::new(&plan, None, Vec::<QueryResult>::new()).implicit_timezone(minutes)?;
        feed(&mut stream, XML)?;
        let results = stream.finish()?;
        values.push(
            results
                .into_iter()
                .map(|(.., outcome)| outcome)
                .collect::<Vec<_>>(),
        );
    }

    assert_eq!(
        values,
        [
            [Ok(vec![AtomicValue::from(false)])],
            [Ok(vec![AtomicValue::from(true)])]
        ]
    );
    let stream = QueryStream::new(&plan, None, Vec::<QueryResult>::new());
    assert_eq!(
        stream.implicit_timezone(841).err(),
        Some(OperationError::InvalidTimeZone)
    );

    Ok(())
}

#[test]
fn the_current_time_is_a_setting_of_the_stream() -> Result<(), Box<dyn Error>> {
    let plan = plan(
        &[spec(
            None,
            &[],
            &[],
            &["string(current-dateTime())", "string(current-date())"],
        )],
        true,
    )?;
    let now = DateTime::parse(DateTimeKind::DateTime, "2024-03-02T02:30:00Z")?;
    let mut stream = QueryStream::new(&plan, None, Vec::<QueryResult>::new())
        .implicit_timezone(-300)?
        .current_date_time(now)?;
    feed(&mut stream, XML)?;
    let mut results = stream.finish()?;
    results.sort_by_key(|(_, expression, ..)| *expression);
    let values: Vec<_> = results.into_iter().map(|(.., outcome)| outcome).collect();

    assert_eq!(
        values,
        [
            Ok(vec![AtomicValue::from(
                "2024-03-01T21:30:00-05:00".to_owned()
            )]),
            Ok(vec![AtomicValue::from("2024-03-01-05:00".to_owned())]),
        ]
    );
    let date = DateTime::parse(DateTimeKind::Date, "2024-03-01")?;
    let stream = QueryStream::new(&plan, None, Vec::<QueryResult>::new());
    assert_eq!(
        stream.current_date_time(date).err(),
        Some(OperationError::WrongKind)
    );

    Ok(())
}

#[test]
fn malformed_xml_is_a_build_error() -> Result<(), Box<dyn Error>> {
    let plan = plan(SPECS, true)?;
    let mut errors = Vec::new();
    for xml in ["<r>", "<r></r></r>", "<r/><r/>", "<r><p:x/></r>"] {
        let mut stream = QueryStream::new(&plan, None, Vec::<QueryResult>::new());
        let outcome =
            feed(&mut stream, xml).and_then(|()| stream.finish().map(drop).map_err(Into::into));

        errors.push(outcome.err().ok_or("the input is accepted")?);
    }

    assert!(matches!(
        errors[0].downcast_ref(),
        Some(BuildError::UnclosedElements(1))
    ));
    assert!(matches!(
        errors[1].downcast_ref(),
        Some(QuickXmlError::IllFormed(IllFormedError::UnmatchedEndTag(name))) if name == "r"
    ));
    assert!(matches!(
        errors[2].downcast_ref(),
        Some(BuildError::MultipleRoots)
    ));
    assert!(matches!(
        errors[3].downcast_ref(),
        Some(BuildError::UnknownPrefix(prefix)) if prefix == "p"
    ));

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

fn feed<T>(target: &mut T, xml: &str) -> Result<(), Box<dyn Error>>
where
    T: EventTarget,
{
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
            Some(context) => doc
                .root_node()
                .descendants()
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
                rows.push((query, expression, path(node), outcome));
            }
        }
    }

    rows.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));

    Ok(rows)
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
        path_with(node, &|node| node.position() as usize)
    }

    fn result<'n, TNode: XNode<'n>>(
        &mut self,
        query: QueryId,
        expression: usize,
        tag: &String,
        outcome: Detailed<'_, 'n, TNode>,
    ) {
        let outcome = outcome
            .into_value()
            .map(|sequence| sequence.atomize())
            .map_err(|error| error.code);
        self.0.push((query.0, expression, tag.clone(), outcome));
    }
}
