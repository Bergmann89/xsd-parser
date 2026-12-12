use std::fmt::{Display, Formatter, Result as FmtResult};

use thiserror::Error;
use xsd_parser_types::quick_xml::validator::{Rule, RuleGroup, RuleSet};
use xsd_parser_types::xpath::stream::Pattern as ContextPattern;
use xsd_parser_types::xpath::{
    CompileError, Expr, FunctionSignatures, ParseError, Program, QName, StaticContext,
};

use super::{
    Assert, DiagnosticsContent, Let, Pattern, PatternAbstractType, PatternContent, PhaseContent,
    Report, Rule as SchRule, RuleContent, Schema, SchemaContent,
};

impl Schema {
    /// Converts the schema into a [`RuleSet`]: one rule group per pattern, one rule per rule and
    /// one test per `assert` or `report` in document order, so a result addresses the pattern,
    /// the rule and the test by their indices. `functions` declares the host functions the
    /// expressions may call. With `accumulators` the set computes the streamable parts of the
    /// tests while the events pass by.
    ///
    /// Phases are ignored, all patterns run.
    ///
    /// # Errors
    ///
    /// Returns a [`SchematronError`] naming the place of the first construct that the rule set
    /// cannot express or of the first expression that does not compile.
    pub fn rule_set(
        &self,
        functions: &dyn FunctionSignatures,
        accumulators: bool,
    ) -> Result<RuleSet, SchematronError> {
        if !matches!(self.query_binding.as_deref(), None | Some("xslt" | "xslt2")) {
            return Err(SchematronError::unsupported(
                SchematronItem::Schema,
                "query binding",
            ));
        }

        let include = || SchematronError::unsupported(SchematronItem::Schema, "include");
        let ctx =
            self.content
                .iter()
                .fold(
                    StaticContext::new().resolver(functions),
                    |ctx, content| match content {
                        SchemaContent::Ns(ns) => ctx.namespace(&ns.prefix, &ns.uri),
                        _ => ctx,
                    },
                );

        let mut groups = Vec::new();
        for content in &self.content {
            match content {
                SchemaContent::Pattern(pattern) => {
                    groups.push(pattern.rule_group(groups.len(), &ctx)?);
                }
                SchemaContent::Include(_) => return Err(include()),
                SchemaContent::Let(_) => {
                    return Err(SchematronError::unsupported(SchematronItem::Schema, "let"));
                }
                SchemaContent::Phase(phase) => {
                    if phase
                        .content
                        .iter()
                        .any(|content| matches!(content, PhaseContent::Include(_)))
                    {
                        return Err(include());
                    }
                }
                SchemaContent::Diagnostics(diagnostics) => {
                    if diagnostics
                        .content
                        .iter()
                        .any(|content| matches!(content, DiagnosticsContent::Include(_)))
                    {
                        return Err(include());
                    }
                }
                SchemaContent::Ns(_)
                | SchemaContent::Title(_)
                | SchemaContent::P(_)
                | SchemaContent::Properties(_)
                | SchemaContent::Any0(_)
                | SchemaContent::Any1(_) => {}
            }
        }

        Ok(if accumulators {
            RuleSet::with_accumulators(groups)
        } else {
            RuleSet::new(groups)
        })
    }
}

impl Pattern {
    fn rule_group(
        &self,
        pattern: usize,
        ctx: &StaticContext<'_>,
    ) -> Result<RuleGroup, SchematronError> {
        let at = SchematronItem::Pattern { pattern };
        if self.abstract_ == Some(PatternAbstractType::True) {
            return Err(SchematronError::unsupported(at, "abstract pattern"));
        }
        if self.is_a.is_some() {
            return Err(SchematronError::unsupported(at, "is-a"));
        }
        if self.documents.is_some() {
            return Err(SchematronError::unsupported(at, "documents"));
        }

        let mut rules = Vec::new();
        for content in &self.content {
            match content {
                PatternContent::Rule(rule) => {
                    rules.push(rule.compile(pattern, rules.len(), ctx)?);
                }
                PatternContent::Include(_) => {
                    return Err(SchematronError::unsupported(at, "include"));
                }
                PatternContent::Let(_) => return Err(SchematronError::unsupported(at, "let")),
                PatternContent::Param(_) => return Err(SchematronError::unsupported(at, "param")),
                PatternContent::Title(_)
                | PatternContent::P(_)
                | PatternContent::Any0(_)
                | PatternContent::Any1(_) => {}
            }
        }

        Ok(RuleGroup::new(rules))
    }
}

impl SchRule {
    fn compile(
        &self,
        pattern: usize,
        rule: usize,
        base: &StaticContext<'_>,
    ) -> Result<Rule, SchematronError> {
        let at = SchematronItem::Context { pattern, rule };
        if self.abstract_ == Some(PatternAbstractType::True) {
            return Err(SchematronError::unsupported(at, "abstract rule"));
        }
        let context = self
            .context
            .as_deref()
            .ok_or_else(|| SchematronError::unsupported(at, "rule without context"))?;

        let context = ContextPattern::compile(&parse(context, at)?, base)
            .map_err(|source| SchematronError::Compile { at, source })?;
        let mut compiled = Rule::new(context);
        let mut ctx = base.clone();
        let mut names: Vec<&str> = Vec::new();
        let mut tests = 0;
        for content in &self.content {
            match content {
                RuleContent::Let(item) => {
                    let at = SchematronItem::Let {
                        pattern,
                        rule,
                        index: names.len(),
                    };
                    let (name, value) = item.checked(&names, at)?;
                    let value = compile(value, &ctx, at)?;
                    compiled = compiled.with_let(QName::local(name), value);
                    ctx = ctx.variable(QName::local(name));
                    names.push(name);
                }
                RuleContent::Assert(Assert { test, .. })
                | RuleContent::Report(Report { test, .. }) => {
                    let at = SchematronItem::Test {
                        pattern,
                        rule,
                        test: tests,
                    };
                    compiled = compiled.with_test(compile(test, &ctx, at)?);
                    tests += 1;
                }
                RuleContent::Include(_) => {
                    return Err(SchematronError::unsupported(at, "include"));
                }
                RuleContent::Extends(_) => {
                    return Err(SchematronError::unsupported(at, "extends"));
                }
                RuleContent::Any0(_) | RuleContent::Any1(_) => {}
            }
        }

        Ok(compiled)
    }
}

impl Let {
    /// The name and the value of the let if it is usable: a local name without an earlier let of
    /// that name, and a value.
    fn checked<'a>(
        &'a self,
        names: &[&str],
        at: SchematronItem,
    ) -> Result<(&'a str, &'a str), SchematronError> {
        if self.name.contains(':') {
            return Err(SchematronError::unsupported(at, "prefixed let name"));
        }
        let Some(value) = self.value.as_deref() else {
            return Err(SchematronError::unsupported(at, "let without value"));
        };
        if names.contains(&self.name.as_str()) {
            return Err(SchematronError::unsupported(at, "duplicate let name"));
        }

        Ok((&self.name, value))
    }
}

/// An error converting a Schematron schema into a [`RuleSet`].
#[derive(Debug, Error)]
pub enum SchematronError {
    /// The schema uses a construct the rule set cannot express.
    #[error("{at}: not supported: {construct}")]
    Unsupported {
        /// The place of the construct.
        at: SchematronItem,
        /// The name of the construct.
        construct: &'static str,
    },

    /// An expression is not valid `XPath`.
    #[error("{at}: {source}")]
    Parse {
        /// The place of the expression.
        at: SchematronItem,
        /// The syntax error.
        source: ParseError,
    },

    /// An expression does not compile.
    #[error("{at}: {source}")]
    Compile {
        /// The place of the expression.
        at: SchematronItem,
        /// The compile error.
        source: CompileError,
    },
}

impl SchematronError {
    fn unsupported(at: SchematronItem, construct: &'static str) -> Self {
        Self::Unsupported { at, construct }
    }
}

/// A place in a schema, by indices: patterns among the patterns, rules within their pattern, lets
/// and tests (`assert` and `report` together) within their rule, all in document order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchematronItem {
    /// The schema itself.
    Schema,

    /// A pattern.
    Pattern {
        /// The index of the pattern.
        pattern: usize,
    },

    /// A rule, or its context.
    Context {
        /// The index of the pattern.
        pattern: usize,
        /// The index of the rule within the pattern.
        rule: usize,
    },

    /// A `let` of a rule.
    Let {
        /// The index of the pattern.
        pattern: usize,
        /// The index of the rule within the pattern.
        rule: usize,
        /// The index of the `let` within the rule.
        index: usize,
    },

    /// An `assert` or `report` of a rule.
    Test {
        /// The index of the pattern.
        pattern: usize,
        /// The index of the rule within the pattern.
        rule: usize,
        /// The index of the test within the rule.
        test: usize,
    },
}

impl Display for SchematronItem {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match *self {
            Self::Schema => write!(f, "schema"),
            Self::Pattern { pattern } => write!(f, "pattern {pattern}"),
            Self::Context { pattern, rule } => write!(f, "pattern {pattern}, rule {rule}"),
            Self::Let {
                pattern,
                rule,
                index,
            } => write!(f, "pattern {pattern}, rule {rule}, let {index}"),
            Self::Test {
                pattern,
                rule,
                test,
            } => write!(f, "pattern {pattern}, rule {rule}, test {test}"),
        }
    }
}

fn parse(source: &str, at: SchematronItem) -> Result<Expr<'_>, SchematronError> {
    Expr::parse(source).map_err(|source| SchematronError::Parse { at, source })
}

fn compile(
    source: &str,
    ctx: &StaticContext<'_>,
    at: SchematronItem,
) -> Result<Program, SchematronError> {
    Program::compile(&parse(source, at)?, ctx)
        .map_err(|source| SchematronError::Compile { at, source })
}
