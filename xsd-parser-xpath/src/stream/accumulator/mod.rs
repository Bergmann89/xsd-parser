//! Streamable subexpressions of a test, computed while the events of a document pass by.
//!
//! [`RuleSplit`] decomposes the programs of a rule into [`Accumulator`]s and a rest program.
//! An accumulator is a streamable subexpression such as `count(//line)`; the rest program reads
//! its result through a slot and runs on the projected tree with the unchanged evaluator, so
//! the nodes the accumulators read need not be kept. [`AccumulatorPlan`] registers the
//! accumulators in the path automaton of a [`ProjectionSet`] as report paths, and
//! [`Accumulators`] folds the elements the automaton reports into one result per scope
//! instance, delivered as [`Finished`] when the instance ends. An accumulator never fails: its
//! error is part of its value and surfaces only when the rest program reads it.
//!
//! This is the low-level API of the `Hybrid` strategy of `xsd-parser-types`, in the style of
//! [`Automaton`](super::Automaton), not for typical `XPath` users.

mod fold;
mod runtime;
mod split;

pub use self::runtime::{Accumulators, Finished};
pub use self::split::{RuleSplit, Split};

use crate::program::Program;

use super::automaton::{NfaPath, ProjectionSet, ReportId};
use super::pattern::Pattern;
use super::projection::{Anchor, NeedStep, Start};
use super::Hold;

/// A streamable subexpression of a test with the state it needs, computed by
/// [`Accumulators`] while the events pass by.
#[derive(Debug, Clone)]
pub struct Accumulator {
    /// Where the instance lives.
    scope: Scope,
    /// The paths from the scope element to the candidate elements.
    candidates: Vec<Vec<NeedStep>>,
    /// Per candidate, the items that are folded; `None` is the candidate itself.
    value: Option<Program>,
    /// How the items are combined.
    fold: FoldKind,
}

impl Accumulator {
    /// When the instance a rule match reads is final, relative to the rule context.
    #[must_use]
    pub fn anchor(&self) -> Anchor {
        match self.scope {
            Scope::Context { up: 0 } => Anchor::Context,
            Scope::Context { up } => Anchor::Ancestor(up),
            Scope::Document => Anchor::DocumentEnd,
        }
    }
}

/// Identifies an accumulator registered in an [`AccumulatorPlan`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccumulatorId(usize);

/// The accumulators of all rules of one stream and the report ids they get in the automaton.
#[derive(Debug, Default)]
pub struct AccumulatorPlan {
    /// One node per registered accumulator.
    nodes: Vec<PlanNode>,
    /// What each report id stands for: the index of the node and the role of the element.
    reports: Vec<(usize, Role)>,
}

impl AccumulatorPlan {
    /// Creates an empty plan.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `accumulator` for the rule context `pattern` in `set`: report paths for its
    /// scope and candidate elements, and keep paths for what its value program reads from a
    /// candidate.
    pub fn add(
        &mut self,
        pattern: &Pattern,
        accumulator: &Accumulator,
        set: &mut ProjectionSet,
    ) -> AccumulatorId {
        let node = self.nodes.len();
        let scope_id = self.report(node, Role::Scope);
        let candidate_id = self.report(node, Role::Candidate);
        let needs = accumulator.value.as_ref().map(Program::projection);
        let mut opens_at_document = false;
        for (rooted, steps) in pattern.paths() {
            let Some(prefix) = accumulator.scope.prefix(rooted, &steps) else {
                continue;
            };
            opens_at_document |= prefix.is_empty() || prefix == [NeedStep::Descendants];
            if !prefix.is_empty() {
                set.push(NfaPath::report_path(prefix.clone(), scope_id));
            }
            for candidate in &accumulator.candidates {
                let path: Vec<NeedStep> = prefix.iter().chain(candidate).cloned().collect();
                set.push(NfaPath::report_path(path.clone(), candidate_id));
                let Some(needs) = &needs else {
                    continue;
                };
                set.push(NfaPath::keep_path(path.clone(), false, Hold::Up(0)));
                for need in needs.needs() {
                    if need.start != (Start::Context { up: 0 }) {
                        continue;
                    }
                    // The distance from a descendant match to the candidate is not fixed, so
                    // these nodes are held to the document end (memory only, not the results).
                    let hold = if need.steps.contains(&NeedStep::Descendants) {
                        Hold::DocumentEnd
                    } else {
                        Hold::Up(need.steps.len())
                    };
                    let steps = path.iter().chain(&need.steps).cloned().collect();
                    set.push(NfaPath::keep_path(steps, need.subtree, hold));
                }
            }
        }
        self.nodes.push(PlanNode {
            accumulator: accumulator.clone(),
            opens_at_document: opens_at_document || accumulator.scope == Scope::Document,
        });

        AccumulatorId(node)
    }

    fn report(&mut self, node: usize, role: Role) -> ReportId {
        self.reports.push((node, role));

        ReportId::new(self.reports.len().saturating_sub(1))
    }
}

/// Where an accumulator's instance lives, relative to the rule context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scope {
    /// The context element (`up == 0`) or its ancestor `up` levels above.
    Context {
        /// Number of parent steps.
        up: usize,
    },
    /// The document node: one instance per stream.
    Document,
}

impl Scope {
    /// The path from the document node to the scope element for the pattern alternative
    /// `steps`, `None` if it lies above the document node of a rooted alternative. Empty if the
    /// scope is the document node.
    fn prefix(self, rooted: bool, steps: &[NeedStep]) -> Option<Vec<NeedStep>> {
        let Self::Context { up } = self else {
            return Some(Vec::new());
        };
        if rooted && up > steps.len() {
            return None;
        }
        let mut prefix = if rooted {
            Vec::new()
        } else {
            vec![NeedStep::Descendants]
        };
        prefix.extend(steps.iter().take(steps.len().saturating_sub(up)).cloned());

        Some(prefix)
    }
}

/// How the items of the candidates are combined.
#[derive(Debug, Clone)]
enum FoldKind {
    /// The number of items.
    Count,
    /// Whether there is an item.
    Exists,
}

/// A registered accumulator.
#[derive(Debug)]
struct PlanNode {
    /// The accumulator.
    accumulator: Accumulator,
    /// Whether the instance of the document node can be the scope of a match. The automaton
    /// reports elements only, so such an instance exists from the start of the stream.
    opens_at_document: bool,
}

/// What an element reported by the automaton is for an accumulator.
#[derive(Debug, Clone, Copy)]
enum Role {
    /// The element is the scope of an instance.
    Scope,
    /// The element is a candidate for the instances above it.
    Candidate,
}
