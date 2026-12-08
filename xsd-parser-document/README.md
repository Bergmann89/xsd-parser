# xsd-parser-document

XML documents for the `XPath` evaluator of `xsd-parser`.

A `Document` is an arena of nodes in document order whose `Node`s implement the node trait `XNode` of `xsd-parser-xpath`, so compiled programs run on it directly. Documents are built with the neutral `DocumentBuilder` (start, text and end calls) or, with the `quick-xml` feature (default), from a reader with `Document::from_reader`.

## Streaming

A `QueryStream` evaluates the queries of a `QueryPlan` on an event stream. It builds a tree of only the nodes the queries need with a `ProjectedBuilder` and drops them again when nothing needs them anymore. Both builders and the stream take their input through `EventTarget` (feature `quick-xml`).

The evaluator tells the builder what to do with every element: `Need::Drop` skips it, `Need::Keep` adds it to the tree, with its subtree if a query reads below it, or with only its own text until its first child element starts (`Content::OwnText`). A node stays in the arena until no pending query context or result needs it, so the peak stays small while the document streams by.

```rust
# #[cfg(feature = "quick-xml")]
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use quick_xml::events::Event;
use quick_xml::Reader;
use xsd_parser_document::{EventTarget, QueryResult, QueryStream};
use xsd_parser_xpath::stream::{Pattern, Query, QueryPlan};
use xsd_parser_xpath::{AtomicValue, Expr, Program, StaticContext};

let ctx = StaticContext::new();
let invoice = Pattern::compile(&Expr::parse("//invoice")?, &ctx)?;
let count = Program::compile(&Expr::parse("count(line)")?, &ctx)?;
let plan = QueryPlan::with_accumulators(vec![
    Query::new().with_context(invoice).with_expression(count),
]);

let mut reader = Reader::from_str(r#"<doc><invoice><line/><line/></invoice></doc>"#);
let mut stream = QueryStream::new(&plan, None, Vec::<QueryResult>::new());
loop {
    match reader.read_event()? {
        Event::Eof => break,
        event => stream.event(&event)?,
    }
}

let results = stream.finish()?;
let values: Vec<_> = results.into_iter().map(|(_, _, _, outcome)| outcome).collect();
assert_eq!(values, [Ok(vec![AtomicValue::Integer(2)])]);
# Ok(())
# }
# #[cfg(not(feature = "quick-xml"))]
# fn main() {}
```

## Example

```rust
use xsd_parser_document::DocumentBuilder;
use xsd_parser_xpath::{DynamicContext, Expr, Program, StaticContext};

let mut builder = DocumentBuilder::new();
builder.start_element("invoice", &[("total", "10.50")])?;
builder.end_element()?;
let doc = builder.finish()?;

let expr = Expr::parse("xs:decimal(/invoice/@total) > 10")?;
let program = Program::compile(&expr, &StaticContext::new())?;
let result = program.evaluate(&DynamicContext::new(doc.root_node()))?;
assert!(result.effective_boolean_value()?);
# Ok::<(), Box<dyn std::error::Error>>(())
```
