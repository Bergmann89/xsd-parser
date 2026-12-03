//! Streams a small invoice through `Hybrid` rules and prints the outcome of every test.
//!
//! The rule applies to every `invoice` element: the sum of its line amounts must equal the
//! stated total, and it must have at least one line.

use std::error::Error;

use quick_xml::events::Event;
use quick_xml::Reader;
use xsd_parser_types::quick_xml::validator::{
    Hybrid, Rule, RuleGroup, RuleResult, RuleSet, RuleStream,
};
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
    let rule = Rule::new(Pattern::compile(&Expr::parse("//invoice")?, &ctx)?)
        .with_test(compile("sum(line/@amount) = xs:decimal(@total)")?)
        .with_test(compile("count(line) > 0")?);
    let rules = RuleSet::<Hybrid>::with_strategy(vec![RuleGroup::new(vec![rule])]);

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
