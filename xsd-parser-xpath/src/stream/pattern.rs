//! Match patterns for rule contexts.

use std::borrow::Borrow;
use std::iter::once;
use std::slice::from_ref;

use crate::ast::Expr;
use crate::node::{NameRef, NodeKind, QName, XNode};
use crate::program::{
    compile_ir, Axis, BuiltIn, CompileError, DynamicContext, FunctionRef, Ir, NameTest, NodeTest,
    Program, SetOp, StaticContext, Step,
};
use crate::value::EvalError;

use super::projection::{Need, NeedStep, Projection, ProjectionClass, Start};

/// A match pattern: the context of a rule.
///
/// The supported shape is a path of child steps with name tests, optionally starting with `/` or
/// `//`, whose steps may carry predicates, for example `/rsm:I/ram:L` or
/// `//ram:T[@c = ../../ram:C]`. A relative pattern matches anywhere like in XSLT, `|` joins
/// alternatives.
///
/// The name steps are matched against the names of the open elements, without a tree
/// ([`matches`](Self::matches)). Only a pattern with predicates needs the tree
/// ([`evaluate`](Self::evaluate)); the nodes its predicates reach are described by its
/// [`projection`](Self::projection).
#[derive(Debug, Clone)]
pub struct Pattern {
    /// The alternatives joined by `|`.
    alternatives: Vec<Alternative>,
}

impl Pattern {
    /// Compiles a pattern, resolving names through `ctx`.
    ///
    /// # Errors
    ///
    /// Fails like [`Program::compile`], and with [`CompileError::Unsupported`] for a pattern
    /// outside the supported shape, which includes predicates that depend on the position among
    /// the siblings: a predicate only sees the step element.
    pub fn compile(ast: &Expr<'_>, ctx: &StaticContext<'_>) -> Result<Pattern, CompileError> {
        let mut alternatives = Vec::new();
        Alternative::collect(&compile_ir(ast, ctx)?, &mut alternatives)?;

        Ok(Pattern { alternatives })
    }

    /// Whether the name steps match the elements `open`, outermost first, the element being
    /// tested last. Predicates are not looked at.
    #[must_use]
    pub fn matches<Q>(&self, open: &[Q]) -> bool
    where
        Q: Borrow<QName>,
    {
        self.alternatives
            .iter()
            .any(|alternative| alternative.matches(open))
    }

    /// Whether the pattern has predicates, so that a structural match is not yet a match.
    #[must_use]
    pub fn has_predicates(&self) -> bool {
        self.alternatives.iter().any(|alternative| {
            alternative
                .steps
                .iter()
                .any(|step| !step.predicates.is_empty())
        })
    }

    /// Whether the context node matches the pattern: the structure again, now on the tree, and
    /// the predicates of the matching alternatives.
    ///
    /// # Errors
    ///
    /// Returns the first error of a predicate if no alternative matches.
    pub fn evaluate<'a, N>(&self, ctx: &DynamicContext<'a, N>) -> Result<bool, EvalError>
    where
        N: XNode<'a>,
    {
        let node = ctx.context_node();
        let mut error = None;
        for alternative in &self.alternatives {
            match alternative.evaluate(node, ctx) {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(e) => error = error.or(Some(e)),
            }
        }

        error.map_or(Ok(false), Err)
    }

    /// The local name of the last step of every alternative, `None` for a wildcard. Rules can be
    /// indexed by it.
    #[must_use]
    pub fn local_names(&self) -> Vec<Option<&str>> {
        self.alternatives
            .iter()
            .map(|alternative| {
                alternative
                    .steps
                    .last()
                    .and_then(|step| step.test.local.as_deref())
            })
            .collect()
    }

    /// The nodes the pattern needs: the matched element itself and what its predicates reach.
    #[must_use]
    pub fn projection(&self) -> Projection {
        let element = Need {
            start: Start::Context { up: 0 },
            steps: Vec::new(),
            subtree: false,
        };
        let mut projection = Projection::new(vec![element], ProjectionClass::Bounded);
        for alternative in &self.alternatives {
            for (levels, step) in alternative.steps.iter().rev().enumerate() {
                for predicate in &step.predicates {
                    let mut needs = predicate.projection();
                    needs.shift(levels);
                    projection.merge(needs);
                }
            }
        }

        projection
    }

    /// The alternatives as `(rooted, steps)`, for the path automaton.
    pub(super) fn paths(&self) -> impl Iterator<Item = (bool, Vec<NeedStep>)> + '_ {
        self.alternatives.iter().map(|alternative| {
            let steps = alternative
                .steps
                .iter()
                .map(|step| NeedStep::Child(step.test.clone()))
                .collect();

            (alternative.rooted, steps)
        })
    }
}

/// One alternative of a pattern: a chain of child steps.
#[derive(Debug, Clone)]
struct Alternative {
    /// Whether the chain starts at the document node (`/a/b`) and not anywhere (`//a/b`, `a/b`).
    rooted: bool,
    /// The steps from the outermost to the matched element.
    steps: Vec<PatternStep>,
}

impl Alternative {
    /// Adds the alternatives of the pattern `ir` to `alternatives`, one per operand of `|`.
    fn collect(ir: &Ir, alternatives: &mut Vec<Alternative>) -> Result<(), CompileError> {
        match ir {
            Ir::Set { head, tail } if tail.iter().all(|(op, _)| matches!(op, SetOp::Union)) => {
                Self::collect(head, alternatives)?;
                for (_, operand) in tail {
                    Self::collect(operand, alternatives)?;
                }

                Ok(())
            }
            Ir::Path { steps } => {
                alternatives.push(Self::new(steps)?);

                Ok(())
            }
            Ir::Step { .. } => {
                alternatives.push(Self::new(from_ref(ir))?);

                Ok(())
            }
            _ => Err(CompileError::unsupported("pattern")),
        }
    }

    /// The alternative of the chain of `steps`.
    fn new(steps: &[Ir]) -> Result<Alternative, CompileError> {
        let (rooted, steps) = match steps {
            [Ir::Root, Ir::Step { step }, rest @ ..] if step.is_any_descendant() => (false, rest),
            [Ir::Root, rest @ ..] => (true, rest),
            _ => (false, steps),
        };
        if steps.is_empty() {
            return Err(CompileError::unsupported("pattern"));
        }
        let steps = steps
            .iter()
            .map(PatternStep::new)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self { rooted, steps })
    }

    fn matches<Q>(&self, open: &[Q]) -> bool
    where
        Q: Borrow<QName>,
    {
        let length_fits = if self.rooted {
            open.len() == self.steps.len()
        } else {
            open.len() >= self.steps.len()
        };

        length_fits
            && self
                .steps
                .iter()
                .rev()
                .zip(open.iter().rev())
                .all(|(step, name)| step.test.matches_name(NameRef::from(name.borrow())))
    }

    fn evaluate<'a, N>(&self, node: N, ctx: &DynamicContext<'a, N>) -> Result<bool, EvalError>
    where
        N: XNode<'a>,
    {
        let mut current = Some(node);
        for step in self.steps.iter().rev() {
            let element = current.filter(|node| {
                node.kind() == NodeKind::Element
                    && node.name().is_some_and(|name| step.test.matches_name(name))
            });
            let Some(element) = element else {
                return Ok(false);
            };
            let step_ctx = ctx.with_node(element);
            for predicate in &step.predicates {
                if !predicate.evaluate(&step_ctx)?.effective_boolean_value()? {
                    return Ok(false);
                }
            }
            current = element.parent();
        }

        Ok(!self.rooted || current.is_some_and(|node| node.kind() == NodeKind::Document))
    }
}

/// A child step with a name test and its predicates.
#[derive(Debug, Clone)]
struct PatternStep {
    /// The name the element has to have.
    test: NameTest,
    /// The predicates the element has to satisfy, evaluated on the projected tree.
    predicates: Vec<Program>,
}

impl PatternStep {
    /// The pattern step of the path step `ir`.
    fn new(ir: &Ir) -> Result<PatternStep, CompileError> {
        let Ir::Step { step } = ir else {
            return Err(CompileError::unsupported("pattern step"));
        };
        let (Axis::Child, NodeTest::Name(test) | NodeTest::Element(Some(test))) =
            (step.axis, &step.test)
        else {
            return Err(CompileError::unsupported("pattern step"));
        };
        let predicates = step
            .predicates
            .iter()
            .map(|predicate| {
                if predicate.is_boolean_valued() && !predicate.uses_position() {
                    Ok(Program::from_ir(predicate.clone()))
                } else {
                    Err(CompileError::unsupported("positional pattern predicate"))
                }
            })
            .collect::<Result<_, _>>()?;

        Ok(Self {
            test: test.clone(),
            predicates,
        })
    }
}

impl Step {
    /// The `descendant-or-self::node()` step `//` stands for.
    fn is_any_descendant(&self) -> bool {
        self.axis == Axis::DescendantOrSelf
            && matches!(self.test, NodeTest::AnyKind)
            && self.predicates.is_empty()
    }
}

impl Ir {
    /// Whether the predicate can never be a position, which a predicate with only the step element
    /// as focus item cannot evaluate.
    fn is_boolean_valued(&self) -> bool {
        match self {
            Ir::GeneralCompare { .. }
            | Ir::ValueCompare { .. }
            | Ir::NodeCompare { .. }
            | Ir::And { .. }
            | Ir::Or { .. }
            | Ir::Quantified { .. }
            | Ir::Step { .. }
            | Ir::InstanceOf { .. }
            | Ir::Castable { .. } => true,
            Ir::Call {
                function: FunctionRef::BuiltIn(function),
                ..
            } => matches!(
                function,
                BuiltIn::Not
                    | BuiltIn::Boolean
                    | BuiltIn::Exists
                    | BuiltIn::Empty
                    | BuiltIn::True
                    | BuiltIn::False
                    | BuiltIn::Contains
                    | BuiltIn::StartsWith
                    | BuiltIn::EndsWith
            ),
            Ir::Path { steps } => matches!(steps.last(), Some(Ir::Step { .. })),
            _ => false,
        }
    }

    /// Whether `position()` or `last()` is called with the focus of the expression itself, not inside the
    /// predicates of a nested step.
    fn uses_position(&self) -> bool {
        let position = matches!(
            self,
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Position | BuiltIn::Last),
                ..
            }
        );

        position || self.operands().into_iter().any(Ir::uses_position)
    }

    /// The direct operands of the expression, without the predicates of steps and filters.
    fn operands(&self) -> Vec<&Ir> {
        match self {
            Ir::Literal { .. }
            | Ir::Empty
            | Ir::ContextItem
            | Ir::Root
            | Ir::Var { .. }
            | Ir::Step { .. } => Vec::new(),
            Ir::Path { steps: items }
            | Ir::Sequence { items }
            | Ir::And { operands: items }
            | Ir::Or { operands: items }
            | Ir::Call { args: items, .. } => items.iter().collect(),
            Ir::Filter { base: a, .. }
            | Ir::Unary { expr: a, .. }
            | Ir::Cast { expr: a, .. }
            | Ir::Castable { expr: a, .. }
            | Ir::InstanceOf { expr: a, .. }
            | Ir::Treat { expr: a, .. } => vec![a],
            Ir::Range { from: a, to: b }
            | Ir::GeneralCompare {
                left: a, right: b, ..
            }
            | Ir::ValueCompare {
                left: a, right: b, ..
            }
            | Ir::NodeCompare {
                left: a, right: b, ..
            }
            | Ir::For {
                source: a, body: b, ..
            }
            | Ir::Quantified {
                source: a, test: b, ..
            } => vec![a, b],
            Ir::Arithmetic { head, tail } => once(&**head)
                .chain(tail.iter().map(|(_, operand)| operand))
                .collect(),
            Ir::Set { head, tail } => once(&**head)
                .chain(tail.iter().map(|(_, operand)| operand))
                .collect(),
            Ir::If {
                condition,
                then,
                otherwise,
            } => vec![condition, then, otherwise],
        }
    }
}
