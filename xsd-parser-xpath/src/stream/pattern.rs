//! Match patterns for rule contexts.

use std::borrow::Borrow;
use std::collections::BTreeSet;
use std::slice::from_ref;

use crate::ast::Expr;
use crate::node::{NameRef, NodeKind, QName, XNode};
use crate::program::{
    Axis, BuiltIn, CompareOp, CompileError, DynamicContext, FunctionRef, Ir, NameTest,
    NamespaceTest, NodeTest, Program, SetOp, StaticContext, Step,
};
use crate::value::{AtomicValue, EvalError};

use super::projection::{Content, Globals, Need, NeedStep, Projection, ProjectionClass, Start};

/// A match pattern: the context of a rule.
///
/// The supported shape is a path of child steps with name tests, optionally starting with `/` or
/// `//`, whose steps may carry predicates, for example `/rsm:I/ram:L` or
/// `//ram:T[@c = ../../ram:C]`. A relative pattern matches anywhere like in XSLT, `|` joins
/// alternatives. A parenthesized union followed by predicates or steps, `(A | B)[p]` or
/// `(A | B)/C`, is distributed onto its alternatives.
///
/// The name steps are matched against the names of the open elements, without a tree
/// ([`matches`](Self::matches)). Only a pattern with predicates needs the tree
/// ([`evaluate`](Self::evaluate)).
#[derive(Debug, Clone, PartialEq)]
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
        Alternative::collect(&Ir::compile(ast, ctx)?, &mut alternatives)?;

        Ok(Pattern { alternatives })
    }

    /// Whether the name steps match the elements `open`, outermost first, the element being
    /// tested last. Predicates are not looked at.
    #[must_use]
    pub fn matches<TName>(&self, open: &[TName]) -> bool
    where
        TName: Borrow<QName>,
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
    pub fn evaluate<'a, TNode>(&self, ctx: &DynamicContext<'a, TNode>) -> Result<bool, EvalError>
    where
        TNode: XNode<'a>,
    {
        let node = ctx.context_node();
        let mut error = None;
        for alternative in &self.alternatives {
            match alternative.evaluate(node, ctx) {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(failure) => error = error.or(Some(failure)),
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
    ///
    /// A leaf guard on the last step of an alternative (see [`PatternStep::leaf_projection`])
    /// replaces the needs of that step: the matched element keeps only its own text.
    #[must_use]
    pub(crate) fn projection(&self, globals: &Globals) -> Projection {
        let leaves: Vec<_> = self
            .alternatives
            .iter()
            .map(|alternative| {
                alternative
                    .steps
                    .last()
                    .and_then(|step| step.leaf_projection(globals))
            })
            .collect();
        let content = if leaves.iter().any(Option::is_some) {
            Content::OwnText
        } else {
            Content::Element
        };

        let element = Need {
            start: Start::Context { up: 0 },
            steps: Vec::new(),
            content,
        };

        let mut projection = Projection::new(vec![element], ProjectionClass::Bounded);
        for (alternative, leaf) in self.alternatives.iter().zip(leaves) {
            for (levels, step) in alternative.steps.iter().rev().enumerate() {
                match (levels, &leaf) {
                    (0, Some(leaf)) => projection.merge(leaf.clone()),
                    _ => {
                        for predicate in &step.predicates {
                            let mut needs = predicate.projection_in(&[], globals);
                            needs.shift(levels);
                            projection.merge(needs);
                        }
                    }
                }
            }
        }

        projection
    }

    /// The variables the predicates of the pattern read.
    pub(crate) fn variables(&self) -> BTreeSet<QName> {
        self.alternatives
            .iter()
            .flat_map(|alternative| &alternative.steps)
            .flat_map(|step| &step.predicates)
            .flat_map(Program::variables)
            .collect()
    }

    /// The document node as a context: an alternative from the document node without steps,
    /// so needs and accumulators of a query without context pattern register at the root.
    pub(crate) fn document() -> Self {
        Self {
            alternatives: vec![Alternative {
                rooted: true,
                steps: Vec::new(),
            }],
        }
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
#[derive(Debug, Clone, PartialEq)]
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
            Ir::Filter { base, predicates } => {
                let first = alternatives.len();
                Self::collect(base, alternatives)?;
                for alternative in &mut alternatives[first..] {
                    let Some(last) = alternative.steps.last_mut() else {
                        return Err(CompileError::unsupported("pattern"));
                    };

                    last.predicates.extend(PatternStep::predicates(predicates)?);
                }

                Ok(())
            }

            Ir::Path { steps }
                if matches!(steps.first(), Some(Ir::Set { .. } | Ir::Filter { .. })) =>
            {
                let [head, rest @ ..] = steps.as_slice() else {
                    return Err(CompileError::unsupported("pattern"));
                };

                let first = alternatives.len();
                Self::collect(head, alternatives)?;
                let rest = rest
                    .iter()
                    .map(PatternStep::new)
                    .collect::<Result<Vec<_>, _>>()?;
                for alternative in &mut alternatives[first..] {
                    alternative.steps.extend(rest.iter().cloned());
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

    fn matches<TName>(&self, open: &[TName]) -> bool
    where
        TName: Borrow<QName>,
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

    /// Whether the pattern matches `node` on the tree: the steps from the last one up through the
    /// ancestors, with the predicates evaluated on each matched element.
    fn evaluate<'a, TNode>(
        &self,
        node: TNode,
        ctx: &DynamicContext<'a, TNode>,
    ) -> Result<bool, EvalError>
    where
        TNode: XNode<'a>,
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
#[derive(Debug, Clone, PartialEq)]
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

        Ok(Self {
            test: test.clone(),
            predicates: Self::predicates(&step.predicates)?,
        })
    }

    /// The programs of the predicates `irs`, which must not depend on the position.
    fn predicates(irs: &[Ir]) -> Result<Vec<Program>, CompileError> {
        irs.iter()
            .map(|predicate| {
                if predicate.is_boolean_valued() && !predicate.uses_position() {
                    Ok(Program::from_ir(predicate.clone()))
                } else {
                    Err(CompileError::unsupported("positional pattern predicate"))
                }
            })
            .collect()
    }

    /// The needs of the predicates of the last step if one of them says the element has no
    /// child element (`not(*)`, see [`Ir::is_leaf_test`]) and the others still can be analysed for a
    /// leaf: an element with a child never matches, so the leaf test itself is not analysed and
    /// the needs below the element drop out. `None` if there is no such predicate or the
    /// remaining needs do not allow it, the step is analysed as it is then.
    fn leaf_projection(&self, globals: &Globals) -> Option<Projection> {
        let operands: Vec<Vec<&Ir>> = self
            .predicates
            .iter()
            .map(|predicate| {
                let mut operands = Vec::new();
                predicate.ir().conjuncts(&mut operands);

                operands
            })
            .collect();
        if !operands.iter().flatten().any(|ir| ir.is_leaf_test()) {
            return None;
        }

        let mut reduced = Projection::new(Vec::new(), ProjectionClass::Bounded);
        for operands in operands {
            let mut rest: Vec<Ir> = operands
                .into_iter()
                .filter(|ir| !ir.is_leaf_test())
                .cloned()
                .collect();
            let ir = match rest.len() {
                0 => continue,
                1 => rest.remove(0),
                _ => Ir::And { operands: rest },
            };

            reduced.merge(Program::from_ir(ir).projection_in(&[], globals));
        }

        reduced.leaf_only()
    }
}

impl Ir {
    /// The operands of the `and` chain `self`, nested chains flattened; `self` if it is none.
    fn conjuncts<'a>(&'a self, operands: &mut Vec<&'a Ir>) {
        match self {
            Ir::And { operands: nested } => {
                for operand in nested {
                    operand.conjuncts(operands);
                }
            }
            other => operands.push(other),
        }
    }

    /// Whether `self` is true exactly if the context element has no child element: `not(E)`,
    /// `empty(E)`, `not(exists(E))`, `count(E) = 0` or `count(E) eq 0` (either operand order)
    /// for `E` one of `*`, `child::*`, `./*`, `element()`.
    fn is_leaf_test(&self) -> bool {
        match self {
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Empty),
                args,
            } => matches!(args.as_slice(), [arg] if arg.is_child_elements()),
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Not),
                args,
            } => match args.as_slice() {
                [Ir::Call {
                    function: FunctionRef::BuiltIn(BuiltIn::Exists),
                    args,
                }] => matches!(args.as_slice(), [arg] if arg.is_child_elements()),
                [arg] => arg.is_child_elements(),
                _ => false,
            },
            Ir::GeneralCompare {
                op: CompareOp::Eq,
                left,
                right,
            }
            | Ir::ValueCompare {
                op: CompareOp::Eq,
                left,
                right,
            } => left.counts_zero(right) || right.counts_zero(left),
            _ => false,
        }
    }

    /// Whether `self` is `count(E)` for the children of the context element and `zero` is `0`.
    fn counts_zero(&self, zero: &Ir) -> bool {
        let Ir::Call {
            function: FunctionRef::BuiltIn(BuiltIn::Count),
            args,
        } = self
        else {
            return false;
        };

        matches!(args.as_slice(), [arg] if arg.is_child_elements())
            && matches!(
                zero,
                Ir::Literal {
                    value: AtomicValue::Integer(0)
                }
            )
    }

    /// Whether `self` selects every child element of the context element: a child step with a
    /// name test that matches any name, or `element()`, without predicates, optionally behind
    /// `.`.
    fn is_child_elements(&self) -> bool {
        match self {
            Ir::Step { step } => {
                step.axis == Axis::Child
                    && step.predicates.is_empty()
                    && matches!(
                        &step.test,
                        NodeTest::Element(None)
                            | NodeTest::Name(NameTest {
                                namespace: NamespaceTest::Any,
                                local: None
                            })
                    )
            }
            Ir::Path { steps } => {
                matches!(steps.as_slice(), [Ir::ContextItem, step] if step.is_child_elements())
            }
            _ => false,
        }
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

#[cfg(test)]
mod tests {
    use std::error::Error;

    use crate::{CompileError, Expr, StaticContext};

    use super::super::projection::{Anchor, Globals, ProjectionClass};
    use super::Pattern;

    #[test]
    fn pattern_anchors_follow_their_predicates() -> Result<(), Box<dyn Error>> {
        let p = pattern("//ram:T[@c = ../../ram:C]")?;

        assert_eq!(
            p.projection(&Globals::default()).anchor(),
            Anchor::Ancestor(2)
        );
        assert_eq!(
            pattern("//ram:S[ram:K = 'x']/ram:T")?
                .projection(&Globals::default())
                .anchor(),
            Anchor::Ancestor(1)
        );
        assert_eq!(
            p.projection(&Globals::default()).class(),
            ProjectionClass::Bounded
        );

        Ok(())
    }

    #[test]
    fn a_leaf_guard_on_the_last_step_keeps_only_the_own_text() -> Result<(), Box<dyn Error>> {
        let leaf = [". ~"];
        let cases: [(&str, &[&str], Anchor); 18] = [
            (
                "//*[not(*) and not(normalize-space())]",
                &leaf,
                Anchor::Context,
            ),
            (
                "//*[not(normalize-space()) and not(*)]",
                &leaf,
                Anchor::Context,
            ),
            (
                "//*[not(*)][not(normalize-space())]",
                &leaf,
                Anchor::Context,
            ),
            ("//*[not(child::*)]", &leaf, Anchor::Context),
            ("//*[not(./*)]", &leaf, Anchor::Context),
            ("//*[not(element())]", &leaf, Anchor::Context),
            ("//*[empty(*)]", &leaf, Anchor::Context),
            ("//*[not(exists(*))]", &leaf, Anchor::Context),
            ("//*[count(*) = 0]", &leaf, Anchor::Context),
            ("//*[0 eq count(*)]", &leaf, Anchor::Context),
            ("//*[not(*) and .//x]", &leaf, Anchor::Context),
            ("//*[not(*) and ./x = 1]", &leaf, Anchor::Context),
            ("//*[not(*) and x//y]", &leaf, Anchor::Context),
            ("//*[not(*)][@a]", &[". ~", ". "], Anchor::Context),
            ("//*[@a and @b and not(*)]", &[". ~", ". "], Anchor::Context),
            (
                "//*[not(*) and name() = 'e']",
                &[". ~", ". "],
                Anchor::Context,
            ),
            ("//*[not(*) and text()]", &leaf, Anchor::Context),
            (
                "//*[not(*) and ../x = 'a']",
                &[". ~", "../x ="],
                Anchor::Ancestor(1),
            ),
        ];

        for (expr, needs, anchor) in cases {
            let p = pattern(expr)?.projection(&Globals::default());

            assert_eq!(p.render(), needs, "{expr}");
            assert_eq!(p.anchor(), anchor, "{expr}");
            assert_eq!(p.class(), ProjectionClass::Bounded, "{expr}");
        }

        Ok(())
    }

    #[test]
    fn forms_the_guard_does_not_cover_keep_their_needs() -> Result<(), Box<dyn Error>> {
        let subtree = [". ", ". ="];
        let cases: [(&str, &[&str], ProjectionClass); 9] = [
            ("//*[not(*) or @a]", &subtree, ProjectionClass::Subtree),
            ("//*[not(not(*))]", &subtree, ProjectionClass::Subtree),
            ("//*[not(*[@a])]", &subtree, ProjectionClass::Subtree),
            ("//*[not(node())]", &subtree, ProjectionClass::Subtree),
            ("//*[count(*) < 1]", &subtree, ProjectionClass::Subtree),
            ("//*[not(*) and node()]", &subtree, ProjectionClass::Subtree),
            ("//a[not(*)]/b", &[". ", ".. ="], ProjectionClass::Subtree),
            (
                "//*[not(*) and following-sibling::x]",
                &[". ", "/ ="],
                ProjectionClass::Document,
            ),
            (
                "//*[not(*) and preceding::x]",
                &[". ", "/ ="],
                ProjectionClass::Document,
            ),
        ];

        for (expr, needs, class) in cases {
            let p = pattern(expr)?.projection(&Globals::default());

            assert_eq!(p.render(), needs, "{expr}");
            assert_eq!(p.class(), class, "{expr}");
        }

        Ok(())
    }

    #[test]
    fn positional_and_non_element_steps_are_not_patterns() -> Result<(), Box<dyn Error>> {
        for (expr, construct) in [
            ("//*[not(*)][1]", "positional pattern predicate"),
            (
                "//*[position() = 1 and not(*)]",
                "positional pattern predicate",
            ),
            ("//*[not(*)][last()]", "positional pattern predicate"),
            ("//text()[not(*)]", "pattern step"),
            ("//@a[not(*)]", "pattern step"),
        ] {
            let result = Pattern::compile(&Expr::parse(expr)?, &static_context());

            assert!(
                matches!(
                    result,
                    Err(CompileError::Unsupported { construct: found }) if found == construct
                ),
                "{expr}: {result:?}"
            );
        }

        Ok(())
    }

    fn pattern(expr: &str) -> Result<Pattern, Box<dyn Error>> {
        Ok(Pattern::compile(&Expr::parse(expr)?, &static_context())?)
    }

    fn static_context() -> StaticContext<'static> {
        StaticContext::new().namespace("ram", "urn:ram")
    }
}
