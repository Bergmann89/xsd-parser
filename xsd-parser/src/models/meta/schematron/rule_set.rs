use std::fmt::{Display, Formatter, Result as FmtResult};

use thiserror::Error;
use xsd_parser_types::quick_xml::validator::{Rule, RuleGroup, RuleSet};
use xsd_parser_types::xpath::stream::Pattern as ContextPattern;
use xsd_parser_types::xpath::{
    CompileError, Expr, FunctionSignatures, ParseError, Program, QName, StaticContext,
};

use super::{LetMeta, PatternMeta, RuleMeta, SchematronMeta};

impl SchematronMeta {
    /// Converts the schema into a [`RuleSet`]: one rule group per selected pattern, one rule per
    /// rule and one test per `assert` or `report` in document order, so a result addresses the
    /// pattern group, the rule and the test by their indices in the selected set. `functions`
    /// declares the host functions the expressions may call. With `accumulators` the set computes
    /// the streamable parts of the tests while the events pass by.
    ///
    /// The effective phase is `phase`, where `None` and `#DEFAULT` stand for the `defaultPhase`
    /// of the schema and no phase at all for `#ALL`. `#ALL` selects every pattern, a phase id its
    /// active patterns in schema order.
    ///
    /// # Errors
    ///
    /// Returns a [`SchematronError`] naming the place of the first construct that the rule set
    /// cannot express, of the first expression that does not compile, or the phase that does not
    /// exist.
    pub fn rule_set(
        &self,
        functions: &dyn FunctionSignatures,
        accumulators: bool,
        phase: Option<&str>,
    ) -> Result<RuleSet, SchematronError> {
        if !self.functions.is_empty() {
            return Err(SchematronError::unsupported(
                SchematronItem::Function { index: 0 },
                "xsl:function",
            ));
        }
        if !self.lets.is_empty() {
            return Err(SchematronError::unsupported(
                SchematronItem::SchemaLet { index: 0 },
                "let",
            ));
        }

        let ctx = self
            .namespaces
            .iter()
            .fold(StaticContext::new().resolver(functions), |ctx, ns| {
                ctx.namespace(&ns.prefix, &ns.uri)
            });
        let groups = self
            .selected_patterns(phase)?
            .into_iter()
            .map(|(index, pattern)| pattern.rule_group(index, &ctx))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(if accumulators {
            RuleSet::with_accumulators(groups)
        } else {
            RuleSet::new(groups)
        })
    }

    /// The patterns of the effective phase with their index in the schema.
    fn selected_patterns(
        &self,
        phase: Option<&str>,
    ) -> Result<Vec<(usize, &PatternMeta)>, SchematronError> {
        let effective = match phase {
            None | Some("#DEFAULT") => self.default_phase.as_deref(),
            other => other,
        };
        let patterns = self.patterns.iter().enumerate();
        let (index, phase) = match effective {
            None | Some("#ALL") => return Ok(patterns.collect()),
            Some(id) => self
                .phases
                .iter()
                .enumerate()
                .find(|(_, phase)| phase.id == id)
                .ok_or_else(|| SchematronError::UnknownPhase { id: id.to_owned() })?,
        };
        if !phase.lets.is_empty() {
            return Err(SchematronError::unsupported(
                SchematronItem::PhaseLet {
                    phase: index,
                    index: 0,
                },
                "let",
            ));
        }

        Ok(patterns
            .filter(|(_, pattern)| {
                pattern
                    .id
                    .as_ref()
                    .is_some_and(|id| phase.active.contains(id))
            })
            .collect())
    }
}

impl PatternMeta {
    fn rule_group(
        &self,
        pattern: usize,
        ctx: &StaticContext<'_>,
    ) -> Result<RuleGroup, SchematronError> {
        if self.documents.is_some() {
            return Err(SchematronError::unsupported(
                SchematronItem::Documents { pattern },
                "documents",
            ));
        }
        if !self.lets.is_empty() {
            return Err(SchematronError::unsupported(
                SchematronItem::PatternLet { pattern, index: 0 },
                "let",
            ));
        }

        let rules = self
            .rules
            .iter()
            .enumerate()
            .map(|(rule, meta)| meta.compile(pattern, rule, ctx))
            .collect::<Result<_, _>>()?;

        Ok(RuleGroup::new(rules))
    }
}

impl RuleMeta {
    fn compile(
        &self,
        pattern: usize,
        rule: usize,
        base: &StaticContext<'_>,
    ) -> Result<Rule, SchematronError> {
        let at = SchematronItem::Context { pattern, rule };
        let context = ContextPattern::compile(&parse(&self.context, at)?, base)
            .map_err(|source| SchematronError::Compile { at, source })?;
        let mut compiled = Rule::new(context);
        let mut ctx = base.clone();
        let mut names: Vec<&str> = Vec::new();
        for item in &self.lets {
            let at = SchematronItem::Let {
                pattern,
                rule,
                index: names.len(),
            };
            let name = item.checked(&names, at)?;
            let value = compile(&item.value, &ctx, at)?;
            compiled = compiled.with_let(QName::local(name), value);
            ctx = ctx.variable(QName::local(name));
            names.push(name);
        }
        for (test, item) in self.tests.iter().enumerate() {
            let at = SchematronItem::Test {
                pattern,
                rule,
                test,
            };
            compiled = compiled.with_test(compile(&item.test, &ctx, at)?);
        }

        Ok(compiled)
    }
}

impl LetMeta {
    /// The name of the let if it is usable: a local name without an earlier let of that name.
    fn checked(&self, names: &[&str], at: SchematronItem) -> Result<&str, SchematronError> {
        if self.name.contains(':') {
            return Err(SchematronError::unsupported(at, "prefixed let name"));
        }
        if names.contains(&self.name.as_str()) {
            return Err(SchematronError::unsupported(at, "duplicate let name"));
        }

        Ok(&self.name)
    }
}

/// An error converting a [`SchematronMeta`] into a [`RuleSet`].
#[derive(Debug, Error)]
#[non_exhaustive]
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

    /// The selected phase does not exist.
    #[error("unknown phase `{id}`")]
    UnknownPhase {
        /// The id of the phase.
        id: String,
    },
}

impl SchematronError {
    fn unsupported(at: SchematronItem, construct: &'static str) -> Self {
        Self::Unsupported { at, construct }
    }
}

/// A place in a [`SchematronMeta`], by indices into its lists: lets, phases, functions and
/// patterns in schema order, rules within their pattern, lets and tests (`assert` and `report`
/// together) within their rule, all in document order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SchematronItem {
    /// The schema itself.
    Schema,

    /// A `let` of the schema.
    SchemaLet {
        /// The index of the `let` within the schema.
        index: usize,
    },

    /// A `let` of a phase.
    PhaseLet {
        /// The index of the phase.
        phase: usize,
        /// The index of the `let` within the phase.
        index: usize,
    },

    /// A pattern.
    Pattern {
        /// The index of the pattern.
        pattern: usize,
    },

    /// A `let` of a pattern.
    PatternLet {
        /// The index of the pattern.
        pattern: usize,
        /// The index of the `let` within the pattern.
        index: usize,
    },

    /// The `documents` of a pattern.
    Documents {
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

    /// The message of an `assert` or `report`, or one of its parts.
    Message {
        /// The index of the pattern.
        pattern: usize,
        /// The index of the rule within the pattern.
        rule: usize,
        /// The index of the test within the rule.
        test: usize,
        /// The index of the message part within the message.
        index: usize,
    },

    /// An `xsl:function`.
    Function {
        /// The index of the function.
        index: usize,
    },
}

impl Display for SchematronItem {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match *self {
            Self::Schema => write!(f, "schema"),
            Self::SchemaLet { index } => write!(f, "schema let {index}"),
            Self::PhaseLet { phase, index } => write!(f, "phase {phase}, let {index}"),
            Self::Pattern { pattern } => write!(f, "pattern {pattern}"),
            Self::PatternLet { pattern, index } => write!(f, "pattern {pattern}, let {index}"),
            Self::Documents { pattern } => write!(f, "pattern {pattern}, documents"),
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
            Self::Message {
                pattern,
                rule,
                test,
                index,
            } => write!(
                f,
                "pattern {pattern}, rule {rule}, test {test}, message {index}"
            ),
            Self::Function { index } => write!(f, "function {index}"),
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
