use std::collections::BTreeSet;
use std::fmt::{Display, Formatter, Result as FmtResult};

use thiserror::Error;
use xsd_parser_types::{
    quick_xml::validator::{
        Detail, PropertyDetail, Rule, RuleGroup, RuleSet, Template, TemplatePart, TestInfo,
    },
    xpath::{
        stream::Pattern as ContextPattern, CompileError, Expr, FunctionBody as XpathFunctionBody,
        FunctionDefinition, FunctionError, FunctionLibrary, FunctionResult as XpathFunctionResult,
        FunctionSignatures, FunctionValue as XpathFunctionValue,
        FunctionVariable as XpathFunctionVariable, ParseError, Program, QName, StaticContext,
    },
};

use super::{
    DiagnosticMeta, FunctionBody, FunctionMeta, FunctionResult, FunctionValue, FunctionVariable,
    LetMeta, MessagePart, PatternMeta, PhaseMeta, PropertyMeta, RuleMeta, SchematronMeta, TestMeta,
};

impl SchematronMeta {
    /// Converts the schema into a [`RuleSet`]: one rule group per selected pattern, one rule per
    /// rule and one test per `assert` or `report`, so a result addresses them by their indices in
    /// the selected set. `functions` declares the host functions the expressions may call. With
    /// `accumulators` the set computes the streamable parts of the tests while the events pass by.
    ///
    /// `phase` selects the patterns: `None` and `#DEFAULT` stand for the `defaultPhase` of the
    /// schema, `#ALL` for every pattern, a phase id for its active patterns.
    ///
    /// # Errors
    ///
    /// Returns a [`SchematronError`] naming the place of the first construct the rule set cannot
    /// express, of the first expression that does not compile, or the phase that does not exist.
    pub fn rule_set(
        &self,
        functions: &dyn FunctionSignatures,
        accumulators: bool,
        phase: Option<&str>,
    ) -> Result<RuleSet, SchematronError> {
        let selection = self.selected_patterns(phase)?;
        let ctx = self
            .namespaces
            .iter()
            .fold(StaticContext::new().resolver(functions), |ctx, ns| {
                ctx.namespace(&ns.prefix, &ns.uri)
            });
        let (variables, ctx) = declare_globals(&self.globals(&selection), &self.functions, ctx)?;
        let groups = selection
            .patterns
            .into_iter()
            .map(|(index, pattern)| pattern.rule_group(self, index, &ctx))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(RuleSet::with_variables(variables, groups, accumulators))
    }

    /// The `let`s that are global variables: the ones of the schema, of the effective phase and
    /// of the selected patterns without `documents`, with their place.
    fn globals<'a>(&'a self, selection: &Selection<'a>) -> Vec<(&'a LetMeta, SchematronItem)> {
        let schema = self
            .lets
            .iter()
            .enumerate()
            .map(|(index, item)| (item, SchematronItem::SchemaLet { index }));
        let phase = selection.phase.into_iter().flat_map(|(phase, meta)| {
            meta.lets
                .iter()
                .enumerate()
                .map(move |(index, item)| (item, SchematronItem::PhaseLet { phase, index }))
        });

        let patterns = selection
            .patterns
            .iter()
            .filter(|(_, pattern)| pattern.documents.is_none())
            .flat_map(|&(pattern, meta)| {
                meta.lets
                    .iter()
                    .enumerate()
                    .map(move |(index, item)| (item, SchematronItem::PatternLet { pattern, index }))
            });

        schema.chain(phase).chain(patterns).collect()
    }

    /// The patterns of the effective phase with their index in the schema, and the phase if it is
    /// an id.
    fn selected_patterns(&self, phase: Option<&str>) -> Result<Selection<'_>, SchematronError> {
        let effective = match phase {
            None | Some("#DEFAULT") => self.default_phase.as_deref(),
            other => other,
        };

        let patterns = self.patterns.iter().enumerate();
        let (index, phase) = match effective {
            None | Some("#ALL") => {
                return Ok(Selection {
                    patterns: patterns.collect(),
                    phase: None,
                })
            }
            Some(id) => self
                .phases
                .iter()
                .enumerate()
                .find(|(_, phase)| phase.id == id)
                .ok_or_else(|| SchematronError::UnknownPhase { id: id.to_owned() })?,
        };

        let patterns = patterns
            .filter(|(_, pattern)| {
                pattern
                    .id
                    .as_ref()
                    .is_some_and(|id| phase.active.contains(id))
            })
            .collect();

        Ok(Selection {
            patterns,
            phase: Some((index, phase)),
        })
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

    /// Two global `let`s of the selected set have the same name.
    #[error("{second}: variable `{name}` is already declared at {first}")]
    DuplicateVariable {
        /// The name of the variable.
        name: String,
        /// The place of the first `let`.
        first: SchematronItem,
        /// The place of the second `let`.
        second: SchematronItem,
    },

    /// Global `let`s read each other in a cycle.
    #[error("variables read each other in a cycle: {}", names.join(", "))]
    VariableCycle {
        /// The names of the variables on the cycle, in schema order.
        names: Vec<String>,
    },
}

impl SchematronError {
    fn unsupported(at: SchematronItem, construct: &'static str) -> Self {
        Self::Unsupported { at, construct }
    }

    /// The cycle error of the `pending` variables that read each other without a way out: what no
    /// other pending variable reads only waits for the cycle and is dropped.
    fn cycle(mut pending: Vec<PendingLet>) -> Self {
        while let Some(position) = pending
            .iter()
            .position(|x| pending.iter().all(|y| !y.reads.contains(&x.name)))
        {
            pending.remove(position);
        }

        Self::VariableCycle {
            names: pending.into_iter().map(|x| x.name.local).collect(),
        }
    }

    fn function(error: FunctionError) -> Self {
        match error {
            FunctionError::Parse { function, error } => Self::Parse {
                at: SchematronItem::Function { index: function },
                source: error,
            },
            FunctionError::Compile { function, error } => Self::Compile {
                at: SchematronItem::Function { index: function },
                source: error,
            },
            FunctionError::Duplicate { function } => Self::unsupported(
                SchematronItem::Function { index: function },
                "duplicate function name and arity",
            ),
            FunctionError::TooDeep { function } => Self::unsupported(
                SchematronItem::Function { index: function },
                "function body nested too deep",
            ),
        }
    }
}

/// A place in a [`SchematronMeta`], by indices into its lists: lets, phases, functions and
/// patterns in schema order, rules within their pattern, lets and tests (`assert` and `report`
/// together) within their rule, all in document order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SchematronItem {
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
            Self::SchemaLet { index } => write!(f, "schema let {index}"),
            Self::PhaseLet { phase, index } => write!(f, "phase {phase}, let {index}"),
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

impl PatternMeta {
    /// Compiles the rules of the pattern number `pattern` into a group. A pattern with
    /// `documents` is not supported.
    fn rule_group(
        &self,
        schema: &SchematronMeta,
        pattern: usize,
        ctx: &StaticContext<'_>,
    ) -> Result<RuleGroup, SchematronError> {
        if self.documents.is_some() {
            return Err(SchematronError::unsupported(
                SchematronItem::Documents { pattern },
                "documents",
            ));
        }

        let rules = self
            .rules
            .iter()
            .enumerate()
            .map(|(rule, meta)| {
                let compiler = RuleCompiler {
                    diagnostics: &schema.diagnostics,
                    properties: &schema.properties,
                    pattern_id: self.id.as_deref(),
                    pattern,
                    rule,
                };

                compiler.compile(meta, ctx)
            })
            .collect::<Result<_, _>>()?;

        Ok(RuleGroup::new(rules))
    }
}

impl RuleCompiler<'_> {
    /// Compiles a rule: its context pattern, then its `let`s in order, each visible to the later
    /// ones, then its tests with their messages.
    fn compile(&self, meta: &RuleMeta, base: &StaticContext<'_>) -> Result<Rule, SchematronError> {
        let at = SchematronItem::Context {
            pattern: self.pattern,
            rule: self.rule,
        };

        let context = ContextPattern::compile(&parse(&meta.context, at)?, base)
            .map_err(|source| SchematronError::Compile { at, source })?;
        let mut compiled = Rule::new(context);
        let mut ctx = base.clone();
        for (index, item) in meta.lets.iter().enumerate() {
            let at = SchematronItem::Let {
                pattern: self.pattern,
                rule: self.rule,
                index,
            };

            let name = item.checked(&meta.lets[..index], at)?;
            let value = compile(&item.value, &ctx, at)?;
            compiled = compiled.with_let(QName::local(name), value);
            ctx = ctx.variable(QName::local(name));
        }

        for (test, item) in meta.tests.iter().enumerate() {
            let at = self.test(test);
            let (info, messages) = self.describe(item, &ctx, test)?;
            compiled = compiled.with_test_info(compile(&item.test, &ctx, at)?, info, messages);
        }

        Ok(compiled)
    }

    /// The description of the test number `test` and the programs of its message, of the messages
    /// of its diagnostics and of the messages of its properties, in this order, that the
    /// templates refer to by index.
    fn describe(
        &self,
        meta: &TestMeta,
        ctx: &StaticContext<'_>,
        test: usize,
    ) -> Result<(TestInfo, Vec<Program>), SchematronError> {
        let at = self.test(test);
        let mut programs = Vec::new();
        let message = self.template(&meta.message, ctx, &mut programs, test)?;
        let diagnostics = meta
            .diagnostics
            .iter()
            .map(|id| {
                let found = self.diagnostics.iter().find(|item| item.id == *id);
                let found = found.ok_or(SchematronError::unsupported(at, "unknown diagnostic"))?;

                Ok(Detail {
                    id: id.clone(),
                    template: self.template(&found.message, ctx, &mut programs, test)?,
                })
            })
            .collect::<Result<_, SchematronError>>()?;
        let properties = meta
            .properties
            .iter()
            .map(|id| {
                let found = self.properties.iter().find(|item| item.id == *id);
                let found = found.ok_or(SchematronError::unsupported(at, "unknown property"))?;

                Ok(PropertyDetail {
                    id: id.clone(),
                    role: found.role.clone(),
                    scheme: found.scheme.clone(),
                    template: self.template(&found.message, ctx, &mut programs, test)?,
                })
            })
            .collect::<Result<_, SchematronError>>()?;
        let info = TestInfo {
            kind: meta.kind,
            pattern: self.pattern_id.map(ToOwned::to_owned),
            id: meta.id.clone(),
            flag: meta.flag.clone(),
            role: meta.role.clone(),
            see: meta.see.clone(),
            icon: meta.icon.clone(),
            fpi: meta.fpi.clone(),
            message,
            diagnostics,
            properties,
        };

        Ok((info, programs))
    }

    /// The template of `parts` of the test number `test`: every `value-of` and `name` becomes a
    /// program appended to `programs` and a [`TemplatePart::Value`] naming it.
    fn template(
        &self,
        parts: &[MessagePart],
        ctx: &StaticContext<'_>,
        programs: &mut Vec<Program>,
        test: usize,
    ) -> Result<Template, SchematronError> {
        parts
            .iter()
            .enumerate()
            .map(|(index, part)| {
                let source = match part {
                    MessagePart::Text { text } => return Ok(TemplatePart::Text(text.clone())),
                    MessagePart::ValueOf { select } => select.clone(),
                    MessagePart::Name { path: None } => "name()".to_owned(),
                    MessagePart::Name { path: Some(path) } => format!("name({path})"),
                };

                let at = SchematronItem::Message {
                    pattern: self.pattern,
                    rule: self.rule,
                    test,
                    index,
                };

                let value = programs.len();
                programs.push(compile(&source, ctx, at)?);

                Ok(TemplatePart::Value(value))
            })
            .collect()
    }

    fn test(&self, test: usize) -> SchematronItem {
        SchematronItem::Test {
            pattern: self.pattern,
            rule: self.rule,
            test,
        }
    }
}

impl FunctionMeta {
    /// The definition the `XPath` function library compiles: the same function, field by field.
    #[must_use]
    pub fn definition(&self) -> FunctionDefinition {
        FunctionDefinition {
            name: QName {
                namespace: self.namespace.clone(),
                local: self.name.clone(),
            },
            params: self
                .params
                .iter()
                .map(|param| (QName::local(&param.name), param.as_.clone()))
                .collect(),
            result: self.as_.clone(),
            body: self.body.definition(),
            namespaces: self
                .namespaces
                .iter()
                .map(|ns| (ns.prefix.clone(), ns.uri.clone()))
                .collect(),
        }
    }
}

impl FunctionBody {
    fn definition(&self) -> XpathFunctionBody {
        XpathFunctionBody {
            variables: self
                .variables
                .iter()
                .map(FunctionVariable::definition)
                .collect(),
            result: match &self.result {
                FunctionResult::Sequence { select } => XpathFunctionResult::Sequence {
                    select: select.clone(),
                },
                FunctionResult::Choose { when, otherwise } => XpathFunctionResult::Choose {
                    when: when
                        .iter()
                        .map(|(test, body)| (test.clone(), body.definition()))
                        .collect(),
                    otherwise: otherwise.as_ref().map(|body| Box::new(body.definition())),
                },
            },
        }
    }
}

impl FunctionVariable {
    fn definition(&self) -> XpathFunctionVariable {
        XpathFunctionVariable {
            name: QName::local(&self.name),
            type_: self.as_.clone(),
            value: match &self.value {
                FunctionValue::Select(select) => XpathFunctionValue::Select(select.clone()),
                FunctionValue::Text(text) => XpathFunctionValue::Text(text.clone()),
                FunctionValue::Body(body) => XpathFunctionValue::Body(Box::new(body.definition())),
            },
        }
    }
}

impl LetMeta {
    /// The name of the let if it is a local name.
    fn local_name(&self, at: SchematronItem) -> Result<&str, SchematronError> {
        if self.name.contains(':') {
            return Err(SchematronError::unsupported(at, "prefixed let name"));
        }

        Ok(&self.name)
    }

    /// The name of the let if it is usable: a local name that no `earlier` let has.
    fn checked(&self, earlier: &[LetMeta], at: SchematronItem) -> Result<&str, SchematronError> {
        let name = self.local_name(at)?;
        if earlier.iter().any(|x| x.name == self.name) {
            return Err(SchematronError::unsupported(at, "duplicate let name"));
        }

        Ok(name)
    }
}

/// Compiles the `functions` against the names of the global `lets`, then the `lets` themselves, and
/// returns the `lets` in an order where each reads only earlier ones, with `ctx` declaring them
/// all and holding the functions, the ones that are never a number as boolean variables.
fn declare_globals<'a>(
    lets: &[(&LetMeta, SchematronItem)],
    functions: &[FunctionMeta],
    ctx: StaticContext<'a>,
) -> Result<(Vec<(QName, Program)>, StaticContext<'a>), SchematronError> {
    for (index, &(item, at)) in lets.iter().enumerate() {
        let name = item.local_name(at)?;
        if let Some(&(_, first)) = lets[..index].iter().find(|(x, _)| x.name == item.name) {
            return Err(SchematronError::DuplicateVariable {
                name: name.to_owned(),
                first,
                second: at,
            });
        }
    }

    let declared = lets
        .iter()
        .fold(ctx, |ctx, (item, _)| ctx.variable(QName::local(&item.name)));
    let definitions = functions.iter().map(FunctionMeta::definition).collect();
    let library =
        FunctionLibrary::compile(definitions, &declared).map_err(SchematronError::function)?;
    let declared = declared.library(library);

    let mut pending = lets
        .iter()
        .map(|&(item, at)| {
            let program = compile(&item.value, &declared, at)?;

            Ok(PendingLet {
                name: QName::local(&item.name),
                reads: program.variables(),
                program,
            })
        })
        .collect::<Result<Vec<_>, SchematronError>>()?;
    // TRADEOFF: each round scans all pending lets, quadratic in the number of global lets, which
    // stays small.
    let mut sorted = Vec::new();
    while !pending.is_empty() {
        let ready = pending
            .iter()
            .position(|x| pending.iter().all(|y| !x.reads.contains(&y.name)));
        match ready {
            Some(position) => {
                let item = pending.remove(position);
                sorted.push((item.name, item.program));
            }
            None => return Err(SchematronError::cycle(pending)),
        }
    }

    let ctx = sorted
        .iter()
        .filter(|(_, program)| program.is_boolean_valued())
        .fold(declared, |ctx, (name, _)| {
            ctx.boolean_variable(name.clone())
        });

    Ok((sorted, ctx))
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

/// The selected patterns with their index in the schema, and the selected phase with its index.
struct Selection<'a> {
    /// The patterns with their index in the schema, in schema order.
    patterns: Vec<(usize, &'a PatternMeta)>,
    /// The selected phase with its index, `None` if no phase narrows the patterns.
    phase: Option<(usize, &'a PhaseMeta)>,
}

/// A global `let` that is not yet in the order where each reads only earlier ones.
struct PendingLet {
    /// The name of the variable.
    name: QName,
    /// The compiled value.
    program: Program,
    /// The variables the value reads.
    reads: BTreeSet<QName>,
}

/// Compiles the rules of one pattern. It knows the place of the rule and the diagnostics and
/// properties the tests of the rule refer to.
struct RuleCompiler<'a> {
    /// The diagnostics of the schema, which a test names by id.
    diagnostics: &'a [DiagnosticMeta],
    /// The properties of the schema, which a test names by id.
    properties: &'a [PropertyMeta],
    /// The id of the pattern, if it has one.
    pattern_id: Option<&'a str>,
    /// The index of the pattern in the schema.
    pattern: usize,
    /// The index of the rule within the pattern.
    rule: usize,
}
