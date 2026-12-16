//! Streams a small invoice through two queries with a `QueryStream` and prints the results.
//!
//! The example shows the standalone API of `xsd-parser-document`: quick-xml events go in, the
//! stream builds only the nodes the queries need, evaluates the queries while the document passes
//! by and hands the results to a sink. The goal is the round trip from XML text to values in one
//! screen. It exists because this is the entry point for input that is too big to load as a
//! tree, and it needs no node bookkeeping of your own.
//!
//! `QueryPlan::new` keeps every node a query reads until the query is evaluated.
//! `QueryPlan::with_accumulators` additionally folds aggregates such as `count` and `sum` on the
//! fly, so the lines of an invoice are never kept; the example uses it and prints the peak number
//! of nodes alive at once.
//!
//! Alternatives: `Program::evaluate` on a parsed tree (`roxmltree` or `Document::from_reader`)
//! when the whole document fits in memory, an own `NodeStore` of `xsd-parser-xpath` for another
//! node source, and `RuleStream` of `xsd-parser-runtime` for Schematron-style rules.

use std::error::Error;

use quick_xml::{events::Event, Reader};
use xsd_parser_document::{EventTarget, QueryResult, QueryStream};
use xsd_parser_xpath::{
    stream::{Pattern, Query, QueryPlan},
    Expr, Program, StaticContext,
};

fn main() -> Result<(), Box<dyn Error>> {
    let ctx = StaticContext::new();

    // The first query has no context pattern and runs once at the document node, the second one
    // runs for every `invoice` element.
    let plan = QueryPlan::with_accumulators(vec![
        Query::new().with_expression(compile("sum(//line/@amount)", &ctx)?),
        Query::new()
            .with_context(Pattern::compile(&Expr::parse("//invoice")?, &ctx)?)
            .with_expression(compile("count(line)", &ctx)?)
            .with_expression(compile("sum(line/@amount) = xs:decimal(@total)", &ctx)?),
    ]);

    // Feed the quick-xml events one by one; `QueryResult` is the ready-made result row.
    let mut reader = Reader::from_str(XML);
    let mut stream = QueryStream::new(&plan, None, Vec::<QueryResult>::new());
    loop {
        match reader.read_event()? {
            Event::Eof => break,
            event => stream.event(&event)?,
        }
    }

    let peak = stream.peak_nodes();
    // `finish` closes the document and returns the sink with every result collected.
    for (query, expression, node, outcome) in stream.finish()? {
        println!(
            "query {} expression {expression} at node {}: {outcome:?}",
            query.0,
            node.index()
        );
    }

    println!("peak nodes: {peak}");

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
