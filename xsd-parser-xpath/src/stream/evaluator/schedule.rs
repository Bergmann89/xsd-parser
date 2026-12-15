//! What waits for something that is not complete yet.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use crate::program::SlotValue;

use super::super::accumulator::AccumulatorId;
use super::super::plan::{PatternId, PlannedExpression, PlannedQuery, SlotRef};
use super::super::projection::Anchor;
use super::super::query::QueryId;
use super::store::PinScope;

/// What waits for something that is not complete yet.
pub(super) struct Schedule<H, T> {
    /// Work by the depth of the element whose close triggers it, `0` is the end of the document.
    pub(super) work: BTreeMap<usize, Vec<Work<H, T>>>,
    /// The accumulator results that expressions are waiting for.
    slots: HashMap<SlotKey, SlotEntry>,
    /// The tags of the expressions that fan out, by query and expression.
    pub(super) fan_out: BTreeMap<(QueryId, usize), Vec<Rc<T>>>,
}

impl<H, T> Schedule<H, T> {
    pub(super) fn new() -> Self {
        Self {
            work: BTreeMap::new(),
            slots: HashMap::new(),
            fan_out: BTreeMap::new(),
        }
    }

    /// Makes the instances the expressions of `query` read for an element opened with `scopes`
    /// wait for their results.
    pub(super) fn register(&mut self, query: &PlannedQuery, scopes: &[usize]) {
        for key in slot_keys(query, scopes) {
            self.slots.entry(key).or_default().refs += 1;
        }
    }

    /// Gives up the instances `register` made wait for.
    pub(super) fn discard(&mut self, query: &PlannedQuery, scopes: &[usize]) {
        for key in slot_keys(query, scopes) {
            self.release(key);
        }
    }

    /// Notes `tag` for `expression` of `query`, which fans out. The first tag makes the
    /// document-wide instances it reads wait for their results.
    pub(super) fn fan_out(
        &mut self,
        id: QueryId,
        expression: usize,
        query: &PlannedQuery,
        tag: Rc<T>,
    ) {
        let tags = self.fan_out.entry((id, expression)).or_default();
        let first = tags.is_empty();
        tags.push(tag);
        if first {
            if let Some(expression) = query.expressions.get(expression) {
                self.reserve(expression);
            }
        }
    }

    /// Makes the document-wide instances `expression` reads wait for their results.
    pub(super) fn reserve(&mut self, expression: &PlannedExpression) {
        for slot in expression.all_slots() {
            self.slots
                .entry(SlotKey::document(slot.accumulator))
                .or_default()
                .refs += 1;
        }
    }

    /// Stores the result of an instance if an expression waits for it. A document-wide result
    /// is kept either way: the expressions that read it may be decided after it arrives.
    pub(super) fn deliver(&mut self, key: SlotKey, value: SlotValue) {
        if key.scope.is_none() {
            self.slots.entry(key).or_default().value = Some(value);
        } else if let Some(entry) = self.slots.get_mut(&key) {
            entry.value = Some(value);
        }
    }

    /// The result of an instance, releasing the reference of the reader.
    pub(super) fn take(&mut self, key: SlotKey) -> Option<SlotValue> {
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

/// Work that waits for the close of an element.
pub(super) enum Work<H, T> {
    /// Whether the candidates of an element win is not complete yet.
    Decide(Decision<H, T>),
    /// The candidate is decided, its expressions wait for their nodes.
    Evaluate(Evaluation<H, T>),
}

/// The search for the winners among the candidates of one element.
pub(super) struct Decision<H, T> {
    /// The element the candidates apply to.
    pub(super) node: H,
    /// The depth of the element.
    pub(super) depth: usize,
    /// The serial numbers of the open elements when it opened, itself last: where the instances
    /// its expressions read live.
    pub(super) scopes: Rc<[usize]>,
    /// The patterns with predicates that match the element structurally, each with its outcome
    /// once it was evaluated.
    pub(super) patterns: Vec<(PatternId, Option<bool>)>,
    /// The candidates not decided yet, in query order.
    pub(super) pending: Vec<Candidate<T>>,
}

/// A query whose context matches an element structurally.
pub(super) struct Candidate<T> {
    /// The query.
    pub(super) query: QueryId,
    /// What the sink remembers about the candidate.
    pub(super) tag: Rc<T>,
}

/// The expressions of one winning candidate that run at the same time.
pub(super) struct Evaluation<H, T> {
    /// The winning query.
    pub(super) query: QueryId,
    /// The context element.
    pub(super) node: H,
    /// The tags the outcomes are reported for: the candidate's, or all of an expression that
    /// fans out.
    pub(super) tags: Vec<Rc<T>>,
    /// The serial numbers of the open elements when the context element opened, itself last.
    pub(super) scopes: Rc<[usize]>,
    /// The indices of the expressions to run.
    pub(super) expressions: Vec<usize>,
    /// What the evaluation keeps of the context element, `None` if none of its expressions reads
    /// it.
    pub(super) pin: Option<PinScope>,
}

/// An accumulator instance by accumulator and the serial number of its scope element, `None` for
/// the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct SlotKey {
    /// The accumulator.
    pub(super) accumulator: AccumulatorId,
    /// The serial number of the scope element, `None` for the document.
    pub(super) scope: Option<usize>,
}

impl SlotKey {
    /// The document-wide instance of `accumulator`.
    pub(super) fn document(accumulator: AccumulatorId) -> Self {
        Self {
            accumulator,
            scope: None,
        }
    }
}

/// The instance `slot` reads for an element opened with `scopes`, `None` if its scope lies above
/// the document node.
pub(super) fn slot_key(slot: &SlotRef, scopes: &[usize]) -> Option<SlotKey> {
    let up = match slot.anchor {
        Anchor::Context => 0,
        Anchor::Ancestor(levels) => levels,
        Anchor::DocumentEnd => return Some(SlotKey::document(slot.accumulator)),
    };
    let depth = scopes.len().checked_sub(up)?;
    let scope = depth.checked_sub(1).and_then(|at| scopes.get(at));

    Some(SlotKey {
        accumulator: slot.accumulator,
        scope: scope.copied(),
    })
}

/// The depth of the element whose close completes what `anchor` reaches from an element at
/// `depth`.
pub(super) fn depth_of(anchor: Anchor, depth: usize) -> usize {
    match anchor {
        Anchor::Context => depth,
        Anchor::Ancestor(levels) => depth.saturating_sub(levels),
        Anchor::DocumentEnd => 0,
    }
}

/// The instances the expressions of `query` that do not fan out read for an element opened with
/// `scopes`.
fn slot_keys<'p>(
    query: &'p PlannedQuery,
    scopes: &'p [usize],
) -> impl Iterator<Item = SlotKey> + 'p {
    query
        .expressions
        .iter()
        .filter(|expression| !expression.fans_out())
        .flat_map(PlannedExpression::all_slots)
        .filter_map(|slot| slot_key(slot, scopes))
}

/// A result expressions wait for and how many of them do.
#[derive(Default)]
struct SlotEntry {
    /// The number of evaluations that have not read the result yet.
    refs: usize,
    /// The result, once the instance has ended.
    value: Option<SlotValue>,
}
