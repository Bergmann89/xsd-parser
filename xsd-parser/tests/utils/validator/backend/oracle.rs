//! The reference: the rules evaluated on the full tree of the document.
//!
//! It shares nothing with the stream but the `XPath` compiler and evaluator: the tree is the
//! `roxmltree` document behind [`RoxNode`], not the arena of the stream. Comments are removed from
//! the input first, since the stream drops them and merges the text around them. A context is run
//! as a path from the root, so a rule matches the elements that path selects. The global `let`s are
//! evaluated at the root before the rules, each as soon as the ones it reads are.

use std::collections::BTreeSet;
use std::error::Error;

use roxmltree::Document;
use xsd_parser::models::meta::{FunctionMeta, PatternMeta, PhaseMeta, SchematronMeta};
use xsd_parser_runtime::quick_xml::validator::{RuleId, RuleResult};
use xsd_parser_xpath::{
    DynamicContext, EvalError, FunctionLibrary, NodeKind, Program, QName, RoxNode, Sequence,
    StaticContext, XNode,
};

use super::super::{program, OracleResolver};

/// Runs every group of `meta` on `xml`; the first rule of a group whose context selects an
/// element is the one that applies. A dynamic error in a context fails the run.
pub(crate) fn run(
    meta: &SchematronMeta,
    xml: &str,
    resolver: &OracleResolver,
) -> Result<Vec<RuleResult>, Box<dyn Error>> {
    let xml = without_comments(xml);
    let document = Document::parse(&xml)?;
    let root = RoxNode::root(&document);
    let lets = global_lets(meta);
    let base = meta
        .namespaces
        .iter()
        .fold(StaticContext::new().resolver(resolver), |ctx, ns| {
            ctx.namespace(&ns.prefix, &ns.uri)
        });
    let base = lets
        .iter()
        .fold(base, |ctx, (name, _)| ctx.variable(QName::local(*name)));
    let library = FunctionLibrary::compile(
        meta.functions
            .iter()
            .map(FunctionMeta::definition)
            .collect(),
        &base,
    )?;
    let base = base.library(library);
    let globals = Globals::evaluate(&lets, &base, root, resolver)?;
    let oracle = Oracle {
        base,
        globals,
        resolver,
    };
    let mut elements = Vec::new();
    collect_elements(root, &mut elements);

    let mut results = Vec::new();
    for (group, rules) in groups(meta).iter().enumerate() {
        let selected = rules
            .iter()
            .map(|rule| Ok((rule, oracle.select(rule, root)?)))
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

        for &element in &elements {
            let Some((index, (rule, _))) = selected
                .iter()
                .enumerate()
                .find(|(_, (_, nodes))| nodes.contains(&element))
            else {
                continue;
            };

            let id = RuleId { group, rule: index };
            let location = location(element)?;
            for (test, outcome) in oracle.evaluate(rule, element)?.into_iter().enumerate() {
                results.push((id, test, location.clone(), outcome));
            }
        }
    }

    Ok(results)
}

/// What every rule is evaluated with: the names and namespaces of the schema, the values of the
/// global `let`s and the host functions.
struct Oracle<'a> {
    base: StaticContext<'a>,
    globals: Globals<'a>,
    resolver: &'a OracleResolver,
}

impl<'a> Oracle<'a> {
    /// The elements the context of `rule` selects below `root`, none if it reads a failed global.
    fn select(
        &self,
        rule: &OracleRule<'_>,
        root: RoxNode<'a, 'a>,
    ) -> Result<BTreeSet<RoxNode<'a, 'a>>, Box<dyn Error>> {
        let source = if rule.context.starts_with(['/', '(']) {
            rule.context.to_owned()
        } else if rule.context.contains('|') {
            format!("//({})", rule.context)
        } else {
            format!("//{}", rule.context)
        };

        let program = program(&source, &rule.declare_lets(&self.base))?;
        if self.globals.failure(&program).is_some() {
            return Ok(BTreeSet::new());
        }

        let dynamic = self
            .globals
            .bind(DynamicContext::new(root).resolver(self.resolver));

        Ok(program.evaluate(&dynamic)?.nodes().collect())
    }

    /// The outcome of every test of `rule` with `element` as context.
    fn evaluate(
        &self,
        rule: &OracleRule<'_>,
        element: RoxNode<'a, 'a>,
    ) -> Result<Vec<Result<bool, EvalError>>, Box<dyn Error>> {
        let ctx = rule.declare_lets(&self.base);
        let mut dynamic = self
            .globals
            .bind(DynamicContext::new(element).resolver(self.resolver));
        let mut let_error = None;
        for &(name, value) in &rule.lets {
            let value = program(value, &ctx)?;
            match self.globals.run(&value, &dynamic) {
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
                    None => self
                        .globals
                        .run(&program(test, &ctx)?, &dynamic)
                        .and_then(|value| value.effective_boolean_value()),
                })
            })
            .collect()
    }
}

/// The values of the global `let`s at the root, a failed one as its error.
struct Globals<'a>(Vec<(QName, Result<Sequence<RoxNode<'a, 'a>>, EvalError>)>);

impl<'a> Globals<'a> {
    /// Evaluates `lets` as `(name, expression)` at `root` with `base` declaring all names.
    fn evaluate(
        lets: &[(&str, &str)],
        base: &StaticContext<'_>,
        root: RoxNode<'a, 'a>,
        resolver: &'a OracleResolver,
    ) -> Result<Self, Box<dyn Error>> {
        let mut pending = lets
            .iter()
            .map(|&(name, value)| Ok((QName::local(name), program(value, base)?)))
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
        let mut globals = Self(Vec::new());
        while !pending.is_empty() {
            let ready = pending.iter().position(|(_, program)| {
                program
                    .variables()
                    .iter()
                    .all(|read| pending.iter().all(|(name, _)| name != read))
            });
            let (name, program) = pending.remove(ready.ok_or("variables read each other")?);
            let dynamic = DynamicContext::new(root).resolver(resolver);
            let value = globals.run(&program, &globals.bind(dynamic));
            globals.0.push((name, value));
        }

        Ok(globals)
    }

    /// `ctx` with the values bound as globals.
    fn bind(
        &self,
        ctx: DynamicContext<'a, RoxNode<'a, 'a>>,
    ) -> DynamicContext<'a, RoxNode<'a, 'a>> {
        self.0
            .iter()
            .filter_map(|(name, value)| Some((name, value.as_ref().ok()?)))
            .fold(ctx, |ctx, (name, value)| {
                ctx.global(name.clone(), value.clone())
            })
    }

    /// The error of a failed variable `program` reads.
    fn failure(&self, program: &Program) -> Option<&EvalError> {
        program.variables().iter().find_map(|read| {
            let (_, value) = self.0.iter().find(|(name, _)| name == read)?;

            value.as_ref().err()
        })
    }

    /// Evaluates `program`, which fails with the error of a failed variable it reads.
    fn run(
        &self,
        program: &Program,
        ctx: &DynamicContext<'a, RoxNode<'a, 'a>>,
    ) -> Result<Sequence<RoxNode<'a, 'a>>, EvalError> {
        match self.failure(program) {
            Some(error) => Err(error.clone()),
            None => program.evaluate(ctx),
        }
    }
}

/// The `let`s every selected pattern shares as `(name, value)`: the ones of the schema, of the
/// default phase and of the selected patterns.
fn global_lets(meta: &SchematronMeta) -> Vec<(&str, &str)> {
    let phase = default_phase(meta)
        .into_iter()
        .flat_map(|phase| &phase.lets);

    meta.lets
        .iter()
        .chain(phase)
        .chain(selected(meta).flat_map(|pattern| &pattern.lets))
        .map(|item| (item.name.as_str(), item.value.as_str()))
        .collect()
}

fn default_phase(meta: &SchematronMeta) -> Option<&PhaseMeta> {
    meta.phases
        .iter()
        .find(|phase| Some(&phase.id) == meta.default_phase.as_ref())
}

/// The patterns the default phase of `meta` selects.
fn selected(meta: &SchematronMeta) -> impl Iterator<Item = &PatternMeta> {
    let active = default_phase(meta).map(|phase| &phase.active);

    meta.patterns.iter().filter(move |pattern| {
        active.is_none_or(|active| pattern.id.as_ref().is_some_and(|id| active.contains(id)))
    })
}

/// A rule as the oracle reads it: straight from the resolved schema, not through the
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

/// The rules of every pattern the default phase of `meta` selects, in document order; lets and
/// tests of the same rule keep their order.
fn groups(meta: &SchematronMeta) -> Vec<Vec<OracleRule<'_>>> {
    selected(meta)
        .map(|pattern| {
            pattern
                .rules
                .iter()
                .map(|rule| OracleRule {
                    context: &rule.context,
                    lets: rule
                        .lets
                        .iter()
                        .map(|item| (item.name.as_str(), item.value.as_str()))
                        .collect(),
                    tests: rule.tests.iter().map(|test| test.test.as_str()).collect(),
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
