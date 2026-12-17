//! One batch of work on the state of a store.

use std::collections::BTreeMap;
use std::iter::successors;
use std::mem::take;
use std::rc::Rc;
use std::sync::Arc;

use crate::node::XNode;
use crate::program::{DynamicContext, Pass, SlotValue};
use crate::value::{AtomicValue, EvalError, Item, Sequence};

use super::super::accumulator::Accumulators;
use super::super::plan::{
    PatternId, PlannedDetail, PlannedExpression, PlannedQuery, PlannedVariable, QueryPlan, SlotRef,
};
use super::schedule::{Candidate, Decision, Evaluation, Schedule, SlotKey, Work};
use super::store::{NodeStore, NodeType, PinScope, QuerySink, Resolver};

/// What the evaluator keeps for every batch of a document.
#[derive(Debug)]
pub(super) struct Carried {
    /// The values of the constant document variables that hold no nodes, by position in the plan.
    constants: Vec<Option<Result<Vec<AtomicValue>, EvalError>>>,
    /// The time input every context of the pass shares.
    pub(super) pass: Arc<Pass>,
}

impl Carried {
    pub(super) fn new(variables: usize) -> Self {
        Self {
            constants: vec![None; variables],
            pass: Arc::default(),
        }
    }
}

/// The element a batch of work is run for.
#[derive(Debug, Clone, Copy)]
pub(super) struct Event<THandle> {
    /// The element that is being started or ended, the document in `finish`.
    pub(super) element: THandle,
    /// The depth of the element that just closed, `0` at the end of the document, `None` when an
    /// element opens.
    pub(super) closing: Option<usize>,
}

/// One batch of work on a store: decides candidates, evaluates what is complete and collects
/// the pins to take and to release.
pub(super) struct Run<'a, TStore, TSink>
where
    TStore: NodeStore,
    TSink: QuerySink<TStore>,
{
    /// The queries to evaluate.
    plan: &'a QueryPlan,
    /// Provides the functions the evaluator does not know.
    resolver: Option<&'a Resolver<'a, TStore>>,
    /// What the evaluator keeps between batches.
    carried: &'a mut Carried,
    /// The values of the document variables this batch needed, by position in the plan.
    values: Vec<Option<Result<Sequence<NodeType<'a, TStore>>, EvalError>>>,
    /// The nodes the batch works on.
    store: &'a TStore,
    /// The element the batch is run for.
    event: Event<TStore::Handle>,
    /// The work and the accumulator results that have to wait.
    schedule: &'a mut Schedule<TStore::Handle, TSink::Tag>,
    /// Receives the outcomes.
    sink: &'a mut TSink,
    /// The evaluations that can run now.
    ready: Vec<Evaluation<TStore::Handle, TSink::Tag>>,
    /// The nodes this batch pins for evaluations that have to wait.
    pub(super) pinned: Vec<(TStore::Handle, PinScope)>,
    /// The nodes whose pin this batch is done with.
    pub(super) released: Vec<(TStore::Handle, PinScope)>,
}

impl<'a, TStore, TSink> Run<'a, TStore, TSink>
where
    TStore: NodeStore,
    TSink: QuerySink<TStore>,
{
    pub(super) fn new(
        plan: &'a QueryPlan,
        resolver: Option<&'a Resolver<'a, TStore>>,
        store: &'a TStore,
        event: Event<TStore::Handle>,
        schedule: &'a mut Schedule<TStore::Handle, TSink::Tag>,
        sink: &'a mut TSink,
        carried: &'a mut Carried,
    ) -> Self {
        Self {
            plan,
            resolver,
            carried,
            values: vec![None; plan.variables().len()],
            store,
            event,
            schedule,
            sink,
            ready: Vec::new(),
            pinned: Vec::new(),
            released: Vec::new(),
        }
    }

    /// Decides first, then evaluates in document order of the contexts.
    pub(super) fn process(&mut self, work: Vec<Work<TStore::Handle, TSink::Tag>>) {
        for item in work {
            match item {
                Work::Decide(decision) => self.advance(decision),
                Work::Evaluate(evaluation) => self.ready.push(evaluation),
            }
        }

        let mut ready = take(&mut self.ready);
        ready.sort_by_key(|evaluation| (evaluation.query, evaluation.node));
        for evaluation in ready {
            self.evaluate(&evaluation);
            if let Some(scope) = evaluation.pin {
                self.released.push((evaluation.node, scope));
            }
        }

        if self.event.closing == Some(0) {
            self.evaluate_fan_out();
        }
    }

    /// Evaluates every expression that fans out once and reports the outcome for all its tags.
    fn evaluate_fan_out(&mut self) {
        for ((query, expression), tags) in take(&mut self.schedule.fan_out) {
            self.evaluate(&Evaluation {
                query,
                node: self.event.element,
                tags,
                scopes: Rc::default(),
                expressions: vec![expression],
                pin: None,
            });
        }
    }

    /// Whether everything below the element at depth `at` is complete.
    fn complete(&self, at: usize) -> bool {
        self.event.closing.is_some_and(|closing| closing <= at)
    }

    /// Decides the candidates of an element. A candidate whose patterns reach nodes that are not
    /// complete yet waits until they are, the others do not wait for it.
    fn advance(&mut self, mut decision: Decision<TStore::Handle, TSink::Tag>) {
        let mut waiting = Vec::new();
        let mut next = None;
        for candidate in take(&mut decision.pending) {
            let Some(query) = self.plan.query(candidate.query) else {
                continue;
            };

            match self.decide(query, &mut decision) {
                Ok(true) => self.launch(&candidate, query, &decision),
                Ok(false) => self.schedule.discard(query, &decision.scopes),
                Err(at) => {
                    next = next.max(Some(at));
                    waiting.push(candidate);
                }
            }
        }

        let Some(next) = next else {
            self.released.push((decision.node, PinScope::Node));

            return;
        };

        decision.pending = waiting;
        self.schedule
            .work
            .entry(next)
            .or_default()
            .push(Work::Decide(decision));
    }

    /// Decides `query` at the element of `decision`: `Ok(false)` as soon as an excluding pattern
    /// or its own predicated context says so, `Ok(true)` once none can, else `Err(depth)` of the
    /// earliest end that completes a pattern it still waits for.
    fn decide(
        &mut self,
        query: &PlannedQuery,
        decision: &mut Decision<TStore::Handle, TSink::Tag>,
    ) -> Result<bool, usize> {
        let mut waiting = None;
        let own = query.context.map(|pattern| (pattern, false));
        let patterns = query
            .excluding
            .iter()
            .map(|&pattern| (pattern, true))
            .chain(own);
        for (pattern, excluding) in patterns {
            // only predicated patterns that match structurally are listed
            let Some((_, outcome)) = decision.patterns.iter_mut().find(|(id, _)| *id == pattern)
            else {
                continue;
            };

            if outcome.is_none() {
                let at = self
                    .plan
                    .pattern(pattern)
                    .and_then(|planned| planned.decide)
                    .map_or(decision.depth, |anchor| anchor.depth(decision.depth));
                if !self.complete(at) {
                    waiting = waiting.max(Some(at));
                    continue;
                }

                *outcome = Some(self.pattern_matches(pattern, decision.node));
            }

            if *outcome == Some(excluding) {
                return Ok(false);
            }
        }

        waiting.map_or(Ok(true), Err)
    }

    /// Splits the expressions of a winning candidate by their anchors into evaluations, each of
    /// which pins the context element as far as its expressions read it. An expression that fans
    /// out only notes the tag.
    fn launch(
        &mut self,
        candidate: &Candidate<TSink::Tag>,
        query: &PlannedQuery,
        decision: &Decision<TStore::Handle, TSink::Tag>,
    ) {
        let mut batches: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (index, expression) in query.expressions.iter().enumerate() {
            if expression.fans_out() {
                self.schedule
                    .fan_out(candidate.query, index, query, candidate.tag.clone());
                continue;
            }

            batches
                .entry(expression.anchor.depth(decision.depth))
                .or_default()
                .push(index);
        }

        for (at, expressions) in batches {
            let pin = expressions
                .iter()
                .filter_map(|&index| query.expressions.get(index)?.pin)
                .max_by_key(|&pin| pin == PinScope::Subtree);
            if let Some(scope) = pin {
                self.pinned.push((decision.node, scope));
            }

            let evaluation = Evaluation {
                query: candidate.query,
                node: decision.node,
                tags: vec![candidate.tag.clone()],
                scopes: decision.scopes.clone(),
                expressions,
                pin,
            };

            if self.complete(at) {
                self.ready.push(evaluation);
            } else {
                self.schedule
                    .work
                    .entry(at)
                    .or_default()
                    .push(Work::Evaluate(evaluation));
            }
        }
    }

    /// Whether the pattern matches `node`. A failing predicate does not match.
    fn pattern_matches(&mut self, pattern: PatternId, node: TStore::Handle) -> bool {
        let Some(planned) = self.plan.pattern(pattern) else {
            return false;
        };

        self.ensure_all(&planned.variables);
        let Some(ctx) = self.context(node) else {
            return false;
        };

        let (ctx, failed) = self.bind(ctx, &planned.variables);

        failed.is_empty() && planned.pattern.evaluate(&ctx).unwrap_or(false)
    }

    /// Evaluates the document variables `variables` and the ones they read, unless known.
    fn ensure_all(&mut self, variables: &[usize]) {
        for &index in variables {
            self.ensure(index);
        }
    }

    /// Evaluates the document variable `index` after the ones it reads. A constant is evaluated
    /// once for the document, the value of any other is kept for this batch.
    fn ensure(&mut self, index: usize) {
        if self.values.get(index).is_none_or(Option::is_some) {
            return;
        }

        let Some(variable) = self.plan.variable(index) else {
            return;
        };

        self.ensure_all(&variable.query.variables);
        let known = self.carried.constants.get(index).cloned().flatten();
        let value = match known {
            Some(known) => known.map(|atoms| atoms.into_iter().map(Item::Atomic).collect()),
            None => {
                let value = self.compute(variable);
                if let (true, Some(stored)) =
                    (variable.constant, self.carried.constants.get_mut(index))
                {
                    *stored = detach(&value);
                }

                value
            }
        };

        if let Some(slot) = self.values.get_mut(index) {
            *slot = Some(value);
        }
    }

    /// The value of the document variable `variable` at the document node, the variables it
    /// reads evaluated already.
    fn compute(
        &mut self,
        variable: &PlannedVariable,
    ) -> Result<Sequence<NodeType<'a, TStore>>, EvalError> {
        let Some(expression) = variable.query.expressions.first() else {
            return Err(EvalError::new(
                "XPDY0002",
                "the document variable has no program",
            ));
        };

        let slots = self.read(&expression.slots, &[]);
        let ctx = self.document_context().ok_or_else(|| {
            EvalError::new(
                "XPDY0002",
                "the document node is not part of the projected document",
            )
        })?;

        let (ctx, failed) = self.bind(ctx, &variable.query.variables);

        match first_failed(&failed, &variable.query.variables) {
            None => expression.program.evaluate(&ctx.slots(slots)),
            Some(error) => Err(error),
        }
    }

    /// Binds the values of the document variables `variables`, which were evaluated before. No
    /// value is bound for a failed one, its position and error are returned.
    fn bind(
        &self,
        mut ctx: DynamicContext<'a, NodeType<'a, TStore>>,
        variables: &[usize],
    ) -> (
        DynamicContext<'a, NodeType<'a, TStore>>,
        Vec<(usize, EvalError)>,
    ) {
        let mut failed = Vec::new();
        for &index in variables {
            let (Some(variable), Some(Some(value))) =
                (self.plan.variable(index), self.values.get(index))
            else {
                continue;
            };

            match value {
                Ok(value) => ctx = ctx.global(variable.name.clone(), value.clone()),
                Err(error) => failed.push((index, error.clone())),
            }
        }

        (ctx, failed)
    }

    /// The evaluation context for `node`, `None` if the store no longer has it.
    fn context(&self, node: TStore::Handle) -> Option<DynamicContext<'a, NodeType<'a, TStore>>> {
        self.store.node(node).map(|node| self.context_of(node))
    }

    /// The evaluation context for the document node of the current element.
    fn document_context(&self) -> Option<DynamicContext<'a, NodeType<'a, TStore>>> {
        let document = successors(self.store.node(self.event.element), |node| node.parent()).last();

        document.map(|node| self.context_of(node))
    }

    fn context_of(&self, node: NodeType<'a, TStore>) -> DynamicContext<'a, NodeType<'a, TStore>> {
        let ctx = DynamicContext::new(node).in_pass(&self.carried.pass);

        match self.resolver {
            Some(resolver) => ctx.resolver(resolver),
            None => ctx,
        }
    }

    /// Evaluates the expressions of a complete query for one context node and reports every result
    /// to the sink. A failed variable fails the expressions that read it.
    fn evaluate(&mut self, evaluation: &Evaluation<TStore::Handle, TSink::Tag>) {
        let Some(query) = self.plan.query(evaluation.query) else {
            return;
        };

        self.ensure_all(&query.variables);
        let reads: Vec<ReadExpression<'_>> = evaluation
            .expressions
            .iter()
            .filter_map(|&index| {
                let expression = query.expressions.get(index)?;

                Some(self.read_expression(index, expression, &evaluation.scopes))
            })
            .collect();
        let context = match evaluation.pin {
            Some(_) => self.context(evaluation.node),
            None => self.document_context(),
        };

        let Some(ctx) = context else {
            let error = EvalError::new(
                "XPDY0002",
                "the context node is not part of the projected document",
            );

            for read in &reads {
                let outcome = Outcome::new(Err(error.clone()), Err(&error), &read.details);
                self.report(evaluation, read.index, &outcome);
            }

            return;
        };

        let (mut ctx, failed_variables) = self.bind(ctx, &query.variables);
        let mut failed = first_failed(&failed_variables, &query.let_variables);
        for (name, value) in &query.lets {
            if failed.is_some() {
                break;
            }

            match value.evaluate(&ctx) {
                Ok(value) => ctx = ctx.variable(name.clone(), value),
                Err(error) => {
                    failed = Some(error);
                    break;
                }
            }
        }

        for read in reads {
            let expression = read.expression;
            let failed = failed
                .clone()
                .or_else(|| first_failed(&failed_variables, &expression.variables));
            let outcome = match &failed {
                Some(error) => Err(error.clone()),
                None => {
                    ctx = ctx.slots(read.slots);

                    expression.program.evaluate(&ctx)
                }
            };

            ctx = ctx.slots(Vec::new());
            let context = failed.as_ref().map_or(Ok(&ctx), Err);
            let outcome = Outcome::new(outcome, context, &read.details);
            self.report(evaluation, read.index, &outcome);
        }
    }

    /// The values of the accumulators `expression` reads, in slot order, and those each of its
    /// details reads. Each read releases the reference the evaluation held.
    fn read_expression(
        &mut self,
        index: usize,
        expression: &'a PlannedExpression,
        scopes: &[usize],
    ) -> ReadExpression<'a> {
        ReadExpression {
            index,
            expression,
            slots: self.read(&expression.slots, scopes),
            details: expression
                .details
                .iter()
                .map(|detail| ReadDetail {
                    detail,
                    slots: self.read(&detail.slots, scopes),
                })
                .collect(),
        }
    }

    fn read(&mut self, slots: &[SlotRef], scopes: &[usize]) -> Vec<SlotValue> {
        slots
            .iter()
            .map(|slot| {
                let value = SlotKey::of(slot, scopes).and_then(|key| self.schedule.take(key));

                value.unwrap_or_else(|| {
                    Accumulators::empty(
                        &self.plan.accumulators,
                        slot.accumulator,
                        &self.carried.pass,
                    )
                })
            })
            .collect()
    }

    fn report(
        &mut self,
        evaluation: &Evaluation<TStore::Handle, TSink::Tag>,
        expression: usize,
        outcome: &Outcome<'_, 'a, NodeType<'a, TStore>>,
    ) {
        for tag in &evaluation.tags {
            self.sink
                .result(evaluation.query, expression, tag, outcome.share());
        }
    }
}

/// The result of one expression at one candidate, and what is needed to evaluate its details
/// on demand.
#[derive(Debug)]
pub struct Outcome<'o, 'n, TNode> {
    /// The result of the expression.
    value: Result<Sequence<TNode>, EvalError>,
    /// The context of the evaluation with the lets bound and no slots, or the error that
    /// failed the lets or the context.
    context: Result<&'o DynamicContext<'n, TNode>, &'o EvalError>,
    /// The details of the expression with what they read.
    details: &'o [ReadDetail<'o>],
}

impl<'o, 'n, TNode> Outcome<'o, 'n, TNode>
where
    TNode: XNode<'n>,
{
    /// The result of the expression.
    pub fn value(&self) -> &Result<Sequence<TNode>, EvalError> {
        &self.value
    }

    /// The result of the expression, consuming the outcome.
    pub fn into_value(self) -> Result<Sequence<TNode>, EvalError> {
        self.value
    }

    /// Evaluates detail `index` at the context of the expression with the same lets, `None` for
    /// an unknown index. A failed let fails every detail with its error. The context and the
    /// slot values are cloned for a detail that is asked for only.
    #[must_use]
    pub fn detail(&self, index: usize) -> Option<Result<Sequence<TNode>, EvalError>> {
        let read = self.details.get(index)?;
        let ctx = match self.context {
            Ok(ctx) => ctx,
            Err(error) => return Some(Err(error.clone())),
        };

        let slots = read.slots.clone();

        Some(
            read.detail
                .program
                .evaluate(&ctx.with_node(ctx.context_node()).slots(slots)),
        )
    }

    fn new(
        value: Result<Sequence<TNode>, EvalError>,
        context: Result<&'o DynamicContext<'n, TNode>, &'o EvalError>,
        details: &'o [ReadDetail<'o>],
    ) -> Self {
        Self {
            value,
            context,
            details,
        }
    }

    /// The same outcome for another tag.
    fn share(&self) -> Self {
        Self {
            value: self.value.clone(),
            ..*self
        }
    }
}

/// An expression of an evaluation with the accumulator results it and its details read.
struct ReadExpression<'p> {
    /// The index of the expression in its query.
    index: usize,
    /// The expression.
    expression: &'p PlannedExpression,
    /// The results of the accumulators the rest reads, in slot order.
    slots: Vec<SlotValue>,
    /// The details with the results they read.
    details: Vec<ReadDetail<'p>>,
}

/// A detail with the accumulator results it reads.
#[derive(Debug)]
struct ReadDetail<'p> {
    /// The detail.
    detail: &'p PlannedDetail,
    /// The results of the accumulators it reads, in slot order.
    slots: Vec<SlotValue>,
}

/// The value of a constant document variable without the nodes it may hold, `None` if it holds
/// some: they cannot outlive the batch.
fn detach<TNode>(
    value: &Result<Sequence<TNode>, EvalError>,
) -> Option<Result<Vec<AtomicValue>, EvalError>> {
    match value {
        Ok(sequence) => sequence
            .items()
            .iter()
            .map(|item| match item {
                Item::Atomic(value) => Some(value.clone()),
                Item::Node(_) => None,
            })
            .collect::<Option<Vec<_>>>()
            .map(Ok),
        Err(error) => Some(Err(error.clone())),
    }
}

/// The error of the first of the failed document variables `failed` that is one of `reads`.
fn first_failed(failed: &[(usize, EvalError)], reads: &[usize]) -> Option<EvalError> {
    failed
        .iter()
        .find(|(index, _)| reads.contains(index))
        .map(|(_, error)| error.clone())
}
