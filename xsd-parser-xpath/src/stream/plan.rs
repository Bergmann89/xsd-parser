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
        let mut planner = Planner::new(accumulators);
        for (name, program) in variables {
            planner.variable(name, &program);
        }

        planner.plan(queries)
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
            .map(|planned| !planned.slots.is_empty())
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
    pub(super) fn document_queries(&self) -> impl Iterator<Item = QueryId> + '_ {
        let planned = self.queries.iter().enumerate();

        planned
            .filter(|(_, query)| query.context.is_none())
            .map(|(position, _)| QueryId(position))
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

/// Plans the variables and queries of a [`QueryPlan`] one after the other: what each needs from
/// the document and the accumulators of its streamable parts.
struct Planner {
    /// The document variables planned so far.
    globals: Globals,
    /// What the planned queries need from the document.
    projections: ProjectionSet,
    /// The accumulators of the streamable parts.
    accumulators: AccumulatorPlan,
    /// Whether the streamable parts are computed by accumulators.
    stream: bool,
    /// The document variables planned so far, in evaluation order.
    variables: Vec<PlannedVariable>,
    /// The distinct patterns of the queries planned so far.
    patterns: Vec<PlannedPattern>,
    /// The candidate queries by the local name of an element.
    index: QueryIndex,
}

impl Planner {
    fn new(stream: bool) -> Self {
        Self {
            globals: Globals::default(),
            projections: ProjectionSet::new(),
            accumulators: AccumulatorPlan::new(),
            stream,
            variables: Vec::new(),
            patterns: Vec::new(),
            index: QueryIndex::default(),
        }
    }

    /// Plans the document variable `name`, which the variables and queries planned after it may
    /// read.
    fn variable(&mut self, name: QName, program: &Program) {
        let query = self.query(&Query::new().with_expression(program.clone()));
        self.globals.push(name.clone(), program);
        self.variables.push(PlannedVariable {
            name,
            query,
            constant: self.globals.is_constant(self.variables.len()),
        });
    }

    /// Plans `queries` and what they need together.
    fn plan(mut self, queries: Vec<Query>) -> QueryPlan {
        let mut planned = Vec::new();
        for (position, query) in queries.into_iter().enumerate() {
            if let Some(pattern) = &query.context {
                self.index.add(QueryId(position), pattern);
            }
            planned.push(self.query(&query));
        }
        self.index.finish();
        for (position, planned_pattern) in self.patterns.iter().enumerate() {
            let id = Some(PatternId(position));
            let excluded = planned
                .iter()
                .any(|query| query.excluding.contains(&PatternId(position)));
            if excluded
                && planned_pattern.decide.is_some()
                && !planned.iter().any(|query| query.context == id)
            {
                self.projections
                    .add_pattern(&planned_pattern.pattern, &self.globals);
            }
        }

        QueryPlan {
            variables: self.variables,
            queries: planned,
            patterns: self.patterns,
            index: self.index,
            projections: self.projections,
            accumulators: self.accumulators,
        }
    }

    /// Plans `query` with its context and excluding patterns interned.
    fn query(&mut self, query: &Query) -> PlannedQuery {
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
            .map(|pattern| pattern.projection(&self.globals).anchor())
            .max()
            .unwrap_or(Anchor::Context);
        let context = query.context.as_ref().map(|pattern| self.intern(pattern));
        let excluding = excluding
            .into_iter()
            .map(|pattern| self.intern(pattern))
            .collect();

        PlannedQuery {
            context,
            excluding,
            ..self.expressions(query, &target, earlier)
        }
    }

    /// The id of the first pattern equal to `pattern`, which is appended if none is.
    fn intern(&mut self, pattern: &Pattern) -> PatternId {
        let known = self
            .patterns
            .iter()
            .position(|known| known.pattern == *pattern);
        let position = known.unwrap_or_else(|| {
            self.patterns.push(PlannedPattern {
                decide: pattern
                    .has_predicates()
                    .then(|| pattern.projection(&self.globals).anchor()),
                variables: positions(&pattern.variables(), &self.globals),
                pattern: pattern.clone(),
            });

            self.patterns.len() - 1
        });

        PatternId(position)
    }

    /// Plans the lets and expressions of `query`, split into streamed and rest programs if
    /// `stream`, and registers its needs and accumulators for the context `target`. `earlier` is
    /// when the decisions of the excluding patterns that can match the same element are
    /// complete: an excluding pattern that reaches up holds this query's decision back, so its
    /// nodes have to stay until then.
    ///
    /// Every expression runs at its own anchor: the latest of what its rest program and its
    /// accumulators reach, what the lets reach (a failing let fails every expression) and the
    /// decision. The nodes of an expression are held until then only, the nodes of the lets
    /// until the latest expression. The context and the excluding patterns are left unset.
    fn expressions(&mut self, query: &Query, target: &Pattern, earlier: Anchor) -> PlannedQuery {
        let split = self.split(query);
        let lets = split.lets();
        let let_projections: Vec<Projection> = lets
            .iter()
            .enumerate()
            .map(|(position, (_, value))| {
                value.projection_in(lets.get(..position).unwrap_or_default(), &self.globals)
            })
            .collect();
        let pattern = target.projection(&self.globals);
        let decide = target.has_predicates().then(|| pattern.anchor());
        let deferred = earlier.max(decide.unwrap_or(Anchor::Context));
        let let_anchor = let_projections.iter().map(Projection::anchor).max();

        let mut tests = split.tests().iter();
        let mut groups: Vec<(Part<'_>, Vec<Part<'_>>)> = Vec::new();
        for expression in &query.expressions {
            let Some(owner) = tests.next() else {
                break;
            };
            let details = tests
                .by_ref()
                .take(expression.details.len())
                .map(|test| self.part(test, target, lets))
                .collect();
            groups.push((self.part(owner, target, lets), details));
        }
        let class = let_projections
            .iter()
            .chain(
                groups
                    .iter()
                    .flat_map(|(owner, details)| once(owner).chain(details))
                    .map(|part| &part.projection),
            )
            .map(Projection::class)
            .fold(pattern.class(), ProjectionClass::max);
        let expressions: Vec<PlannedExpression> = groups
            .iter()
            .map(|(owner, details)| {
                let tests = once(owner.split).chain(details.iter().map(|detail| detail.split));

                PlannedExpression {
                    variables: read_variables(lets, tests, &self.globals),
                    ..PlannedExpression::new(owner, details, let_anchor, deferred)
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

        self.projections
            .add(target, &pattern.hold_until(context_end));
        for projection in let_projections {
            self.projections
                .add(target, &projection.hold_until(expressions_end));
        }
        for ((owner, details), expression) in groups.into_iter().zip(&expressions) {
            for part in once(owner).chain(details) {
                self.projections
                    .add(target, &part.projection.hold_until(expression.anchor));
            }
        }

        PlannedQuery {
            context: None,
            excluding: Vec::new(),
            lets: lets.to_vec(),
            expressions,
            class,
            variables: read_variables(lets, split.tests().iter(), &self.globals),
            let_variables: read_variables(lets, empty(), &self.globals),
        }
    }

    /// Splits the expressions of `query`, followed by their details, with its lets.
    fn split(&self, query: &Query) -> RuleSplit {
        let programs: Vec<Program> = query
            .expressions
            .iter()
            .flat_map(|expression| once(&expression.program).chain(&expression.details))
            .cloned()
            .collect();

        if self.stream {
            RuleSplit::new(&query.lets, &programs)
        } else {
            RuleSplit::unsplit(&query.lets, &programs)
        }
    }

    /// `test` with its projection, whose accumulators are registered for the context `target`.
    fn part<'a>(
        &mut self,
        test: &'a Split,
        target: &Pattern,
        lets: &[(QName, Program)],
    ) -> Part<'a> {
        let accumulators = test
            .accumulators()
            .iter()
            .map(|accumulator| {
                self.accumulators
                    .add(target, accumulator, &mut self.projections)
            })
            .collect();

        Part {
            split: test,
            projection: test.rest().projection_in(lets, &self.globals),
            accumulators,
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
struct Part<'a> {
    /// The test.
    split: &'a Split,
    /// What its rest needs from the document.
    projection: Projection,
    /// The registered accumulators, in slot order.
    accumulators: Vec<AccumulatorId>,
}

impl PlannedExpression {
    /// Plans `owner` and its `details`, which read the accumulators of their parts and, if
    /// `let_anchor` is `Some`, the lets of their query, whose reach ends at that anchor. What a
    /// detail reads is read by the expression: the anchor, the pin and the context freedom are
    /// the maximum over all of them.
    fn new(
        owner: &Part<'_>,
        details: &[Part<'_>],
        let_anchor: Option<Anchor>,
        deferred: Anchor,
    ) -> Self {
        let parts: Vec<&Part<'_>> = once(owner).chain(details).collect();
        let context_free = parts
            .iter()
            .all(|part| part.projection.needs_nothing() && !part.split.rest().calls_host())
            && let_anchor.is_none();
        let class = parts.iter().map(|part| part.projection.class()).max();
        let pin = if context_free {
            None
        } else if class >= Some(ProjectionClass::Subtree) {
            Some(PinScope::Subtree)
        } else {
            Some(PinScope::Node)
        };
        let reach = parts.iter().fold(
            let_anchor.unwrap_or(Anchor::Context).max(deferred),
            |reach, part| reach.max(part.projection.anchor()),
        );
        let slots = slot_refs(owner);
        let details: Vec<PlannedDetail> = details
            .iter()
            .map(|detail| PlannedDetail {
                program: detail.split.rest().clone(),
                slots: slot_refs(detail),
            })
            .collect();
        let anchor = slots
            .iter()
            .chain(details.iter().flat_map(|detail| &detail.slots))
            .fold(reach, |anchor, slot| anchor.max(slot.anchor));

        Self {
            program: owner.split.rest().clone(),
            anchor,
            pin,
            slots,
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

/// The slots of the accumulators `part` reads.
fn slot_refs(part: &Part<'_>) -> Vec<SlotRef> {
    part.split
        .accumulators()
        .iter()
        .zip(&part.accumulators)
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

    use crate::program::{Program, StaticContext};
    use crate::test_support::{function, DocumentFunction};
    use crate::{
        Expr, FunctionBody, FunctionDefinition, FunctionLibrary, FunctionResult, FunctionValue,
        FunctionVariable, QName,
    };

    use super::super::projection::Anchor;
    use super::super::{Content, Hold, Need, Pattern, PinScope, Query, QueryExpression, QueryId};
    use super::QueryPlan;

    #[test]
    fn host_calls_keep_their_context() -> Result<(), Box<dyn Error>> {
        let ctx = StaticContext::new().resolver(&DocumentFunction);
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
        let owned = QueryPlan::new(vec![
            query.with_expression(QueryExpression::new(constant).with_detail(read))
        ]);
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
    fn a_detail_belongs_to_the_expression_it_is_added_to() -> Result<(), Box<dyn Error>> {
        let ctx = StaticContext::new();
        let program = Program::compile(&Expr::parse("true()")?, &ctx)?;
        let query = Query::new()
            .with_expression(program.clone())
            .with_expression(QueryExpression::new(program.clone()).with_detail(program));
        let plan = QueryPlan::new(vec![query]);
        let details = plan.query(QueryId(0)).map(|query| {
            query
                .expressions
                .iter()
                .map(|expression| expression.details.len())
                .collect::<Vec<_>>()
        });

        assert_eq!(details, Some(vec![0, 1]));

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
        assert_eq!(plan.document_queries().count(), 0);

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
        let function = |name: &str, body: &str| function("urn:test:u", name, &["n"], None, body);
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
                "if (boolean($n)) then xs:decimal($n) else 0",
            ),
            check_iban,
            function("attribute", "$n/@x"),
            function("length", "string-length($n)"),
            function("chain", "if (exists($n/a)) then 1 + u:chain($n/a) else 0"),
            function("forward", "u:length($n)"),
            function("early", "u:late($n) + 1"),
            function("late", "string-length($n)"),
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
