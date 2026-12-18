//! The evaluator: many queries in one pass over a node store.

mod run;
mod schedule;
mod store;

#[cfg(feature = "roxmltree")]
mod rox;

use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::mem::take;
use std::rc::Rc;
use std::sync::Arc;

use xsd_parser_types::xml::{DateTime, OperationError};

use crate::node::QName;

use super::accumulator::{Accumulators, Finished};
use super::pattern::Pattern;
use super::plan::{PatternId, QueryPlan};
use super::projection::{Automaton, Content, Hold, StateId};
use super::query::QueryId;

pub use self::run::Outcome;
pub use self::store::{NodeOf, NodeStore, NodeType, PinScope, QuerySink, Resolver};

#[cfg(feature = "roxmltree")]
pub use self::rox::{evaluate_rox, evaluate_rox_with, RoxStore};

use self::run::{Carried, Event, Run};
use self::schedule::{Candidate, Decision, Schedule, SlotKey, Work};

/// Evaluates the queries of a [`QueryPlan`] in one pass over the elements of a document.
///
/// A node source follows this contract:
///
/// 1. The document node is implicitly kept and pinned until [`finish`](Self::finish).
/// 2. [`open`](Self::open) is called for every element whose parent was kept, the root element
///    included, before the element is built. After `Drop` the source makes no call for the
///    element or anything inside it.
/// 3. [`start`](Self::start) follows after a kept element was built and [`end`](Self::end) at
///    its end, while the element and what its [`Need`] asked for still exist.
/// 4. Every node stays pinned through the [`NodeStore`] until it is unpinned.
/// 5. For [`Content::OwnText`] the source deletes the text when the first child element opens;
///    the answer for that child keeps it as a shell.
///
/// The evaluator stores handles and tags only, never nodes. A source that breaks the contract
/// gets wrong results without an error; only a missing context node is reported (`XPDY0002`).
pub struct Evaluator<'p, THandle, TTag> {
    /// The plan the pass follows.
    plan: &'p QueryPlan,
    /// The only path automaton of the pass.
    automaton: Automaton<'p>,
    /// The live accumulator instances.
    accumulators: Accumulators,
    /// The opened elements that were not dropped, outermost first.
    open: Vec<Open>,
    /// What waits for a close, for accumulator results and for the end of the document.
    schedule: Schedule<THandle, TTag>,
    /// The serial number the next opened element gets.
    serial: usize,
    /// The constant document variables once a run evaluated them, and the time input of the pass.
    carried: Carried,
}

impl<'p, THandle, TTag> Evaluator<'p, THandle, TTag>
where
    THandle: Copy + Ord,
{
    /// Answers what the source keeps of the element called `name`, whose parent was kept.
    pub fn open(&mut self, name: &QName) -> Need {
        let depth = self.open.len() + 1;
        let shell_hold = self
            .open
            .last_mut()
            .and_then(|parent| parent.shell_hold.take());
        let parent = self.open.last();
        let root = self.automaton.state(Automaton::ROOT);
        let inherited = match parent {
            Some(parent) => parent.keep_all.then_some(parent.base),
            None => root
                .needed()
                .filter(|_| root.content() == Content::Subtree)
                .map(|hold| hold.depth(depth)),
        };

        let from = parent.map_or(Automaton::ROOT, |parent| parent.state);
        let state = self.automaton.step(from, name);
        let info = self.automaton.state(state);
        let needed = info.needed().map(|hold| hold.depth(depth));
        let kept = parent.is_none()
            || inherited.is_some()
            || needed.is_some()
            || info.live()
            || shell_hold.is_some();
        if !kept && !info.runs() {
            return Need::Drop;
        }

        let keep_all = inherited.is_some() || info.content() == Content::Subtree;
        let own_text = !keep_all && info.content() == Content::OwnText;
        let hold = [inherited, needed, shell_hold]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(depth);
        let serial = self.serial;
        self.serial = self.serial.wrapping_add(1);
        self.open.push(Open {
            name: name.clone(),
            state,
            keep_all,
            shell_hold: own_text.then(|| info.own_text_hold().map_or(hold, |own| own.depth(depth))),
            base: hold,
            serial,
        });

        Need::Keep {
            content: if keep_all {
                Content::Subtree
            } else if own_text {
                Content::OwnText
            } else {
                Content::Element
            },
            hold: kept.then(|| match hold {
                0 => Hold::DocumentEnd,
                hold => Hold::Up(depth.saturating_sub(hold)),
            }),
        }
    }

    /// A kept element was built: starts its accumulators and registers the queries whose context
    /// pattern matches it.
    pub fn start<'r, TStore, TSink>(
        &mut self,
        element: THandle,
        store: &mut TStore,
        sink: &mut TSink,
        resolver: Option<&'r Resolver<'r, TStore>>,
    ) where
        TStore: NodeStore<Handle = THandle> + 'r,
        TSink: QuerySink<TStore, Tag = TTag>,
    {
        let Some(top) = self.open.last() else {
            return;
        };

        let names: Vec<&QName> = self.open.iter().map(|open| &open.name).collect();
        let reports = self.automaton.state(top.state).reports();
        if !reports.is_empty() {
            self.accumulators
                .start(&self.plan.accumulators, reports, &names);
        }

        let (candidates, patterns) = self.candidates(&top.name, &names);
        if candidates.is_empty() {
            return;
        }

        let Some(node) = store.node(element) else {
            return;
        };

        let scopes: Rc<[usize]> = self.open.iter().map(|open| open.serial).collect();
        let mut pending = Vec::new();
        for query in candidates {
            let Some(planned) = self.plan.query(query) else {
                continue;
            };

            self.schedule.register(planned, &scopes);
            pending.push(Candidate {
                query,
                tag: Rc::new(sink.candidate(query, element, node)),
            });
        }

        store.pin(element, PinScope::Node);
        let work = vec![Work::Decide(Decision {
            node: element,
            depth: names.len(),
            scopes,
            patterns,
            pending,
        })];

        self.run(None, element, work, store, sink, resolver);
    }

    /// A kept element ended: delivers the accumulator results of its scopes and runs what waited
    /// for it.
    pub fn end<'r, TStore, TSink>(
        &mut self,
        element: THandle,
        store: &mut TStore,
        sink: &mut TSink,
        resolver: Option<&'r Resolver<'r, TStore>>,
    ) where
        TStore: NodeStore<Handle = THandle> + 'r,
        TSink: QuerySink<TStore, Tag = TTag>,
    {
        let depth = self.open.len();
        let Some(top) = self.open.last() else {
            return;
        };

        let reports = self.automaton.state(top.state).reports();
        if let (false, Some(node)) = (reports.is_empty(), store.node(element)) {
            let names: Vec<&QName> = self.open.iter().map(|open| &open.name).collect();
            let finished = self.accumulators.end(
                &self.plan.accumulators,
                reports,
                &names,
                node,
                &self.carried.pass,
            );
            for Finished {
                accumulator,
                depth,
                value,
            } in finished
            {
                let scope = depth.checked_sub(1).and_then(|at| self.open.get(at));
                let scope = scope.map(|open| open.serial);
                self.schedule.deliver(SlotKey { accumulator, scope }, value);
            }
        }

        let work = self.schedule.work.remove(&depth).unwrap_or_default();
        self.run(Some(depth), element, work, store, sink, resolver);
        self.open.pop();
    }

    /// The document ended: delivers the results of the document-wide accumulators and runs what
    /// waited for the end, the queries without context pattern and the expressions that fan out
    /// included.
    pub fn finish<'r, TStore, TSink>(
        mut self,
        document: THandle,
        store: &mut TStore,
        sink: &mut TSink,
        resolver: Option<&'r Resolver<'r, TStore>>,
    ) where
        TStore: NodeStore<Handle = THandle> + 'r,
        TSink: QuerySink<TStore, Tag = TTag>,
    {
        let mut pending = Vec::new();
        if let Some(node) = store.node(document) {
            for query in self.plan.document_queries() {
                let Some(planned) = self.plan.query(query) else {
                    continue;
                };

                self.schedule.register(planned, &[]);
                pending.push(Candidate {
                    query,
                    tag: Rc::new(sink.candidate(query, document, node)),
                });
            }
        }

        if !pending.is_empty() {
            // Decided before the results arrive: launching a fan-out makes its document-wide
            // instances wait for them.
            store.pin(document, PinScope::Node);
            let decision = Decision {
                node: document,
                depth: 0,
                scopes: Rc::default(),
                patterns: Vec::new(),
                pending,
            };

            self.run(
                None,
                document,
                vec![Work::Decide(decision)],
                store,
                sink,
                resolver,
            );
        }

        for finished in self
            .accumulators
            .finish(&self.plan.accumulators, &self.carried.pass)
        {
            self.schedule
                .deliver(SlotKey::document(finished.accumulator), finished.value);
        }

        let work = take(&mut self.schedule.work)
            .into_values()
            .flatten()
            .collect();

        self.run(Some(0), document, work, store, sink, resolver);
    }

    /// Sets the implicit time zone of the pass, the offset to UTC in minutes. It is UTC by
    /// default.
    ///
    /// # Errors
    ///
    /// Fails if the offset is beyond 14 hours.
    pub fn implicit_timezone(mut self, minutes: i16) -> Result<Self, OperationError> {
        Arc::make_mut(&mut self.carried.pass).set_implicit_timezone(minutes)?;

        Ok(self)
    }

    /// Sets the date and time `current-dateTime` and its relatives return, for every query of
    /// the pass. Without it the system clock is read when an expression first asks for the
    /// time, and the value is kept for the whole pass. A value without a time zone is in the
    /// implicit one.
    ///
    /// # Errors
    ///
    /// Fails if `value` is no `xs:dateTime`.
    pub fn current_date_time(mut self, value: DateTime) -> Result<Self, OperationError> {
        Arc::make_mut(&mut self.carried.pass).set_current_date_time(value)?;

        Ok(self)
    }

    pub(super) fn new(plan: &'p QueryPlan) -> Self {
        let mut schedule = Schedule::new();
        for variable in plan.variables() {
            for expression in &variable.query.expressions {
                schedule.reserve(expression);
            }
        }

        Self {
            plan,
            automaton: Automaton::new(&plan.projections),
            accumulators: Accumulators::new(&plan.accumulators),
            open: Vec::new(),
            schedule,
            serial: 0,
            carried: Carried::new(plan.variables().len()),
        }
    }

    /// The queries whose context matches the element structurally and are not excluded by a
    /// pattern without predicates, and the patterns with predicates among their contexts and
    /// exclusions that match it structurally. `names` are the open elements, the element last.
    fn candidates(
        &self,
        name: &QName,
        names: &[&QName],
    ) -> (Vec<QueryId>, Vec<(PatternId, Option<bool>)>) {
        let mut structural: Vec<(PatternId, bool)> = Vec::new();
        let mut matches = |id: PatternId| match structural.iter().find(|(known, _)| *known == id) {
            Some(&(_, matched)) => matched,
            None => {
                let matched = self
                    .plan
                    .pattern(id)
                    .is_some_and(|planned| Pattern::matches(&planned.pattern, names));
                structural.push((id, matched));

                matched
            }
        };

        let mut candidates = Vec::new();
        let mut patterns: Vec<(PatternId, Option<bool>)> = Vec::new();
        for &id in self.plan.candidates(&name.local) {
            let Some(query) = self.plan.query(id) else {
                continue;
            };

            let Some(context) = query.context else {
                continue;
            };

            let excluded = query
                .excluding
                .iter()
                .any(|&pattern| !self.plan.is_predicated(pattern) && matches(pattern));
            if !matches(context) || excluded {
                continue;
            }

            candidates.push(id);
            for &pattern in query.excluding.iter().chain([&context]) {
                let listed = patterns.iter().any(|&(known, _)| known == pattern);
                if self.plan.is_predicated(pattern) && matches(pattern) && !listed {
                    patterns.push((pattern, None));
                }
            }
        }

        (candidates, patterns)
    }

    /// Runs `work` on the state of `store` and applies the pins it took and released.
    fn run<'r, TStore, TSink>(
        &mut self,
        closing: Option<usize>,
        current: THandle,
        work: Vec<Work<THandle, TTag>>,
        store: &mut TStore,
        sink: &mut TSink,
        resolver: Option<&'r Resolver<'r, TStore>>,
    ) where
        TStore: NodeStore<Handle = THandle> + 'r,
        TSink: QuerySink<TStore, Tag = TTag>,
    {
        let (pinned, released) = {
            let mut run = Run::new(
                self.plan,
                resolver,
                &*store,
                Event {
                    element: current,
                    closing,
                },
                &mut self.schedule,
                sink,
                &mut self.carried,
            );

            run.process(work);

            (run.pinned, run.released)
        };

        for (node, scope) in pinned {
            store.pin(node, scope);
        }

        for (node, scope) in released {
            store.unpin(node, scope);
        }
    }
}

impl<THandle, TTag> Debug for Evaluator<'_, THandle, TTag> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Evaluator")
            .field("open", &self.open.len())
            .finish_non_exhaustive()
    }
}

/// What a node source keeps of an element, the answer of [`Evaluator::open`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    /// Nothing at or below the element is needed: keep no node beyond its end, handle its end
    /// yourself and make no evaluator call for it or anything inside it.
    Drop,
    /// Call `start` and `end` for the element and `open` for its children.
    Keep {
        /// What is kept of the element besides itself and its attributes, see [`Content`].
        content: Content,
        /// How long the element with its attributes is kept: `Some(Hold::Up(n))` until the
        /// `n`-th ancestor ends (`Up(0)`: the element itself), `Some(Hold::DocumentEnd)` until
        /// `finish`. `None`: the element is only passed through, it needs no attributes and
        /// nothing of it after its end.
        hold: Option<Hold>,
    },
}

/// An element `open` answered with `Keep`.
struct Open {
    /// Cloned once per opened element: `open` has no store to read ancestors from, and
    /// `XNode::name` gives a `NameRef`, not the `&QName` that `Pattern::matches` and
    /// `Accumulators::start` borrow.
    name: QName,
    /// The state of the element in the automaton.
    state: StateId,
    /// Whether the whole subtree is kept.
    keep_all: bool,
    /// The hold depth of the shell child of a [`Content::OwnText`] element.
    shell_hold: Option<usize>,
    /// The depth whose end ends the need of nodes kept only for an enclosing subtree, 0 for the
    /// document end.
    base: usize,
    /// Unique per opened element of this pass: identifies the accumulator instance scoped to
    /// it, so the slot map needs no `Hash` bound on the handle.
    serial: usize,
}
