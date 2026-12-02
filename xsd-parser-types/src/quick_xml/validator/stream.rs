//! The stream that feeds events to the rules.

use std::collections::BTreeMap;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::mem::take;

use quick_xml::events::{BytesStart, Event};
use thiserror::Error;
use xsd_parser_document::{
    BuildError, Document, EventTarget, Node, NodeId, PinScope, ProjectedBuilder,
};
use xsd_parser_xpath::stream::Anchor;
use xsd_parser_xpath::{DynamicContext, EvalError};

use super::location::Location;
use super::rule::{RuleId, RuleSet};
use super::sink::RuleSink;
use super::Resolver;

/// Evaluates the rules of a [`RuleSet`] on the events of one document.
///
/// Every element is matched against the contexts of the rules when it opens. The tests of the
/// winning rule of a group run when everything they reach is complete, usually when the
/// context element closes, on a tree that holds only the nodes the rules need. The outcome of
/// every test goes to the [`RuleSink`] together with the location of the context element.
pub struct RuleStream<'r, S: RuleSink> {
    /// The rules to evaluate.
    rules: &'r RuleSet,
    /// Provides the functions the evaluator does not know.
    resolver: Option<&'r Resolver>,
    /// Receives the outcomes.
    sink: S,
    /// Builds the tree of the nodes the rules need.
    builder: ProjectedBuilder<'r>,
    /// The location of the open elements.
    location: Location,
    /// Work by the depth of the element whose close triggers it, `0` is the end of the document.
    pending: BTreeMap<usize, Vec<Work>>,
}

impl<'r, S: RuleSink> RuleStream<'r, S> {
    /// Creates a stream that reports to `sink`. Functions the compiled programs call that the
    /// evaluator does not know are resolved by `resolver`.
    pub fn new(rules: &'r RuleSet, resolver: Option<&'r Resolver>, sink: S) -> Self {
        Self {
            rules,
            resolver,
            sink,
            builder: ProjectedBuilder::new(&rules.projections),
            location: Location::new(),
            pending: BTreeMap::new(),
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
            mut pending,
            ..
        } = self;
        let document = builder.finish()?;
        let work = take(&mut pending).into_values().flatten().collect();
        let mut run = Run::new(rules, resolver, &document, Some(0), &mut pending, &mut sink);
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

        let depth = self.builder.depth();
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
                work.push(Work::Decide(Decision {
                    group,
                    node,
                    depth,
                    location: self.location.path(),
                    candidates,
                    next: 0,
                }));
            }
        }
        for _ in &work {
            self.builder.pin(node, PinScope::Subtree);
        }

        self.run(None, work);

        Ok(())
    }

    fn end(&mut self, event: &Event<'_>) -> Result<(), StreamError> {
        let depth = self.builder.depth();
        self.builder.event(event)?;
        let work = self.pending.remove(&depth).unwrap_or_default();
        self.run(Some(depth), work);
        self.location.pop();

        Ok(())
    }

    fn run(&mut self, closing: Option<usize>, work: Vec<Work>) {
        let mut run = Run::new(
            self.rules,
            self.resolver,
            self.builder.document(),
            closing,
            &mut self.pending,
            &mut self.sink,
        );
        run.process(work);
        let released = run.released;
        for node in released {
            self.builder.unpin(node, PinScope::Subtree);
        }
    }
}

impl<S: RuleSink> Debug for RuleStream<'_, S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("RuleStream")
            .field("rules", &self.rules)
            .field("builder", &self.builder)
            .field("pending", &self.pending)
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
    /// The rules whose structure matches, in rule order.
    candidates: Vec<usize>,
    /// The first candidate not yet ruled out.
    next: usize,
}

/// The tests of the winning rule for one element.
#[derive(Debug)]
struct Evaluation {
    /// The winning rule.
    rule: RuleId,
    /// The context element.
    node: NodeId,
    /// The location of the context element.
    location: String,
}

/// One batch of work on a document state.
struct Run<'a, S: RuleSink> {
    /// The rules to evaluate.
    rules: &'a RuleSet,
    /// Provides the functions the evaluator does not know.
    resolver: Option<&'a Resolver>,
    /// The projected tree the batch works on.
    document: &'a Document,
    /// The depth of the element that just closed, `0` at the end of the document, `None` when an
    /// element opens.
    closing: Option<usize>,
    /// The work that has to wait, by the depth of the element whose close triggers it.
    pending: &'a mut BTreeMap<usize, Vec<Work>>,
    /// Receives the outcomes.
    sink: &'a mut S,
    /// The evaluations that can run now.
    ready: Vec<Evaluation>,
    /// The nodes whose pin this batch is done with.
    released: Vec<NodeId>,
}

impl<'a, S: RuleSink> Run<'a, S> {
    fn new(
        rules: &'a RuleSet,
        resolver: Option<&'a Resolver>,
        document: &'a Document,
        closing: Option<usize>,
        pending: &'a mut BTreeMap<usize, Vec<Work>>,
        sink: &'a mut S,
    ) -> Self {
        Self {
            rules,
            resolver,
            document,
            closing,
            pending,
            sink,
            ready: Vec::new(),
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
            self.released.push(evaluation.node);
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
                    self.pending
                        .entry(at)
                        .or_default()
                        .push(Work::Decide(decision));

                    return;
                }
                if !self.predicates_match(id, decision.node) {
                    decision.next = decision.next.saturating_add(1);
                    continue;
                }
            }

            let at = depth_of(plan.evaluate, decision.depth);
            let evaluation = Evaluation {
                rule: id,
                node: decision.node,
                location: decision.location,
            };
            if self.complete(at) {
                self.ready.push(evaluation);
            } else {
                self.pending
                    .entry(at)
                    .or_default()
                    .push(Work::Evaluate(evaluation));
            }

            return;
        }

        self.released.push(decision.node);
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
        let ctx = DynamicContext::new(self.document.node(node)?);

        Some(match self.resolver {
            Some(resolver) => ctx.resolver(resolver),
            None => ctx,
        })
    }

    fn evaluate(&mut self, evaluation: &Evaluation) {
        let Some(rule) = self.rules.rule(evaluation.rule) else {
            return;
        };
        let Some(mut ctx) = self.context(evaluation.node) else {
            let error = EvalError::new(
                "XPDY0002",
                "the context node is not part of the projected document",
            );
            for index in 0..rule.tests.len() {
                self.sink.result(
                    evaluation.rule,
                    index,
                    &evaluation.location,
                    Err(error.clone()),
                );
            }

            return;
        };
        let mut failed: Option<EvalError> = None;
        for (name, value) in &rule.lets {
            match value.evaluate(&ctx) {
                Ok(value) => ctx = ctx.variable(name.clone(), value),
                Err(error) => {
                    failed = Some(error);
                    break;
                }
            }
        }

        for (index, test) in rule.tests.iter().enumerate() {
            let outcome = match &failed {
                Some(error) => Err(error.clone()),
                None => test
                    .evaluate(&ctx)
                    .and_then(|result| result.effective_boolean_value()),
            };
            self.sink
                .result(evaluation.rule, index, &evaluation.location, outcome);
        }
    }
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
