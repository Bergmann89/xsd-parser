//! One batch of work on the state of a store.

use std::collections::BTreeMap;
use std::iter::successors;
use std::mem::take;
use std::rc::Rc;

use crate::node::XNode;
use crate::program::DynamicContext;
use crate::value::{EvalError, Sequence, SlotValue};

use super::super::accumulator::Accumulators;
use super::super::plan::{
    PatternId, PlannedDetail, PlannedExpression, PlannedQuery, QueryPlan, SlotRef,
};
use super::schedule::{depth_of, slot_key, Candidate, Decision, Evaluation, Schedule, Work};
use super::store::{NodeStore, NodeType, PinScope, QuerySink, Resolver};

/// One batch of work on a store: decides candidates, evaluates what is complete and collects
/// the pins to take and to release.
pub(super) struct Run<'a, S: NodeStore, K: QuerySink<S>> {
    /// The queries to evaluate.
    plan: &'a QueryPlan,
    /// Provides the functions the evaluator does not know.
    resolver: Option<&'a Resolver<'a, S>>,
    /// The nodes the batch works on.
    store: &'a S,
    /// The element that is being started or ended, the document in `finish`.
    current: S::Handle,
    /// The depth of the element that just closed, `0` at the end of the document, `None` when an
    /// element opens.
    closing: Option<usize>,
    /// The work and the accumulator results that have to wait.
    schedule: &'a mut Schedule<S::Handle, K::Tag>,
    /// Receives the outcomes.
    sink: &'a mut K,
    /// The evaluations that can run now.
    ready: Vec<Evaluation<S::Handle, K::Tag>>,
    /// The nodes this batch pins for evaluations that have to wait.
    pub(super) pinned: Vec<(S::Handle, PinScope)>,
    /// The nodes whose pin this batch is done with.
    pub(super) released: Vec<(S::Handle, PinScope)>,
}

impl<'a, S: NodeStore, K: QuerySink<S>> Run<'a, S, K> {
    pub(super) fn new(
        plan: &'a QueryPlan,
        resolver: Option<&'a Resolver<'a, S>>,
        (store, current): (&'a S, S::Handle),
        closing: Option<usize>,
        (schedule, sink): (&'a mut Schedule<S::Handle, K::Tag>, &'a mut K),
    ) -> Self {
        Self {
            plan,
            resolver,
            store,
            current,
            closing,
            schedule,
            sink,
            ready: Vec::new(),
            pinned: Vec::new(),
            released: Vec::new(),
        }
    }

    /// Decides first, then evaluates in document order of the contexts.
    pub(super) fn process(&mut self, work: Vec<Work<S::Handle, K::Tag>>) {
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
        if self.closing == Some(0) {
            self.evaluate_fan_out();
        }
    }

    /// Evaluates every expression that fans out once and reports the outcome for all its tags.
    fn evaluate_fan_out(&mut self) {
        for ((query, expression), tags) in take(&mut self.schedule.fan_out) {
            self.evaluate(&Evaluation {
                query,
                node: self.current,
                tags,
                scopes: Rc::default(),
                expressions: vec![expression],
                pin: None,
            });
        }
    }

    /// Whether everything below the element at depth `at` is complete.
    fn complete(&self, at: usize) -> bool {
        self.closing.is_some_and(|closing| closing <= at)
    }

    /// Decides the candidates of an element. A candidate whose patterns reach nodes that are not
    /// complete yet waits until they are, the others do not wait for it.
    fn advance(&mut self, mut decision: Decision<S::Handle, K::Tag>) {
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
        &self,
        query: &PlannedQuery,
        decision: &mut Decision<S::Handle, K::Tag>,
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
                    .map_or(decision.depth, |anchor| depth_of(anchor, decision.depth));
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
        candidate: &Candidate<K::Tag>,
        query: &PlannedQuery,
        decision: &Decision<S::Handle, K::Tag>,
    ) {
        let mut batches: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (index, expression) in query.expressions.iter().enumerate() {
            if expression.fans_out() {
                self.schedule
                    .fan_out((candidate.query, index), query, candidate.tag.clone());
                continue;
            }
            batches
                .entry(depth_of(expression.anchor, decision.depth))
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
    fn pattern_matches(&self, pattern: PatternId, node: S::Handle) -> bool {
        let (Some(planned), Some(ctx)) = (self.plan.pattern(pattern), self.context(node)) else {
            return false;
        };

        planned.pattern.evaluate(&ctx).unwrap_or(false)
    }

    /// The evaluation context for `node`, `None` if the store no longer has it.
    fn context(&self, node: S::Handle) -> Option<DynamicContext<'a, NodeType<'a, S>>> {
        self.store.node(node).map(|node| self.context_of(node))
    }

    /// The evaluation context for the document node of the current element.
    fn document_context(&self) -> Option<DynamicContext<'a, NodeType<'a, S>>> {
        let document = successors(self.store.node(self.current), |node| node.parent()).last();

        document.map(|node| self.context_of(node))
    }

    fn context_of(&self, node: NodeType<'a, S>) -> DynamicContext<'a, NodeType<'a, S>> {
        let ctx = DynamicContext::new(node);

        match self.resolver {
            Some(resolver) => ctx.resolver(resolver),
            None => ctx,
        }
    }

    fn evaluate(&mut self, evaluation: &Evaluation<S::Handle, K::Tag>) {
        let Some(query) = self.plan.query(evaluation.query) else {
            return;
        };
        let slots: Vec<(Vec<SlotValue>, Vec<Vec<SlotValue>>)> = evaluation
            .expressions
            .iter()
            .map(|&index| self.read_slots(query.expressions.get(index), &evaluation.scopes))
            .collect();
        let context = match evaluation.pin {
            Some(_) => self.context(evaluation.node),
            None => self.document_context(),
        };
        let Some(mut ctx) = context else {
            let error = EvalError::new(
                "XPDY0002",
                "the context node is not part of the projected document",
            );
            for &index in &evaluation.expressions {
                let details = query
                    .expressions
                    .get(index)
                    .map_or(&[][..], |expression| &expression.details);
                let outcome = Outcome::new(Err(error.clone()), Err(&error), (details, &[]));
                self.report(evaluation, index, &outcome);
            }

            return;
        };
        let mut failed: Option<EvalError> = None;
        for (name, value) in &query.lets {
            match value.evaluate(&ctx) {
                Ok(value) => ctx = ctx.variable(name.clone(), value),
                Err(error) => {
                    failed = Some(error);
                    break;
                }
            }
        }

        for (&index, (own, detail_slots)) in evaluation.expressions.iter().zip(slots) {
            let Some(expression) = query.expressions.get(index) else {
                continue;
            };
            let outcome = match &failed {
                Some(error) => Err(error.clone()),
                None => {
                    ctx = ctx.slots(own);

                    expression.program.evaluate(&ctx)
                }
            };
            ctx = ctx.slots(Vec::new());
            let context = failed.as_ref().map_or(Ok(&ctx), Err);
            let details = (expression.details.as_slice(), detail_slots.as_slice());
            self.report(evaluation, index, &Outcome::new(outcome, context, details));
        }
    }

    /// The values of the accumulators `expression` reads, in slot order, and those each of its
    /// details reads. Each read releases the reference the evaluation held.
    fn read_slots(
        &mut self,
        expression: Option<&PlannedExpression>,
        scopes: &[usize],
    ) -> (Vec<SlotValue>, Vec<Vec<SlotValue>>) {
        let own = expression.map(|expression| self.read(&expression.slots, scopes));
        let details = expression
            .map(|expression| expression.details.as_slice())
            .unwrap_or_default()
            .iter()
            .map(|detail| self.read(&detail.slots, scopes))
            .collect();

        (own.unwrap_or_default(), details)
    }

    fn read(&mut self, slots: &[SlotRef], scopes: &[usize]) -> Vec<SlotValue> {
        slots
            .iter()
            .map(|slot| {
                let value = slot_key(slot, scopes).and_then(|key| self.schedule.take(key));

                value.unwrap_or_else(|| {
                    Accumulators::empty(&self.plan.accumulators, slot.accumulator)
                })
            })
            .collect()
    }

    fn report(
        &mut self,
        evaluation: &Evaluation<S::Handle, K::Tag>,
        expression: usize,
        outcome: &Outcome<'_, 'a, NodeType<'a, S>>,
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
pub struct Outcome<'o, 'n, N> {
    /// The result of the expression.
    value: Result<Sequence<N>, EvalError>,
    /// The context of the evaluation with the lets bound and no slots, or the error that
    /// failed the lets or the context.
    context: Result<&'o DynamicContext<'n, N>, &'o EvalError>,
    /// The details of the expression.
    details: &'o [PlannedDetail],
    /// The accumulator results each detail reads.
    slots: &'o [Vec<SlotValue>],
}

impl<'o, 'n, N: XNode<'n>> Outcome<'o, 'n, N> {
    fn new(
        value: Result<Sequence<N>, EvalError>,
        context: Result<&'o DynamicContext<'n, N>, &'o EvalError>,
        (details, slots): (&'o [PlannedDetail], &'o [Vec<SlotValue>]),
    ) -> Self {
        Self {
            value,
            context,
            details,
            slots,
        }
    }

    /// The same outcome for another tag.
    fn share(&self) -> Self {
        Self {
            value: self.value.clone(),
            ..*self
        }
    }

    /// The result of the expression.
    pub fn value(&self) -> &Result<Sequence<N>, EvalError> {
        &self.value
    }

    /// The result of the expression, consuming the outcome.
    pub fn into_value(self) -> Result<Sequence<N>, EvalError> {
        self.value
    }

    /// Evaluates detail `index` at the context of the expression with the same lets, `None` for
    /// an unknown index. A failed let fails every detail with its error. The context and the
    /// slot values are cloned for a detail that is asked for only.
    #[must_use]
    pub fn detail(&self, index: usize) -> Option<Result<Sequence<N>, EvalError>> {
        let detail = self.details.get(index)?;
        let ctx = match self.context {
            Ok(ctx) => ctx,
            Err(error) => return Some(Err(error.clone())),
        };
        let slots = self.slots.get(index)?.clone();

        Some(
            detail
                .program
                .evaluate(&ctx.with_node(ctx.context_node()).slots(slots)),
        )
    }
}
