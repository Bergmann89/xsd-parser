//! The reference: the rules evaluated on the full tree of the document.
//!
//! It shares nothing with the stream but the `XPath` compiler and evaluator: the tree is the
//! `roxmltree` document behind [`RoxNode`], not the arena of the stream. Comments are removed from
//! the input first, since the stream drops them and merges the text around them. A context is run
//! as a path from the root, so a rule matches the elements that path selects.

use std::collections::BTreeSet;
use std::error::Error;

use roxmltree::Document;
use xsd_parser::models::schema::sch::{PatternContent, RuleContent, Schema, SchemaContent};
use xsd_parser_types::quick_xml::validator::{RuleId, RuleResult};
use xsd_parser_xpath::{
    DynamicContext, EvalError, Expr, NodeKind, Program, QName, RoxNode, StaticContext, XNode,
};

use super::super::OracleResolver;

/// Runs every group of `schema` on `xml`; the first rule of a group whose context selects an
/// element is the one that applies. A dynamic error in a context fails the run.
pub(crate) fn run(
    schema: &Schema,
    xml: &str,
    resolver: &OracleResolver,
) -> Result<Vec<RuleResult>, Box<dyn Error>> {
    let xml = without_comments(xml);
    let document = Document::parse(&xml)?;
    let root = RoxNode::root(&document);
    let base =
        schema
            .content
            .iter()
            .fold(
                StaticContext::new().resolver(resolver),
                |ctx, content| match content {
                    SchemaContent::Ns(ns) => ctx.namespace(&ns.prefix, &ns.uri),
                    _ => ctx,
                },
            );
    let mut elements = Vec::new();
    collect_elements(root, &mut elements);

    let mut results = Vec::new();
    for (group, rules) in groups(schema).iter().enumerate() {
        let mut selected = Vec::new();
        for rule in rules {
            let source = if rule.context.starts_with('/') {
                rule.context.to_owned()
            } else {
                format!("//{}", rule.context)
            };
            let ctx = rule.declare_lets(&base);
            let program = Program::compile(&Expr::parse(&source)?, &ctx)?;
            let dynamic = DynamicContext::new(root).resolver(resolver);
            let nodes: BTreeSet<_> = program.evaluate(&dynamic)?.nodes().collect();
            selected.push(nodes);
        }

        for &element in &elements {
            let Some(index) = selected.iter().position(|nodes| nodes.contains(&element)) else {
                continue;
            };
            let Some(rule) = rules.get(index) else {
                continue;
            };
            let id = RuleId { group, rule: index };
            let location = location(element)?;
            let ctx = rule.declare_lets(&base);
            for (test, outcome) in evaluate(element, rule, &ctx, resolver)?
                .into_iter()
                .enumerate()
            {
                results.push((id, test, location.clone(), outcome));
            }
        }
    }

    Ok(results)
}

/// The outcome of every test of `rule` with `element` as context.
fn evaluate<'a>(
    element: RoxNode<'a, 'a>,
    rule: &OracleRule<'_>,
    ctx: &StaticContext<'_>,
    resolver: &'a OracleResolver,
) -> Result<Vec<Result<bool, EvalError>>, Box<dyn Error>> {
    let compile = |source: &str| -> Result<Program, Box<dyn Error>> {
        Ok(Program::compile(&Expr::parse(source)?, ctx)?)
    };
    let mut dynamic = DynamicContext::new(element).resolver(resolver);
    let mut let_error = None;
    for &(name, value) in &rule.lets {
        match compile(value)?.evaluate(&dynamic) {
            Ok(value) => dynamic = dynamic.variable(QName::local(name), value),
            Err(error) => {
                let_error = Some(error);
                break;
            }
        }
    }

    rule.tests
        .iter()
        .map(|&test| {
            Ok(match &let_error {
                Some(error) => Err(error.clone()),
                None => compile(test)?
                    .evaluate(&dynamic)
                    .and_then(|value| value.effective_boolean_value()),
            })
        })
        .collect()
}

/// A rule as the oracle reads it: straight from the content of the schema, not through the
/// conversion into a rule set.
struct OracleRule<'a> {
    context: &'a str,
    lets: Vec<(&'a str, &'a str)>,
    tests: Vec<&'a str>,
}

impl OracleRule<'_> {
    /// `base` with the lets of the rule declared as variables.
    fn declare_lets<'a>(&self, base: &StaticContext<'a>) -> StaticContext<'a> {
        self.lets.iter().fold(base.clone(), |ctx, (name, _)| {
            ctx.variable(QName::local(*name))
        })
    }
}

/// The rules of every pattern of `schema`, in document order; lets and tests of the same rule
/// keep their order.
fn groups(schema: &Schema) -> Vec<Vec<OracleRule<'_>>> {
    let patterns = schema.content.iter().filter_map(|content| match content {
        SchemaContent::Pattern(pattern) => Some(pattern),
        _ => None,
    });

    patterns
        .map(|pattern| {
            let rules = pattern.content.iter().filter_map(|content| match content {
                PatternContent::Rule(rule) => Some(rule),
                _ => None,
            });

            rules
                .map(|rule| {
                    let mut oracle = OracleRule {
                        context: rule.context.as_deref().unwrap_or_default(),
                        lets: Vec::new(),
                        tests: Vec::new(),
                    };
                    for content in &rule.content {
                        match content {
                            RuleContent::Let(item) => oracle
                                .lets
                                .push((&item.name, item.value.as_deref().unwrap_or_default())),
                            RuleContent::Assert(assert) => oracle.tests.push(&assert.test),
                            RuleContent::Report(report) => oracle.tests.push(&report.test),
                            _ => {}
                        }
                    }

                    oracle
                })
                .collect()
        })
        .collect()
}

fn collect_elements<'a>(node: RoxNode<'a, 'a>, elements: &mut Vec<RoxNode<'a, 'a>>) {
    for child in node.children() {
        if child.kind() == NodeKind::Element {
            elements.push(child);
            collect_elements(child, elements);
        }
    }
}

/// `/prefix:name[n]/...` with `n` counted over the preceding siblings of the same name.
fn location(element: RoxNode<'_, '_>) -> Result<String, Box<dyn Error>> {
    let mut steps = Vec::new();
    let mut current = Some(element);
    while let Some(node) = current.filter(|node| node.kind() == NodeKind::Element) {
        let name = node.name().ok_or("element without a name")?;
        let parent = node.parent().ok_or("element without a parent")?;
        let position = parent
            .children()
            .filter(|sibling| sibling.kind() == NodeKind::Element && sibling.name() == Some(name))
            .position(|sibling| sibling == node)
            .ok_or("element is not a child of its parent")?;
        let qualified = match node.prefix() {
            Some(prefix) => format!("{prefix}:{}", name.local),
            None => name.local.to_owned(),
        };
        steps.push(format!("/{qualified}[{}]", position + 1));
        current = Some(parent);
    }
    steps.reverse();

    Ok(steps.concat())
}

/// `xml` without its comments.
fn without_comments(xml: &str) -> String {
    let mut rest = xml;
    let mut text = String::new();
    while let Some((before, comment)) = rest.split_once("<!--") {
        text.push_str(before);
        rest = comment.split_once("-->").map_or("", |(_, after)| after);
    }
    text.push_str(rest);

    text
}
