//! Queries prepared for one pass.

use std::collections::{BTreeSet, HashMap};
use std::iter::{empty, once};

use crate::node::QName;
use crate::program::Program;

use super::accumulator::{AccumulatorId, AccumulatorPlan, RuleSplit, Split};
use super::evaluator::Evaluator;
use super::evaluator::PinScope;
use super::pattern::Pattern;
use super::projection::{Anchor, Globals, Projection, ProjectionClass, ProjectionSet};
use super::query::{Query, QueryId};

/// Queries prepared for one pass: what each needs from the document, when each expression can
/// be evaluated, and the accumulators of the streamable parts. `Send + Sync`, reusable for any
/// number of runs.
#[derive(Debug)]
pub struct QueryPlan {
    /// The document variables in evaluation order.
    variables: Vec<PlannedVariable>,
    /// The planned queries, indexed by [`QueryId`].
    queries: Vec<PlannedQuery>,
    /// The distinct patterns the queries use as context or exclusion, indexed by [`PatternId`].
    patterns: Vec<PlannedPattern>,
    /// The candidate queries by the local name of an element.
    index: QueryIndex,
    /// The queries without context pattern.
    document_queries: Vec<QueryId>,
    /// What all queries need from the document.
    pub(super) projections: ProjectionSet,
    /// The accumulators of the streamable parts.
    pub(super) accumulators: AccumulatorPlan,
}

impl QueryPlan {
    /// Plans `queries` with projection only: every expression runs on the nodes it reaches.
    #[must_use]
    pub fn new(queries: Vec<Query>) -> Self {
        Self::with_variables(Vec::new(), queries, false)
    }

    /// Plans `queries` with projection and accumulators: the streamable parts of each
    /// expression are computed while the document passes by and keep no nodes.
    #[must_use]
    pub fn with_accumulators(queries: Vec<Query>) -> Self {
        Self::with_variables(Vec::new(), queries, true)
    }

    /// Plans `queries` with document variables: each is evaluated once per document at the
    /// document node, in the given order (a variable may read the ones before it), and bound in
    /// every query and pattern that reads it. Programs must have declared all names at compile
    /// time. With `accumulators` the streamable parts of the queries and of the variables are
    /// computed while the document passes by.
    ///
    /// A variable that needs nothing of the instance is a constant, evaluated when a run first
    /// needs it. Every other variable, and every reader of one, is decided at the document end.
    #[must_use]
    pub fn with_variables(
        variables: Vec<(QName, Program)>,
        queries: Vec<Query>,
        accumulators: bool,
    ) -> Self {
        let mut globals = Globals::default();
        let mut projections = ProjectionSet::new();
        let mut plan = AccumulatorPlan::new();
        let mut planned_variables = Vec::new();
        for (name, program) in variables {
            let query = Query::new().with_expression(program.clone());
            let planned = PlannedQuery::new(
                &query,
                &Pattern::document(),
                (None, Vec::new()),
                (Anchor::Context, accumulators),
                (&mut projections, &mut plan, &globals),
            );
            globals.push(name.clone(), &program);
            planned_variables.push(PlannedVariable {
                name,
                query: planned,
                constant: globals.is_constant(planned_variables.len()),
            });
        }

        Self::plan(
            planned_variables,
            queries,
            accumulators,
            (globals, projections, plan),
        )
    }

    /// How precisely the nodes `query` needs are known, `None` for an unknown id.
    #[must_use]
    pub fn class(&self, query: QueryId) -> Option<ProjectionClass> {
        self.query(query).map(|planned| planned.class)
    }

    /// Whether parts of `expression` of `query` are computed by accumulators; always
    /// `Some(false)` for a plan from [`new`](Self::new), `None` for an unknown id or index.
    #[must_use]
    pub fn is_streamed(&self, query: QueryId, expression: usize) -> Option<bool> {
        self.query(query)?
            .expressions
            .get(expression)
            .map(|planned| planned.streamed)
    }

    /// A fresh evaluator for one pass, see [`Evaluator`].
    #[must_use]
    pub fn evaluator<H: Copy + Ord, T>(&self) -> Evaluator<'_, H, T> {
        Evaluator::new(self)
    }

    /// The document variable `index`, in evaluation order.
    pub(super) fn variable(&self, index: usize) -> Option<&PlannedVariable> {
        self.variables.get(index)
    }

    /// The document variables in evaluation order.
    pub(super) fn variables(&self) -> &[PlannedVariable] {
        &self.variables
    }

    pub(super) fn query(&self, query: QueryId) -> Option<&PlannedQuery> {
        self.queries.get(query.0)
    }

    pub(super) fn pattern(&self, pattern: PatternId) -> Option<&PlannedPattern> {
        self.patterns.get(pattern.0)
    }

    /// The queries whose context may match an element with the local name `local`, in query
    /// order.
    pub(super) fn candidates(&self, local: &str) -> &[QueryId] {
        self.index
            .by_name
            .get(local)
            .unwrap_or(&self.index.wildcard)
    }

    /// The queries without context pattern, in query order.
    pub(super) fn document_queries(&self) -> &[QueryId] {
        &self.document_queries
    }

    fn plan(
        variables: Vec<PlannedVariable>,
        queries: Vec<Query>,
        accumulators: bool,
        (globals, mut projections, mut plan): (Globals, ProjectionSet, AccumulatorPlan),
    ) -> Self {
        let mut planned = Vec::new();
        let mut patterns: Vec<PlannedPattern> = Vec::new();
        let mut index = QueryIndex::default();
        let mut document_queries = Vec::new();
        for (position, query) in queries.into_iter().enumerate() {
            let id = QueryId(position);
            let target = query.context.clone().unwrap_or_else(Pattern::document);
            let names = target.local_names();
            let excluding: Vec<&Pattern> = query
                .excluding
                .iter()
                .filter(|_| query.context.is_some())
                .filter(|pattern| overlap(&pattern.local_names(), &names))
                .collect();
            let earlier = excluding
                .iter()
                .filter(|pattern| pattern.has_predicates())
                .map(|pattern| pattern.projection(&globals).anchor())
                .max()
                .unwrap_or(Anchor::Context);
            let context = query
                .context
                .as_ref()
                .map(|pattern| PlannedPattern::intern(&mut patterns, pattern, &globals));
            let excluding_ids = excluding
                .into_iter()
                .map(|pattern| PlannedPattern::intern(&mut patterns, pattern, &globals))
                .collect();
            match &query.context {
                Some(pattern) => index.add(id, pattern),
                None => document_queries.push(id),
            }
            planned.push(PlannedQuery::new(
                &query,
                &target,
                (context, excluding_ids),
                (earlier, accumulators),
                (&mut projections, &mut plan, &globals),
            ));
        }
        index.finish();
        let contexts: Vec<PatternId> = planned.iter().filter_map(|query| query.context).collect();
        for (position, planned_pattern) in patterns.iter().enumerate() {
            let excluded = planned
                .iter()
                .any(|query| query.excluding.contains(&PatternId(position)));
            if excluded
                && planned_pattern.decide.is_some()
                && !contexts.contains(&PatternId(position))
            {
                projections.add_pattern(&planned_pattern.pattern, &globals);
            }
        }

        Self {
            variables,
            queries: planned,
            patterns,
            index,
            document_queries,
            projections,
            accumulators: plan,
        }
    }
}

/// Identifies an interned pattern of a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PatternId(usize);

/// An interned pattern and when its predicates can be decided.
#[derive(Debug)]
pub(super) struct PlannedPattern {
    /// The pattern.
    pub(super) pattern: Pattern,
    /// When the predicates can be decided, `None` if the pattern has none.
    pub(super) decide: Option<Anchor>,
    /// The document variables the predicates read, as positions in the plan.
    pub(super) variables: Vec<usize>,
}

impl PlannedPattern {
    /// The id of the first pattern of `patterns` equal to `pattern`, which is appended if none is.
    fn intern(
        patterns: &mut Vec<PlannedPattern>,
        pattern: &Pattern,
        globals: &Globals,
    ) -> PatternId {
        let known = patterns.iter().position(|known| known.pattern == *pattern);
        let position = known.unwrap_or_else(|| {
            patterns.push(PlannedPattern {
                decide: pattern
                    .has_predicates()
                    .then(|| pattern.projection(globals).anchor()),
                variables: positions(&pattern.variables(), globals),
                pattern: pattern.clone(),
            });

            patterns.len() - 1
        });

        PatternId(position)
    }
}

/// A query with the plans of its expressions.
#[derive(Debug)]
pub(super) struct PlannedQuery {
    /// The context pattern, `None` for the document node.
    pub(super) context: Option<PatternId>,
    /// The patterns whose elements are no context, in order.
    pub(super) excluding: Vec<PatternId>,
    /// The lets that are evaluated, in order.
    pub(super) lets: Vec<(QName, Program)>,
    /// The expressions with their own anchors, in the order of their indices.
    pub(super) expressions: Vec<PlannedExpression>,
    /// How precisely the nodes the query needs are known.
    pub(super) class: ProjectionClass,
    /// The document variables the lets, expressions and details read and no let of the query
    /// shadows, as positions in the plan.
    pub(super) variables: Vec<usize>,
    /// The part of `variables` the lets read: a failed one fails every expression.
    pub(super) let_variables: Vec<usize>,
}

impl PlannedQuery {
    /// Splits the expressions of `query`, followed by its details, with its lets.
    fn split(query: &Query, accumulators: bool) -> RuleSplit {
        let programs: Vec<Program> = query
            .expressions
            .iter()
            .chain(query.details.iter().map(|(_, detail)| detail))
            .cloned()
            .collect();

        if accumulators {
            RuleSplit::new(&query.lets, &programs)
        } else {
            RuleSplit::unsplit(&query.lets, &programs)
        }
    }

    /// The lets of `query` that are evaluated and their projections.
    fn evaluated_lets(
        query: &Query,
        split: &RuleSplit,
        globals: &Globals,
    ) -> (Vec<(QName, Program)>, Vec<Projection>) {
        let lets: Vec<(QName, Program)> = query
            .lets
            .iter()
            .enumerate()
            .filter(|&(index, _)| split.evaluates_let(index))
            .map(|(_, binding)| binding.clone())
            .collect();
        let projections = lets
            .iter()
            .enumerate()
            .map(|(position, (_, value))| {
                value.projection_in(lets.get(..position).unwrap_or_default(), globals)
            })
            .collect();

        (lets, projections)
    }

    /// Plans `query`, split into streamed and rest programs if `accumulators`, and registers its
    /// needs and accumulators for the context `target`. `earlier` is when the decisions of the
    /// excluding patterns that can match the same element are complete: an excluding pattern
    /// that reaches up holds this query's decision back, so its nodes have to stay until then.
    ///
    /// Every expression runs at its own anchor: the latest of what its rest program and its
    /// accumulators reach, what the lets reach (a failing let fails every expression) and the
    /// decision. The nodes of an expression are held until then only, the nodes of the lets
    /// until the latest expression.
    fn new(
        query: &Query,
        target: &Pattern,
        patterns: (Option<PatternId>, Vec<PatternId>),
        (earlier, accumulators): (Anchor, bool),
        (set, plan, globals): (&mut ProjectionSet, &mut AccumulatorPlan, &Globals),
    ) -> Self {
        let split = Self::split(query, accumulators);
        let (owners, detail_splits) = split.tests().split_at(query.expressions.len());
        let pattern = target.projection(globals);
        let decide = target.has_predicates().then(|| pattern.anchor());
        let deferred = earlier.max(decide.unwrap_or(Anchor::Context));
        let (lets, let_projections) = Self::evaluated_lets(query, &split, globals);
        let expression_projections: Vec<Projection> = owners
            .iter()
            .map(|test| test.rest().projection_in(&lets, globals))
            .collect();
        let details: Vec<(usize, &Split, Projection)> = query
            .details
            .iter()
            .zip(detail_splits)
            .filter(|((owner, _), _)| *owner < owners.len())
            .map(|((owner, _), test)| (*owner, test, test.rest().projection_in(&lets, globals)))
            .collect();
        let let_anchor = let_projections
            .iter()
            .map(Projection::anchor)
            .max()
            .unwrap_or(Anchor::Context);
        let class = let_projections
            .iter()
            .chain(&expression_projections)
            .chain(details.iter().map(|(_, _, projection)| projection))
            .map(Projection::class)
            .fold(pattern.class(), ProjectionClass::max);

        let mut register = |test: &Split| -> Vec<AccumulatorId> {
            test.accumulators()
                .iter()
                .map(|accumulator| plan.add(target, accumulator, set))
                .collect()
        };
        let expressions: Vec<PlannedExpression> = owners
            .iter()
            .zip(&expression_projections)
            .enumerate()
            .map(|(index, (test, projection))| {
                let owned: Vec<Part<'_>> = details
                    .iter()
                    .filter(|(owner, _, _)| *owner == index)
                    .map(|(_, detail, projection)| (*detail, projection, register(detail)))
                    .collect();

                let variables = read_variables(
                    &lets,
                    once(test).chain(owned.iter().map(|(detail, _, _)| *detail)),
                    globals,
                );

                PlannedExpression {
                    variables,
                    ..PlannedExpression::new(
                        &(test, projection, register(test)),
                        &owned,
                        (let_anchor, !lets.is_empty()),
                        deferred,
                    )
                }
            })
            .collect();
        let expressions_end = expressions
            .iter()
            .map(|expression| expression.anchor)
            .max()
            .unwrap_or(Anchor::Context);
        let context_end = expressions
            .iter()
            .filter(|expression| expression.pin.is_some())
            .map(|expression| expression.anchor)
            .max()
            .unwrap_or(Anchor::Context)
            .max(deferred);

        set.add(target, &pattern.hold_until(context_end));
        for projection in let_projections {
            set.add(target, &projection.hold_until(expressions_end));
        }
        for (projection, expression) in expression_projections.into_iter().zip(&expressions) {
            set.add(target, &projection.hold_until(expression.anchor));
        }
        for (owner, _, projection) in details {
            if let Some(expression) = expressions.get(owner) {
                set.add(target, &projection.hold_until(expression.anchor));
            }
        }

        let (context, excluding) = patterns;
        let let_variables = read_variables(&lets, empty(), globals);
        let variables = read_variables(&lets, split.tests().iter(), globals);

        Self {
            context,
            excluding,
            lets,
            expressions,
            class,
            variables,
            let_variables,
        }
    }
}

/// A document variable: its value is the one expression of its query, which has no context
/// pattern and no lets.
#[derive(Debug)]
pub(super) struct PlannedVariable {
    /// The name the readers bind the value to.
    pub(super) name: QName,
    /// The query that evaluates the value, `variables` are the variables it reads.
    pub(super) query: PlannedQuery,
    /// Whether the value needs nothing of the instance: evaluated when a run first needs it.
    /// Any other variable is evaluated at the document end.
    pub(super) constant: bool,
}

/// When one expression of a query is evaluated and what it needs from its context element.
#[derive(Debug)]
pub(super) struct PlannedExpression {
    /// The rest of the expression: what remains after the streamed parts became slots.
    pub(super) program: Program,
    /// When everything the rest, the accumulators and the lets of its query reach is complete.
    pub(super) anchor: Anchor,
    /// What a pending evaluation keeps of the context element, `None` if the expression does
    /// not read its context: it runs on the document node and the context element is not kept
    /// for it.
    pub(super) pin: Option<PinScope>,
    /// The accumulators the rest reads, in slot order.
    pub(super) slots: Vec<SlotRef>,
    /// Whether parts of the expression are computed by accumulators.
    pub(super) streamed: bool,
    /// The details the sink may ask for, in the order they were added.
    pub(super) details: Vec<PlannedDetail>,
    /// The document variables the rest and the details read and no let shadows, as positions in
    /// the plan: a failed one is the outcome of the expression.
    pub(super) variables: Vec<usize>,
}

/// A detail of an expression: evaluated only on demand.
#[derive(Debug)]
pub(super) struct PlannedDetail {
    /// The rest of the detail, as for [`PlannedExpression::program`].
    pub(super) program: Program,
    /// The accumulators the rest reads, in slot order.
    pub(super) slots: Vec<SlotRef>,
}

/// A test with its projection and the accumulators it reads.
type Part<'a> = (&'a Split, &'a Projection, Vec<AccumulatorId>);

impl PlannedExpression {
    /// Plans `owner` and its `details`, which read the accumulators of their parts and, if
    /// `lets` says so, the lets of their query, whose reach ends at the given anchor. What a
    /// detail reads is read by the expression: the anchor, the pin and the context freedom are
    /// the maximum over all of them.
    fn new(owner: &Part<'_>, details: &[Part<'_>], lets: (Anchor, bool), deferred: Anchor) -> Self {
        let (let_anchor, lets_evaluated) = lets;
        let parts: Vec<&Part<'_>> = once(owner).chain(details).collect();
        let context_free = parts
            .iter()
            .all(|(test, projection, _)| projection.needs_nothing() && !test.rest().calls_host())
            && !lets_evaluated;
        let class = parts
            .iter()
            .map(|(_, projection, _)| projection.class())
            .max();
        let pin = if context_free {
            None
        } else if class >= Some(ProjectionClass::Subtree) {
            Some(PinScope::Subtree)
        } else {
            Some(PinScope::Node)
        };
        let reach = parts
            .iter()
            .map(|(_, projection, _)| projection.anchor())
            .fold(let_anchor.max(deferred), Anchor::max);
        let slots = slot_refs(owner.0, &owner.2);
        let details: Vec<PlannedDetail> = details
            .iter()
            .map(|(test, _, ids)| PlannedDetail {
                program: test.rest().clone(),
                slots: slot_refs(test, ids),
            })
            .collect();
        let anchor = slots
            .iter()
            .chain(details.iter().flat_map(|detail| &detail.slots))
            .fold(reach, |anchor, slot| anchor.max(slot.anchor));

        Self {
            program: owner.0.rest().clone(),
            anchor,
            pin,
            slots,
            streamed: owner.0.is_streamed(),
            details,
            variables: Vec::new(),
        }
    }

    /// The accumulators the expression and its details read: the instances an evaluation waits
    /// for.
    pub(super) fn all_slots(&self) -> impl Iterator<Item = &SlotRef> {
        self.slots
            .iter()
            .chain(self.details.iter().flat_map(|detail| &detail.slots))
    }

    /// Whether the expression is evaluated once at the end of the document for all its matches:
    /// it does not read its context and everything it reads is document-wide.
    pub(super) fn fans_out(&self) -> bool {
        self.pin.is_none()
            && self.anchor == Anchor::DocumentEnd
            && self
                .all_slots()
                .all(|slot| slot.anchor == Anchor::DocumentEnd)
    }
}

/// An accumulator an expression reads and the scope its instance lives in.
#[derive(Debug, Clone, Copy)]
pub(super) struct SlotRef {
    /// The accumulator.
    pub(super) accumulator: AccumulatorId,
    /// The scope element of the instance relative to the query context.
    pub(super) anchor: Anchor,
}

/// The slots of the accumulators `ids` of `test`.
fn slot_refs(test: &Split, ids: &[AccumulatorId]) -> Vec<SlotRef> {
    test.accumulators()
        .iter()
        .zip(ids)
        .map(|(accumulator, &id)| SlotRef {
            accumulator: id,
            anchor: accumulator.anchor(),
        })
        .collect()
}

/// The positions in the plan of the document variables the `lets` and the rests of `tests` of a
/// query read: a let shadows a variable of its name for the tests and the lets behind it, but not
/// for a function the program calls, which reads the global.
fn read_variables<'a>(
    lets: &[(QName, Program)],
    tests: impl Iterator<Item = &'a Split>,
    globals: &Globals,
) -> Vec<usize> {
    let reads = |program: &Program, shadowing: &[(QName, Program)]| -> Vec<QName> {
        let free = program.variables();
        let called = program.called_globals();

        free.into_iter()
            .filter(|name| {
                called.contains(name) || shadowing.iter().all(|(shadowed, _)| shadowed != name)
            })
            .collect()
    };
    let mut names: BTreeSet<QName> = BTreeSet::new();
    for (position, (_, value)) in lets.iter().enumerate() {
        names.extend(reads(value, lets.get(..position).unwrap_or_default()));
    }
    for test in tests {
        names.extend(reads(test.rest(), lets));
    }

    positions(&names, globals)
}

/// The positions in the plan of the variables `names`; a name that is no variable of the plan is
/// left out, it is bound by the host.
fn positions(names: &BTreeSet<QName>, globals: &Globals) -> Vec<usize> {
    let mut positions: Vec<usize> = names
        .iter()
        .filter_map(|name| globals.index_of(name))
        .collect();
    positions.sort_unstable();

    positions
}

/// The queries by the local name of their context.
#[derive(Debug, Default)]
struct QueryIndex {
    /// The queries whose context names the local name, with the wildcard ones merged in.
    by_name: HashMap<String, Vec<QueryId>>,
    /// The queries whose context can match any local name.
    wildcard: Vec<QueryId>,
}

impl QueryIndex {
    /// Lists `query` under the local name of every alternative of its context.
    fn add(&mut self, query: QueryId, context: &Pattern) {
        for name in context.local_names() {
            let bucket = match name {
                Some(name) => self.by_name.entry(name.to_owned()).or_default(),
                None => &mut self.wildcard,
            };
            if bucket.last() != Some(&query) {
                bucket.push(query);
            }
        }
    }

    /// Merges the wildcard queries into every named list, once for the whole plan.
    fn finish(&mut self) {
        for queries in self.by_name.values_mut() {
            queries.extend_from_slice(&self.wildcard);
            queries.sort_unstable();
            queries.dedup();
        }
    }
}

/// Whether two patterns can match the same element, judged by their local names.
fn overlap(left: &[Option<&str>], right: &[Option<&str>]) -> bool {
    left.iter()
        .any(|a| right.iter().any(|b| a.is_none() || b.is_none() || a == b))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use crate::program::{FunctionSignatures, Program, StaticContext};
    use crate::{
        Expr, FunctionBody, FunctionDefinition, FunctionLibrary, FunctionResult, FunctionValue,
        FunctionVariable, QName, FN_NAMESPACE,
    };

    use super::super::projection::Anchor;
    use super::super::{Content, Hold, Need, Pattern, PinScope, Query, QueryId};
    use super::QueryPlan;

    /// Declares `document#1`.
    struct Documents;

    impl FunctionSignatures for Documents {
        fn has_function(&self, name: &QName, arity: usize) -> bool {
            *name == QName::new(FN_NAMESPACE, "document") && arity == 1
        }
    }

    #[test]
    fn host_calls_keep_their_context() -> Result<(), Box<dyn Error>> {
        let ctx = StaticContext::new().resolver(&Documents);
        let context = Pattern::compile(&Expr::parse("//line")?, &ctx)?;
        let test = Program::compile(&Expr::parse("count(document('x')//enumeration) > 1")?, &ctx)?;
        let plan = QueryPlan::with_accumulators(vec![Query::new()
            .with_context(context)
            .with_expression(test)]);
        let pin = plan
            .query(QueryId(0))
            .and_then(|query| query.expressions.first())
            .map(|expression| expression.pin);

        assert_eq!(pin, Some(Some(PinScope::Node)));

        Ok(())
    }

    #[test]
    fn details_extend_the_anchor_and_pin() -> Result<(), Box<dyn Error>> {
        let ctx = StaticContext::new();
        let context = Pattern::compile(&Expr::parse("//a")?, &ctx)?;
        let read = Program::compile(&Expr::parse("../@x")?, &ctx)?;
        let constant = Program::compile(&Expr::parse("true()")?, &ctx)?;
        let query = Query::new().with_context(context);
        let alone = QueryPlan::new(vec![query.clone().with_expression(read.clone())]);
        let owned = QueryPlan::new(vec![query.with_expression(constant).with_detail(0, read)]);
        let planned = |plan: &QueryPlan| {
            plan.query(QueryId(0))
                .and_then(|query| query.expressions.first())
                .map(|expression| (expression.anchor, expression.pin))
        };

        assert_ne!(planned(&alone), None);
        assert_eq!(planned(&owned), planned(&alone));

        Ok(())
    }

    #[test]
    fn a_document_end_variable_anchors_its_atomic_user_at_the_end() -> Result<(), Box<dyn Error>> {
        let name = QName::local("e");
        let ctx = StaticContext::new().variable(name.clone());
        let context = Pattern::compile(&Expr::parse("//a")?, &ctx)?;
        let user = Program::compile(&Expr::parse("@x = $e")?, &ctx)?;
        let anchor = |value: &str| -> Result<Option<Anchor>, Box<dyn Error>> {
            let value = Program::compile(&Expr::parse(value)?, &ctx)?;
            let query = Query::new()
                .with_context(context.clone())
                .with_expression(user.clone());
            let plan = QueryPlan::with_variables(vec![(name.clone(), value)], vec![query], false);

            Ok(plan
                .query(QueryId(0))
                .and_then(|query| query.expressions.first())
                .map(|expression| expression.anchor))
        };

        assert_eq!(anchor("3")?, Some(Anchor::Context));
        assert_eq!(anchor("count(/r/a)")?, Some(Anchor::DocumentEnd));

        Ok(())
    }

    #[test]
    fn excluded_patterns_are_interned_once() -> Result<(), Box<dyn Error>> {
        let ctx = StaticContext::new();
        let first = Pattern::compile(&Expr::parse("//b[@x]")?, &ctx)?;
        let any = Pattern::compile(&Expr::parse("//b")?, &ctx)?;
        let queries = (0..3)
            .map(|_| {
                Query::new()
                    .with_context(any.clone())
                    .excluding(first.clone())
            })
            .chain([Query::new().with_context(first.clone())])
            .collect();
        let plan = QueryPlan::new(queries);

        assert_eq!(plan.patterns.len(), 2);
        assert_eq!(plan.candidates("b").len(), 4);
        assert!(plan.document_queries().is_empty());

        Ok(())
    }

    #[test]
    fn exclusions_without_a_shared_name_are_dropped() -> Result<(), Box<dyn Error>> {
        let ctx = StaticContext::new();
        let context = Pattern::compile(&Expr::parse("//c")?, &ctx)?;
        let other = Pattern::compile(&Expr::parse("//b[../../@y]")?, &ctx)?;
        let plan = QueryPlan::new(vec![Query::new().with_context(context).excluding(other)]);
        let mut evaluator = plan.evaluator::<usize, ()>();

        assert_eq!(plan.patterns.len(), 1);
        let _ = evaluator.open(&QName::local("r"));
        assert_eq!(
            evaluator.open(&QName::local("c")),
            Need::Keep {
                content: Content::Element,
                hold: Some(Hold::Up(0))
            }
        );

        Ok(())
    }

    #[test]
    fn function_classes() -> Result<(), Box<dyn Error>> {
        let select = |expr: &str| FunctionBody {
            variables: Vec::new(),
            result: FunctionResult::Sequence(expr.into()),
        };
        let function = |name: &str, param: &str, body: FunctionBody| FunctionDefinition {
            name: QName::new("urn:test:u", name),
            params: vec![(QName::local(param), None)],
            result: None,
            body,
            namespaces: Vec::new(),
        };
        // `xr:checkIBAN` of XRechnung 2.6.0, copied from the XRechnung Schematron rules
        // `src/validation/schematron/ubl/XRechnung-UBL-validation.sch` of
        // `itplr-kosit/xrechnung-schematron`, license Apache 2.0.
        let check_iban = FunctionDefinition {
            name: QName::new("xrechnung", "checkIBAN"),
            params: vec![(QName::local("iban"), Some("xs:string".into()))],
            result: Some("xs:boolean".into()),
            body: FunctionBody {
                variables: vec![FunctionVariable {
                    name: QName::local("normalizedIban"),
                    type_: None,
                    value: FunctionValue::Select(
                        r"normalize-space(replace($iban, '([\s])', ''))".into(),
                    ),
                }],
                result: FunctionResult::Sequence(
                    "matches($normalizedIban, $XR-IBAN-REGEX) and xs:integer(string-join(for $cp in string-to-codepoints(concat(substring($normalizedIban,5),upper-case(substring($normalizedIban,1,2)),substring($normalizedIban,3,2))) return (if($cp > 64) then string($cp - 55) else string($cp - 48)),'')) mod 97 = 1".into(),
                ),
            },
            namespaces: Vec::new(),
        };
        let definitions = vec![
            function(
                "decimalOrZero",
                "element",
                select("if (boolean($element)) then xs:decimal($element) else 0"),
            ),
            check_iban,
            function("attribute", "n", select("$n/@x")),
            function("length", "n", select("string-length($n)")),
            function(
                "chain",
                "n",
                select("if (exists($n/a)) then 1 + u:chain($n/a) else 0"),
            ),
            function("forward", "n", select("u:length($n)")),
            function("early", "n", select("u:late($n) + 1")),
            function("late", "n", select("string-length($n)")),
        ];
        let ctx = StaticContext::new()
            .namespace("u", "urn:test:u")
            .variable(QName::local("XR-IBAN-REGEX"));
        let library = FunctionLibrary::compile(definitions, &ctx)?;
        let atomic = |namespace: &str, name: &str, arity: usize| {
            let index = library.lookup(&QName::new(namespace, name), arity);

            index.map(|index| library.is_atomic(index))
        };

        assert_eq!(atomic("urn:test:u", "decimalOrZero", 1), Some(false));
        assert_eq!(atomic("xrechnung", "checkIBAN", 1), Some(true));
        assert_eq!(atomic("urn:test:u", "attribute", 1), Some(false));
        assert_eq!(atomic("urn:test:u", "length", 1), Some(true));
        assert_eq!(atomic("urn:test:u", "chain", 1), Some(false));
        assert_eq!(atomic("urn:test:u", "forward", 1), Some(true));
        assert_eq!(atomic("urn:test:u", "early", 1), Some(true));

        Ok(())
    }

    #[test]
    fn query_plan_is_send_and_sync() {
        fn shared<T: Send + Sync>() {}
        shared::<QueryPlan>();
    }
}
