//! Schematron schemas for the tests: hand-written cases are rendered as `.sch` text from rule
//! specs and loaded like any other file, the corpus is loaded from disk.

use std::error::Error;
use std::fmt::Write;
use std::path::Path;

use xsd_parser::models::meta::SchematronMeta;
use xsd_parser::{Interpreter, Parser};
use xsd_parser_types::xpath::stream::{Pattern, Query, QueryId, QueryPlan};
use xsd_parser_types::xpath::{Expr, FunctionSignatures, Program, QName, StaticContext};

/// The `rsm` namespace of the Factur-X files.
pub(crate) const RSM: &str = "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100";

/// The `ram` namespace of the Factur-X files.
pub(crate) const RAM: &str =
    "urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100";

/// A `rule` with its `context`, `let`s and the tests of its `assert`s.
#[derive(Debug)]
pub(crate) struct SchRule {
    /// The `context` attribute.
    context: String,
    /// `(name, value)` of every `let`.
    lets: Vec<(String, String)>,
    /// The `test` attribute of every `assert`.
    tests: Vec<String>,
}

impl SchRule {
    /// A rule from its context, `(name, value)` lets and tests.
    pub(crate) fn new(context: &str, lets: &[(&str, &str)], tests: &[&str]) -> Self {
        Self {
            context: context.to_owned(),
            lets: lets
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect(),
            tests: tests.iter().map(|&test| test.to_owned()).collect(),
        }
    }

    /// For every test of the rule, whether the accumulators compute parts of it while the events
    /// pass by. The `rsm` and `ram` namespaces and the lets are declared.
    pub(crate) fn streamed(
        &self,
        functions: &dyn FunctionSignatures,
    ) -> Result<Vec<bool>, Box<dyn Error>> {
        let base = StaticContext::new()
            .namespace("rsm", RSM)
            .namespace("ram", RAM)
            .resolver(functions);
        let ctx = self
            .lets
            .iter()
            .fold(base, |ctx, (name, _)| ctx.variable(QName::local(name)));
        let compile = |source: &str| -> Result<Program, Box<dyn Error>> {
            Ok(Program::compile(&Expr::parse(source)?, &ctx)?)
        };

        let mut query =
            Query::new().with_context(Pattern::compile(&Expr::parse(&self.context)?, &ctx)?);
        for (name, value) in &self.lets {
            query = query.with_let(QName::local(name), compile(value)?);
        }
        for test in &self.tests {
            query = query.with_expression(compile(test)?);
        }
        let plan = QueryPlan::with_accumulators(vec![query]);

        (0..self.tests.len())
            .map(|test| {
                plan.is_streamed(QueryId(0), test)
                    .ok_or("unknown test".into())
            })
            .collect()
    }

    /// The `rule` element.
    fn render(&self) -> String {
        let mut text = format!(r#"<rule context="{}">"#, escape(&self.context));
        for (name, value) in &self.lets {
            let _ = write!(
                text,
                r#"<let name="{}" value="{}"/>"#,
                escape(name),
                escape(value)
            );
        }
        for test in &self.tests {
            let _ = write!(text, r#"<assert test="{}"/>"#, escape(test));
        }
        text.push_str("</rule>");

        text
    }
}

/// The schema with one `pattern` per group, `rsm` and `ram` declared as namespaces.
pub(crate) fn schema<I>(groups: I) -> SchematronMeta
where
    I: IntoIterator<Item = Vec<SchRule>>,
{
    let mut text = format!(
        r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron" queryBinding="xslt2"><ns prefix="rsm" uri="{RSM}"/><ns prefix="ram" uri="{RAM}"/>"#
    );
    for group in groups {
        text.push_str("<pattern>");
        for rule in &group {
            text.push_str(&rule.render());
        }
        text.push_str("</pattern>");
    }
    text.push_str("</schema>");

    parse(&text).unwrap()
}

/// Loads the Schematron `text`.
pub(crate) fn parse(text: &str) -> Result<SchematronMeta, Box<dyn Error>> {
    first_meta(Parser::new().add_schematron_from_str(text)?)
}

/// Loads the Schematron file at `path`.
pub(crate) fn load_schematron(path: &Path) -> Result<SchematronMeta, Box<dyn Error>> {
    first_meta(
        Parser::new()
            .with_default_resolver()
            .add_schematron_from_file(path)?,
    )
}

/// The only Schematron schema of the parser, resolved by the interpreter.
pub(crate) fn first_meta<T>(parser: Parser<T>) -> Result<SchematronMeta, Box<dyn Error>> {
    let schemas = parser.finish();
    let (types, _) = Interpreter::new(&schemas).finish()?;

    Ok(types
        .schematrons
        .into_values()
        .next()
        .ok_or("no Schematron schema")?)
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
