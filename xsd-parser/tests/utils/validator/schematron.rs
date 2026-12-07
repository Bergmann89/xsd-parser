//! A throwaway reader for the Schematron subset of the Factur-X files.
//!
//! `pattern` is a rule group, `rule` a context with its `let`s, and every `assert` and `report`
//! test is a test of the rule in document order. Everything else is ignored.

use std::error::Error;
use std::fs::read_to_string;
use std::path::Path;

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use xsd_parser_types::quick_xml::validator::{Rule, RuleGroup, RuleSet};
use xsd_parser_xpath::stream::{Pattern, Query, QueryId, QueryPlan};
use xsd_parser_xpath::{Expr, FunctionSignatures, Program, QName, StaticContext};

/// The `rsm` namespace of the Factur-X files.
pub(crate) const RSM: &str = "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100";

/// The `ram` namespace of the Factur-X files.
pub(crate) const RAM: &str =
    "urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100";

/// The rules of one `.sch` file.
#[derive(Debug)]
pub(crate) struct Schema {
    /// The `pattern`s in document order.
    pub(crate) groups: Vec<SchGroup>,
    /// `(prefix, uri)` of every `ns`.
    pub(crate) namespaces: Vec<(String, String)>,
}

/// A `pattern`.
#[derive(Debug)]
pub(crate) struct SchGroup {
    /// The `rule`s of the pattern in document order.
    pub(crate) rules: Vec<SchRule>,
}

/// A `rule`.
#[derive(Debug)]
pub(crate) struct SchRule {
    /// The `context` attribute.
    pub(crate) context: String,
    /// `(name, value)` of every `let`.
    pub(crate) lets: Vec<(String, String)>,
    /// The `test` attribute of every `assert` and `report`.
    pub(crate) tests: Vec<String>,
}

impl Schema {
    /// A schema of the given groups with the `rsm` and `ram` namespaces declared.
    pub(crate) fn new(groups: Vec<Vec<SchRule>>) -> Self {
        Self {
            groups: groups.into_iter().map(|rules| SchGroup { rules }).collect(),
            namespaces: vec![
                ("rsm".to_owned(), RSM.to_owned()),
                ("ram".to_owned(), RAM.to_owned()),
            ],
        }
    }

    /// Reads the file at `path`.
    pub(crate) fn read(path: &Path) -> Result<Self, Box<dyn Error>> {
        let text = read_to_string(path)?;
        let mut reader = Reader::from_str(&text);
        let mut schema = Schema {
            groups: Vec::new(),
            namespaces: Vec::new(),
        };
        loop {
            let event = reader.read_event()?;
            let (Event::Start(start) | Event::Empty(start)) = &event else {
                if event == Event::Eof {
                    break;
                }
                continue;
            };
            match start.local_name().into_inner() {
                "ns" => schema
                    .namespaces
                    .push((attribute(start, "prefix")?, attribute(start, "uri")?)),
                "pattern" => schema.groups.push(SchGroup { rules: Vec::new() }),
                "rule" => {
                    let group = schema
                        .groups
                        .last_mut()
                        .ok_or("rule outside of a pattern")?;
                    group.rules.push(SchRule {
                        context: attribute(start, "context")?,
                        lets: Vec::new(),
                        tests: Vec::new(),
                    });
                }
                "let" => {
                    let rule = schema.last_rule()?;
                    rule.lets
                        .push((attribute(start, "name")?, attribute(start, "value")?));
                }
                "assert" | "report" => {
                    let rule = schema.last_rule()?;
                    rule.tests.push(attribute(start, "test")?);
                }
                _ => {}
            }
        }

        Ok(schema)
    }

    /// Compiles the rules, one rule group per `pattern`, declaring the host `functions` of the
    /// tests. With `accumulators` the set computes the streamable parts of the tests while the
    /// events pass by.
    pub(crate) fn rule_set(
        &self,
        functions: &dyn FunctionSignatures,
        accumulators: bool,
    ) -> Result<RuleSet, Box<dyn Error>> {
        let base = self.context(functions);
        let mut groups = Vec::new();
        for group in &self.groups {
            let mut rules = Vec::new();
            for rule in &group.rules {
                let ctx = rule.declare_lets(&base);
                let mut compiled = Rule::new(Pattern::compile(&Expr::parse(&rule.context)?, &ctx)?);
                for (name, value) in rule.compile_lets(&ctx)? {
                    compiled = compiled.with_let(name, value);
                }
                for test in rule.compile_tests(&ctx)? {
                    compiled = compiled.with_test(test);
                }
                rules.push(compiled);
            }
            groups.push(RuleGroup::new(rules));
        }

        Ok(if accumulators {
            RuleSet::with_accumulators(groups)
        } else {
            RuleSet::new(groups)
        })
    }

    /// For every test of rule `rule` of group `group`, whether the accumulators compute parts of
    /// it while the events pass by.
    pub(crate) fn streamed(
        &self,
        functions: &dyn FunctionSignatures,
        group: usize,
        rule: usize,
    ) -> Result<Vec<bool>, Box<dyn Error>> {
        let rule = self
            .groups
            .get(group)
            .and_then(|group| group.rules.get(rule))
            .ok_or("unknown rule")?;
        let ctx = rule.declare_lets(&self.context(functions));
        let query =
            Query::new().with_context(Pattern::compile(&Expr::parse(&rule.context)?, &ctx)?);
        let query = rule
            .compile_lets(&ctx)?
            .into_iter()
            .fold(query, |query, (name, value)| query.with_let(name, value));
        let tests = rule.compile_tests(&ctx)?;
        let query = tests.iter().cloned().fold(query, Query::with_expression);
        let plan = QueryPlan::with_accumulators(vec![query]);

        (0..tests.len())
            .map(|test| {
                plan.is_streamed(QueryId(0), test)
                    .ok_or("unknown test".into())
            })
            .collect()
    }

    fn context<'a>(&self, functions: &'a dyn FunctionSignatures) -> StaticContext<'a> {
        self.namespaces.iter().fold(
            StaticContext::new().resolver(functions),
            |ctx, (prefix, uri)| ctx.namespace(prefix, uri),
        )
    }

    fn last_rule(&mut self) -> Result<&mut SchRule, Box<dyn Error>> {
        Ok(self
            .groups
            .last_mut()
            .and_then(|group| group.rules.last_mut())
            .ok_or("let or test outside of a rule")?)
    }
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

    /// `base` with the lets of the rule declared as variables.
    pub(crate) fn declare_lets<'a>(&self, base: &StaticContext<'a>) -> StaticContext<'a> {
        self.lets.iter().fold(base.clone(), |ctx, (name, _)| {
            ctx.variable(QName::local(name))
        })
    }

    /// Compiles the lets, the lets of `ctx` must be declared.
    fn compile_lets(
        &self,
        ctx: &StaticContext<'_>,
    ) -> Result<Vec<(QName, Program)>, Box<dyn Error>> {
        self.lets
            .iter()
            .map(|(name, value)| Ok((QName::local(name), compile(value, ctx)?)))
            .collect()
    }

    /// Compiles the tests, the lets of `ctx` must be declared.
    fn compile_tests(&self, ctx: &StaticContext<'_>) -> Result<Vec<Program>, Box<dyn Error>> {
        self.tests.iter().map(|test| compile(test, ctx)).collect()
    }
}

/// Compiles `source` in `ctx`.
fn compile(source: &str, ctx: &StaticContext<'_>) -> Result<Program, Box<dyn Error>> {
    Ok(Program::compile(&Expr::parse(source)?, ctx)?)
}

/// The unescaped value of the attribute `name`.
fn attribute(start: &BytesStart<'_>, name: &str) -> Result<String, Box<dyn Error>> {
    let attribute = start
        .try_get_attribute(name)?
        .ok_or_else(|| format!("missing attribute {name}"))?;

    Ok(attribute
        .normalized_value(XmlVersion::Implicit1_0)?
        .into_owned())
}
