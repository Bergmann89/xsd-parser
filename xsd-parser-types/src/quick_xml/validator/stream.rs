//! The stream that feeds events to the rules.

use std::collections::{BTreeMap, HashMap};
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::mem::take;
use std::rc::Rc;

use quick_xml::events::{BytesStart, Event};
use thiserror::Error;
use xsd_parser_document::{
    BuildError, Document, EventTarget, Node, NodeId, PinScope, ProjectedBuilder,
};
use xsd_parser_xpath::stream::{AccumulatorId, Anchor, Finished};
use xsd_parser_xpath::{DynamicContext, EvalError, SlotValue};

use super::location::Location;
use super::rule::{RuleId, RulePlan, RuleSet, SlotRef, TestPlan};
use super::sink::RuleSink;
use super::strategy::sealed::Sealed;
use super::strategy::{Projection, Strategy};
use super::Resolver;

/// Evaluates the rules of a [`RuleSet`] on the events of one document with the strategy `T`.
///
/// Every element is matched against the contexts of the rules when it opens. The tests of the
/// winning rule of a group run when everything they reach is complete, usually when the
/// context element closes, on a tree that holds only the nodes the rules need. The outcome of
/// every test goes to the [`RuleSink`] together with the location of the context element.
pub struct RuleStream<'r, S: RuleSink, T: Strategy = Projection> {
    /// The rules to evaluate.
    rules: &'r RuleSet<T>,
    /// Provides the functions the evaluator does not know.
    resolver: Option<&'r Resolver>,
    /// Receives the outcomes.
    sink: S,
    /// Builds the tree of the nodes the rules need.
    builder: ProjectedBuilder<'r>,
    /// The location of the open elements.
    location: Location,
    /// What waits for a close, for accumulator results and for the end of the document.
    schedule: Schedule,
    /// The open elements, outermost first.
    open_nodes: Vec<NodeId>,
    /// What the strategy keeps per stream.
    state: <T as Sealed>::State,
}

impl<'r, S: RuleSink, T: Strategy> RuleStream<'r, S, T> {
    /// Creates a stream that reports to `sink`. Functions the compiled programs call that the
    /// evaluator does not know are resolved by `resolver`.
    pub fn new(rules: &'r RuleSet<T>, resolver: Option<&'r Resolver>, sink: S) -> Self {
        Self {
            rules,
            resolver,
            sink,
            builder: ProjectedBuilder::new(&rules.projections),
            location: Location::new(),
            schedule: Schedule::default(),
            open_nodes: Vec::new(),
            state: T::new_state(&rules.plan),
        }
    }

    /// Feeds one event.
    ///
    /// # Errors
    ///
    /// Fails on malformed XML: unbalanced events, a second root element, an undeclared prefix.
    pub fn event(&mut self, event: &Event<'_>) -> Result<(), StreamError> {
        match event {
            Event::Start(start) => self.start(start),
            Event::Empty(start) => {
                self.start(start)?;

                self.end(&Event::End(start.to_end()))
            }
            Event::End(_) => self.end(event),
            _ => Ok(self.builder.event(event)?),
        }
    }

    /// Ends the document, runs what waited for it and returns the sink.
    ///
    /// # Errors
    ///
    /// Fails if elements are still open or the document has no root element.
    pub fn finish(self) -> Result<S, StreamError> {
        let Self {
            rules,
            resolver,
            mut sink,
            builder,
            mut schedule,
            mut state,
            ..
        } = self;
        let document = builder.finish()?;
        for finished in T::finish(&mut state, &rules.plan) {
            schedule.deliver((finished.accumulator, None), finished.value);
        }
        let work = take(&mut schedule.work).into_values().flatten().collect();
        let mut run = Run::new(
            rules,
            resolver,
            &document,
            Some(0),
            &mut schedule,
            &mut sink,
        );
        run.process(work);

        Ok(sink)
    }

    /// The largest number of nodes the projected document held at any time.
    #[must_use]
    pub fn peak_nodes(&self) -> usize {
        self.builder.peak_nodes()
    }

    fn start(&mut self, start: &BytesStart<'_>) -> Result<(), StreamError> {
        self.builder.event(&Event::Start(start.borrow()))?;
        let open = self.builder.open_names();
        let Some(&name) = open.last() else {
            return Ok(());
        };
        self.location.push(start.name().into_inner(), name);
        let Some(node) = self.builder.current() else {
            return Ok(());
        };
        self.open_nodes.push(node);
        let reports = self.builder.reports();
        if !reports.is_empty() {
            T::start(&mut self.state, &self.rules.plan, reports, &open);
        }

        let depth = self.builder.depth();
        let scopes: Rc<[NodeId]> = self.open_nodes.as_slice().into();
        let mut work = Vec::new();
        for (group, planned) in self.rules.groups.iter().enumerate() {
            let candidates: Vec<usize> = planned
                .index
                .candidates(&name.local)
                .into_iter()
                .filter(|&rule| {
                    planned
                        .rules
                        .get(rule)
                        .is_some_and(|planned| planned.rule.context.matches(&open))
                })
                .collect();
            if !candidates.is_empty() {
                for plan in candidates
                    .iter()
                    .filter_map(|&rule| planned.rules.get(rule).map(|planned| &planned.plan))
                {
                    self.schedule.register(plan, &scopes);
                }
                work.push(Work::Decide(Decision {
                    group,
                    node,
                    depth,
                    location: self.location.path(),
                    scopes: scopes.clone(),
                    candidates,
                    next: 0,
                }));
            }
        }
        for _ in &work {
            self.builder.pin(node, PinScope::Node);
        }

        self.run(None, work);

        Ok(())
    }

    fn end(&mut self, event: &Event<'_>) -> Result<(), StreamError> {
        let depth = self.builder.depth();
        let closing = self.builder.current();
        let reports = self.builder.reports().to_vec();
        self.builder.event(event)?;
        if !reports.is_empty() {
            let document = self.builder.document();
            let finished = match closing.and_then(|id| document.node(id)) {
                Some(node) => {
                    let mut open = self.builder.open_names();
                    open.extend(node.qname());

                    T::end(&mut self.state, &self.rules.plan, &reports, &open, node)
                }
                None => Vec::new(),
            };
            for Finished {
                accumulator,
                depth,
                value,
            } in finished
            {
                let scope = depth.checked_sub(1).and_then(|at| self.open_nodes.get(at));
                self.schedule.deliver((accumulator, scope.copied()), value);
            }
        }
        let work = self.schedule.work.remove(&depth).unwrap_or_default();
        self.run(Some(depth), work);
        self.location.pop();
        self.open_nodes.pop();

        Ok(())
    }

    fn run(&mut self, closing: Option<usize>, work: Vec<Work>) {
        let mut run = Run::new(
            self.rules,
            self.resolver,
            self.builder.document(),
            closing,
            &mut self.schedule,
            &mut self.sink,
        );
        run.process(work);
        let (pinned, released) = (run.pinned, run.released);
        for (node, scope) in pinned {
            self.builder.pin(node, scope);
        }
        for (node, scope) in released {
            self.builder.unpin(node, scope);
        }
    }
}

impl<S: RuleSink, T: Strategy> Debug for RuleStream<'_, S, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("RuleStream")
            .field("rules", &self.rules)
            .field("builder", &self.builder)
            .field("schedule", &self.schedule)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// The ways a stream can fail. Evaluation errors are outcomes, not stream errors.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum StreamError {
    /// The events do not form a well-formed document.
    #[error(transparent)]
    Build(#[from] BuildError),
}

/// Work that waits for the close of an element.
#[derive(Debug)]
enum Work {
    /// The decision which rule of a group applies is not complete yet.
    Decide(Decision),
    /// The winning rule is known, its tests wait for their nodes.
    Evaluate(Evaluation),
}

/// The search for the winner of a group for one element.
#[derive(Debug)]
struct Decision {
    /// The group the rules belong to.
    group: usize,
    /// The element the rule applies to.
    node: NodeId,
    /// The depth of the element.
    depth: usize,
    /// The location of the element.
    location: String,
    /// The open elements when it opened, itself last: where the instances its tests read live.
    scopes: Rc<[NodeId]>,
    /// The rules whose structure matches, in rule order.
    candidates: Vec<usize>,
    /// The first candidate not yet ruled out.
    next: usize,
}

/// The tests of the winning rule for one element that run at the same time.
#[derive(Debug)]
struct Evaluation {
    /// The winning rule.
    rule: RuleId,
    /// The context element.
    node: NodeId,
    /// The locations the outcomes are reported for: the context element's, or all matches of a
    /// test that fans out.
    locations: Vec<String>,
    /// The open elements when the context element opened, itself last.
    scopes: Rc<[NodeId]>,
    /// The indices of the tests to run.
    tests: Vec<usize>,
    /// What the evaluation keeps of the context element, `None` if none of its tests reads it.
    pin: Option<PinScope>,
}

/// One batch of work on a document state.
struct Run<'a, S: RuleSink, T: Strategy> {
    /// The rules to evaluate.
    rules: &'a RuleSet<T>,
    /// Provides the functions the evaluator does not know.
    resolver: Option<&'a Resolver>,
    /// The projected tree the batch works on.
    document: &'a Document,
    /// The depth of the element that just closed, `0` at the end of the document, `None` when an
    /// element opens.
    closing: Option<usize>,
    /// The work and the accumulator results that have to wait.
    schedule: &'a mut Schedule,
    /// Receives the outcomes.
    sink: &'a mut S,
    /// The evaluations that can run now.
    ready: Vec<Evaluation>,
    /// The nodes this batch pins for evaluations that have to wait.
    pinned: Vec<(NodeId, PinScope)>,
    /// The nodes whose pin this batch is done with.
    released: Vec<(NodeId, PinScope)>,
}

impl<'a, S: RuleSink, T: Strategy> Run<'a, S, T> {
    fn new(
        rules: &'a RuleSet<T>,
        resolver: Option<&'a Resolver>,
        document: &'a Document,
        closing: Option<usize>,
        schedule: &'a mut Schedule,
        sink: &'a mut S,
    ) -> Self {
        Self {
            rules,
            resolver,
            document,
            closing,
            schedule,
            sink,
            ready: Vec::new(),
            pinned: Vec::new(),
            released: Vec::new(),
        }
    }

    /// Decides first, then evaluates in document order of the contexts.
    fn process(&mut self, work: Vec<Work>) {
        for item in work {
            match item {
                Work::Decide(decision) => self.advance(decision),
                Work::Evaluate(evaluation) => self.ready.push(evaluation),
            }
        }

        let mut ready = take(&mut self.ready);
        ready.sort_by_key(|evaluation| (evaluation.rule, evaluation.node));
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

    /// Evaluates every test that fans out once and reports the outcome for all its locations.
    fn evaluate_fan_out(&mut self) {
        let node = self.document.root_node().id();
        for ((rule, test), locations) in take(&mut self.schedule.fan_out) {
            self.evaluate(&Evaluation {
                rule,
                node,
                locations,
                scopes: Rc::default(),
                tests: vec![test],
                pin: None,
            });
        }
    }

    /// Whether everything below the element at depth `at` is complete.
    fn complete(&self, at: usize) -> bool {
        self.closing.is_some_and(|closing| closing <= at)
    }

    /// Looks for the first candidate that matches. A candidate whose predicates reach nodes
    /// that are not complete yet holds the decision, and with it every later candidate, back
    /// until they are.
    fn advance(&mut self, mut decision: Decision) {
        while let Some(&rule) = decision.candidates.get(decision.next) {
            let id = RuleId {
                group: decision.group,
                rule,
            };
            let Some(plan) = self.rules.plan(id) else {
                decision.next = decision.next.saturating_add(1);
                continue;
            };

            if let Some(anchor) = plan.decide {
                let at = depth_of(anchor, decision.depth);
                if !self.complete(at) {
                    self.schedule
                        .work
                        .entry(at)
                        .or_default()
                        .push(Work::Decide(decision));

                    return;
                }
                if !self.predicates_match(id, decision.node) {
                    self.schedule.discard(plan, &decision.scopes);
                    decision.next = decision.next.saturating_add(1);
                    continue;
                }
            }

            self.launch(id, plan, &decision);
            for &later in decision
                .candidates
                .iter()
                .skip(decision.next.saturating_add(1))
            {
                let later = RuleId {
                    group: decision.group,
                    rule: later,
                };
                if let Some(plan) = self.rules.plan(later) {
                    self.schedule.discard(plan, &decision.scopes);
                }
            }

            return;
        }

        self.released.push((decision.node, PinScope::Node));
    }

    /// Splits the tests of the winning rule by their anchors into evaluations, each of which pins
    /// the context element as far as its tests read it, and releases the pin of the decision.
    /// A test that fans out only notes the location.
    fn launch(&mut self, rule: RuleId, plan: &RulePlan, decision: &Decision) {
        let mut batches: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (index, test) in plan.tests.iter().enumerate() {
            if test.fans_out() {
                self.schedule.fan_out(rule, index, plan, &decision.location);
                continue;
            }
            batches
                .entry(depth_of(test.anchor, decision.depth))
                .or_default()
                .push(index);
        }

        for (at, tests) in batches {
            let pin = tests
                .iter()
                .filter_map(|&index| plan.tests.get(index)?.pin)
                .max_by_key(|&pin| pin == PinScope::Subtree);
            if let Some(scope) = pin {
                self.pinned.push((decision.node, scope));
            }
            let evaluation = Evaluation {
                rule,
                node: decision.node,
                locations: vec![decision.location.clone()],
                scopes: decision.scopes.clone(),
                tests,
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

        self.released.push((decision.node, PinScope::Node));
    }

    /// Whether the context pattern of `rule` matches `node`. A failing predicate does not match.
    fn predicates_match(&self, rule: RuleId, node: NodeId) -> bool {
        let (Some(rule), Some(ctx)) = (self.rules.rule(rule), self.context(node)) else {
            return false;
        };

        rule.context.evaluate(&ctx).unwrap_or(false)
    }

    /// The evaluation context for `node`, `None` if the node is not in the projected document.
    fn context(&self, node: NodeId) -> Option<DynamicContext<'a, Node<'a>>> {
        self.document.node(node).map(|node| self.context_of(node))
    }

    fn context_of(&self, node: Node<'a>) -> DynamicContext<'a, Node<'a>> {
        let ctx = DynamicContext::new(node);

        match self.resolver {
            Some(resolver) => ctx.resolver(resolver),
            None => ctx,
        }
    }

    fn evaluate(&mut self, evaluation: &Evaluation) {
        let (Some(plan), Some(rule)) = (
            self.rules.plan(evaluation.rule),
            self.rules.rule(evaluation.rule),
        ) else {
            return;
        };
        let slots: Vec<Vec<SlotValue>> = evaluation
            .tests
            .iter()
            .map(|&index| self.read_slots(plan.tests.get(index), &evaluation.scopes))
            .collect();
        let context = match evaluation.pin {
            Some(_) => self.context(evaluation.node),
            None => Some(self.context_of(self.document.root_node())),
        };
        let Some(mut ctx) = context else {
            let error = EvalError::new(
                "XPDY0002",
                "the context node is not part of the projected document",
            );
            for &index in &evaluation.tests {
                self.report(evaluation, index, &Err(error.clone()));
            }

            return;
        };
        let mut failed: Option<EvalError> = None;
        for &index in &plan.lets {
            let Some((name, value)) = rule.lets.get(index) else {
                continue;
            };
            match value.evaluate(&ctx) {
                Ok(value) => ctx = ctx.variable(name.clone(), value),
                Err(error) => {
                    failed = Some(error);
                    break;
                }
            }
        }

        for (&index, slots) in evaluation.tests.iter().zip(slots) {
            let Some(test) = plan.tests.get(index) else {
                continue;
            };
            ctx = ctx.slots(slots);
            let outcome = match &failed {
                Some(error) => Err(error.clone()),
                None => test
                    .program
                    .evaluate(&ctx)
                    .and_then(|result| result.effective_boolean_value()),
            };
            self.report(evaluation, index, &outcome);
        }
    }

    /// The values of the accumulators `test` reads, in slot order. Each read releases the
    /// reference the evaluation held.
    fn read_slots(&mut self, test: Option<&TestPlan>, scopes: &[NodeId]) -> Vec<SlotValue> {
        let slots = test.map(|test| test.slots.as_slice()).unwrap_or_default();
        slots
            .iter()
            .map(|slot| {
                let value = slot_key(slot, scopes).and_then(|key| self.schedule.take(key));

                value.unwrap_or_else(|| T::empty(&self.rules.plan, slot.accumulator))
            })
            .collect()
    }

    fn report(&mut self, evaluation: &Evaluation, test: usize, outcome: &Result<bool, EvalError>) {
        for location in &evaluation.locations {
            self.sink
                .result(evaluation.rule, test, location, outcome.clone());
        }
    }
}

/// What waits for something that is not complete yet.
#[derive(Debug, Default)]
struct Schedule {
    /// Work by the depth of the element whose close triggers it, `0` is the end of the document.
    work: BTreeMap<usize, Vec<Work>>,
    /// The accumulator results that tests are waiting for.
    slots: HashMap<SlotKey, SlotEntry>,
    /// The locations of the tests that fan out, by rule and test.
    ///
    /// Each match keeps its full location string (about 200 bytes) until the end of the document,
    /// because the outcome is only known there. Storing a compact location (element positions)
    /// and building the string when the result is reported would cut this to a few bytes.
    fan_out: BTreeMap<(RuleId, usize), Vec<String>>,
}

impl Schedule {
    /// Makes the instances the tests of `plan` read for an element opened with `scopes` wait for
    /// their results.
    fn register(&mut self, plan: &RulePlan, scopes: &[NodeId]) {
        for key in slot_keys(plan, scopes) {
            self.slots.entry(key).or_default().refs += 1;
        }
    }

    /// Gives up the instances `register` made wait for.
    fn discard(&mut self, plan: &RulePlan, scopes: &[NodeId]) {
        for key in slot_keys(plan, scopes) {
            self.release(key);
        }
    }

    /// Notes `location` for the test `test` of `rule` that fans out. The first location makes
    /// the document-wide instances it reads wait for their results.
    fn fan_out(&mut self, rule: RuleId, test: usize, plan: &RulePlan, location: &str) {
        let locations = self.fan_out.entry((rule, test)).or_default();
        let first = locations.is_empty();
        locations.push(location.to_owned());
        if first {
            for slot in plan
                .tests
                .get(test)
                .map(|test| &test.slots)
                .into_iter()
                .flatten()
            {
                self.slots.entry((slot.accumulator, None)).or_default().refs += 1;
            }
        }
    }

    /// Stores the result of an instance if a test waits for it.
    fn deliver(&mut self, key: SlotKey, value: SlotValue) {
        if let Some(entry) = self.slots.get_mut(&key) {
            entry.value = Some(value);
        }
    }

    /// The result of an instance, releasing the reference of the reader.
    fn take(&mut self, key: SlotKey) -> Option<SlotValue> {
        let value = self.slots.get(&key).and_then(|entry| entry.value.clone());
        self.release(key);

        value
    }

    fn release(&mut self, key: SlotKey) {
        if let Some(entry) = self.slots.get_mut(&key) {
            entry.refs = entry.refs.saturating_sub(1);
            if entry.refs == 0 {
                self.slots.remove(&key);
            }
        }
    }
}

/// An accumulator instance by accumulator and scope element, `None` for the document.
type SlotKey = (AccumulatorId, Option<NodeId>);

/// A result tests wait for and how many of them do.
#[derive(Debug, Default)]
struct SlotEntry {
    /// The number of evaluations that have not read the result yet.
    refs: usize,
    /// The result, once the instance has ended.
    value: Option<SlotValue>,
}

/// The instances the tests of `plan` that do not fan out read for an element opened with `scopes`.
fn slot_keys<'p>(plan: &'p RulePlan, scopes: &'p [NodeId]) -> impl Iterator<Item = SlotKey> + 'p {
    plan.tests
        .iter()
        .filter(|test| !test.fans_out())
        .flat_map(|test| &test.slots)
        .filter_map(|slot| slot_key(slot, scopes))
}

/// The instance `slot` reads for an element opened with `scopes`, `None` if its scope lies above
/// the document node.
fn slot_key(slot: &SlotRef, scopes: &[NodeId]) -> Option<SlotKey> {
    let up = match slot.anchor {
        Anchor::Context => 0,
        Anchor::Ancestor(levels) => levels,
        Anchor::DocumentEnd => return Some((slot.accumulator, None)),
    };
    let depth = scopes.len().checked_sub(up)?;
    let scope = depth.checked_sub(1).and_then(|at| scopes.get(at));

    Some((slot.accumulator, scope.copied()))
}

/// The depth of the element whose close completes what `anchor` reaches from an element at
/// `depth`.
fn depth_of(anchor: Anchor, depth: usize) -> usize {
    match anchor {
        Anchor::Context => depth,
        Anchor::Ancestor(levels) => depth.saturating_sub(levels),
        Anchor::DocumentEnd => 0,
    }
}
