//! Streams a small invoice through a rule set and prints the outcome of every test.
//!
//! The example shows `RuleStream` of `xsd-parser-types`, the rule validator on top of the query
//! stream. A `Rule` is a `Query` of `xsd-parser-xpath` with a mandatory context pattern and
//! boolean tests, a `RuleGroup` runs only the first of its rules whose context matches an element
//! (each rule excludes the contexts of the earlier ones), and a `RuleSet` plans all rules into one
//! `QueryPlan`. For every match the stream reports the rule, the test, the location of the
//! element and whether the test passed. The goal is to validate a document against rules in one
//! pass without a Schematron file. It exists to show the rule layer on its own, below the
//! Schematron loader.
//!
//! The rule applies to every `invoice` element: the sum of its line amounts must equal the
//! stated total, and it must have at least one line. `RuleSet::new` keeps the nodes each test
//! reads; `RuleSet::with_accumulators`, used here, folds aggregates such as `sum` and `count`
//! while the document streams by, so the lines are never kept.
//!
//! Alternatives: `QueryStream` of `xsd-parser-document` gives raw values per query without rule
//! ids, locations and boolean results, and `Program::evaluate` runs one expression on a tree
//! that is already in memory.

use std::error::Error;

use quick_xml::events::Event;
use quick_xml::Reader;
use xsd_parser_types::quick_xml::validator::{Rule, RuleGroup, RuleResult, RuleSet, RuleStream};
use xsd_parser_types::xpath::stream::Pattern;
use xsd_parser_types::xpath::{Expr, Program, StaticContext};

const XML: &str = r#"<doc>
  <invoice total="30"><line amount="10"/><line amount="20"/></invoice>
  <invoice total="5"><line amount="1"/></invoice>
  <invoice total="0"/>
</doc>"#;

fn main() -> Result<(), Box<dyn Error>> {
    let ctx = StaticContext::new();
    let compile = |source: &str| -> Result<Program, Box<dyn Error>> {
        Ok(Program::compile(&Expr::parse(source)?, &ctx)?)
    };

    // One group with one rule; the tests run for every element the pattern matches.
    let rule = Rule::new(Pattern::compile(&Expr::parse("//invoice")?, &ctx)?)
        .with_test(compile("sum(line/@amount) = xs:decimal(@total)")?)
        .with_test(compile("count(line) > 0")?);
    let rules = RuleSet::with_accumulators(vec![RuleGroup::new(vec![rule])]);

    // Feed the quick-xml events one by one; `RuleResult` is the ready-made result row.
    let mut reader = Reader::from_str(XML);
    let mut stream = RuleStream::new(&rules, None, Vec::<RuleResult>::new());
    loop {
        match reader.read_event()? {
            Event::Eof => break,
            event => stream.event(&event)?,
        }
    }

    for (_, test, location, outcome) in stream.finish()? {
        println!("{location} test {test}: {outcome:?}");
    }

    Ok(())
}
