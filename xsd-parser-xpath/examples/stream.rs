//! Runs two queries over a small invoice in one pass with a `QueryPlan` and the roxmltree store.
//!
//! The example shows the plain streaming API of `xsd-parser-xpath`: you describe what to compute
//! as `Query` values (an optional context pattern plus expressions), bundle them in a `QueryPlan`
//! and one walk over the document reports every result to a `QuerySink`. The goal is the whole
//! round trip - plan, store, sink - without any XML event handling. It exists as the smallest
//! runnable entry point to the API, so the printed output can be read next to the code.
//!
//! `QueryPlan::new` keeps the nodes a query needs and evaluates on them. `with_accumulators`
//! also folds aggregates such as `count` and `sum` while the document passes by, so the nodes
//! they read never have to be kept; the example uses it and prints per expression whether it was
//! streamed. A full tree like this one keeps every node anyway, the saving only shows once the
//! nodes come from an event stream.
//!
//! Alternatives: for a single expression on a tree in memory, `Program::evaluate` with a
//! `DynamicContext` needs no plan. To feed quick-xml events and keep only the needed nodes, use
//! `QueryStream` of `xsd-parser-document`; `RuleStream` of `xsd-parser-runtime` builds Schematron
//! rules on top of that.

use std::error::Error;

use roxmltree::Document;
use xsd_parser_xpath::{
    stream::{
        evaluate_rox, NodeType, Outcome, Pattern, Query, QueryId, QueryPlan, QuerySink, RoxStore,
    },
    AtomicValue, EvalError, Expr, Program, RoxNode, StaticContext, XNode,
};

/// Prints every result with the element it belongs to.
///
/// The tag a sink returns from `candidate` is handed back with each result of that candidate, so
/// the element handle is all it has to remember here.
struct Print;

impl<'d, 'i: 'd> QuerySink<RoxStore<'d, 'i>> for Print {
    type Tag = RoxNode<'d, 'i>;

    fn candidate(
        &mut self,
        _: QueryId,
        handle: RoxNode<'d, 'i>,
        _: NodeType<'_, RoxStore<'d, 'i>>,
    ) -> Self::Tag {
        handle
    }

    fn result<'n, TNode>(
        &mut self,
        query: QueryId,
        expression: usize,
        tag: &Self::Tag,
        outcome: Outcome<'_, 'n, TNode>,
    ) where
        TNode: XNode<'n>,
    {
        let values: Result<Vec<AtomicValue>, EvalError> =
            outcome.into_value().map(|sequence| sequence.atomize());

        println!(
            "query {} expression {expression} at {:?}: {values:?}",
            query.0,
            tag.node().tag_name().name()
        );
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let ctx = StaticContext::new();

    // No context pattern: the first query runs once, at the document node.
    // The second one runs for every `invoice` element.
    let plan = QueryPlan::with_accumulators(vec![
        Query::new().with_expression(compile("sum(//line/@amount)", &ctx)?),
        Query::new()
            .with_context(Pattern::compile(&Expr::parse("//invoice")?, &ctx)?)
            .with_expression(compile("count(line)", &ctx)?)
            .with_expression(compile("sum(line/@amount) = xs:decimal(@total)", &ctx)?),
    ]);

    // `Some(true)`: the expression is computed while the document streams by.
    for (query, expressions) in [(0, 1), (1, 2)] {
        for expression in 0..expressions {
            println!(
                "query {query} expression {expression} streamed: {:?}",
                plan.is_streamed(QueryId(query), expression)
            );
        }
    }

    let document = Document::parse(XML)?;
    // The store hands out the nodes of the full tree and has nothing to pin.
    let mut store = RoxStore::new(&document);
    // One walk over the document, results go to the sink in document order.
    evaluate_rox(
        &plan,
        RoxNode::root(&document),
        &mut store,
        &mut Print,
        None,
    );

    Ok(())
}

fn compile(source: &str, ctx: &StaticContext<'_>) -> Result<Program, Box<dyn Error>> {
    Ok(Program::compile(&Expr::parse(source)?, ctx)?)
}

const XML: &str = r#"<doc>
  <invoice total="30"><line amount="10"/><line amount="20"/></invoice>
  <invoice total="5"><line amount="1"/></invoice>
  <invoice total="0"/>
</doc>"#;
