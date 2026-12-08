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
//! [`QueryPlan::with_accumulators`](super::QueryPlan::with_accumulators) uses them.

mod fold;
mod keyed;
mod runtime;
mod split;

pub(crate) use self::runtime::{Accumulators, Finished};
pub(crate) use self::split::{RuleSplit, Split};

use crate::node::QName;
use crate::program::{CompareOp, Ir, Program};
use crate::value::{AtomicValue, KeyType};

use super::pattern::Pattern;
use super::projection::{
    Anchor, Content, NeedStep, NfaPath, Projection, ProjectionSet, ReportId, Start,
};
use super::Hold;

/// A streamable subexpression of a test with the state it needs, computed by
/// [`Accumulators`] while the events pass by.
#[derive(Debug, Clone)]
pub(crate) struct Accumulator {
    /// Where the instance lives.
    scope: Scope,
    /// The paths from the scope element to the candidate elements.
    candidates: Vec<Vec<NeedStep>>,
    /// The predicate of the candidate, evaluated on its projected subtree when it closes. Its
    /// slots are accumulators of their own, scoped to the candidate.
    filter: Option<Box<Split>>,
    /// Per candidate, the source items; `None` is the candidate itself.
    value: Option<Program>,
    /// What is done with the source items of a candidate.
    per_item: PerItem,
    /// The key of a keyed accumulator.
    key: Option<Key>,
    /// The conjuncts of the predicate behind the key comparison, evaluated on the candidate
    /// after its key, with the slots of the accumulators of `filter`.
    after: Option<Program>,
    /// How the items of the candidates are combined.
    fold: FoldKind,
}

impl Accumulator {
    /// When the instance a rule match reads is final, relative to the rule context.
    #[must_use]
    pub(crate) fn anchor(&self) -> Anchor {
        match self.scope {
            Scope::Context { up: 0 } => Anchor::Context,
            Scope::Context { up } => Anchor::Ancestor(up),
            Scope::Document => Anchor::DocumentEnd,
        }
    }

    /// What the programs run on a candidate read of its subtree.
    fn projections(&self) -> Vec<Projection> {
        let candidate = Program::from_ir(Ir::ContextItem);
        let bound = |var: &QName, program: &Program| {
            program.projection_with(&[(var.clone(), candidate.clone())])
        };
        let mut all: Vec<Projection> = self.value.iter().map(Program::projection).collect();
        all.extend(self.filter.iter().map(|filter| filter.rest().projection()));
        all.extend(self.key.iter().map(|key| key.path.projection()));
        all.extend(self.after.iter().map(Program::projection));
        match &self.per_item {
            PerItem::For { var, program } | PerItem::Quantified { var, program, .. } => {
                all.push(bound(var, program));
            }
            PerItem::Items | PerItem::Compare { .. } => {}
        }

        all
    }
}

/// What is done with the source items of a candidate.
#[derive(Debug, Clone)]
enum PerItem {
    /// The items are what the fold combines.
    Items,
    /// `for $var in items return program`: the results are what the fold combines.
    For {
        /// The variable bound to each item.
        var: QName,
        /// The body, evaluated with the variable bound.
        program: Program,
    },
    /// `some` or `every`: a candidate decides if an item makes `program` true (`some`) or false
    /// (`every`).
    Quantified {
        /// Whether the quantifier is `every`.
        every: bool,
        /// The variable bound to each item.
        var: QName,
        /// The condition, evaluated with the variable bound.
        program: Program,
    },
    /// A general comparison of the items with literals: a candidate decides if some pair
    /// compares true.
    Compare {
        /// The operator.
        op: CompareOp,
        /// The atomized literals.
        literals: Vec<AtomicValue>,
        /// Whether the literals are the left operand.
        literal_left: bool,
    },
}

/// The key of a keyed accumulator: the candidates are folded under the values of the path
/// `K` of their predicate `K = E`.
#[derive(Debug, Clone)]
struct Key {
    /// `K` relative to the candidate.
    path: Program,
    /// The type of the values of `K`.
    key_type: KeyType,
    /// Whether the predicate is a value comparison (`eq`) instead of a general one.
    value_comparison: bool,
    /// Whether `K` is the left operand.
    key_first: bool,
}

/// Identifies an accumulator registered in an [`AccumulatorPlan`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct AccumulatorId(usize);

/// The accumulators of all rules of one stream and the report ids they get in the automaton.
#[derive(Debug, Default)]
pub(crate) struct AccumulatorPlan {
    /// One node per registered accumulator, nested ones after the one they belong to.
    nodes: Vec<PlanNode>,
    /// What each report id stands for: the index of the node and the role of the element.
    reports: Vec<(usize, Role)>,
}

impl AccumulatorPlan {
    /// Creates an empty plan.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Registers `accumulator` for the rule context `pattern` in `set`: report paths for its
    /// scope and candidate elements, and keep paths for what its programs read from a
    /// candidate. Accumulators nested in its filter are registered with it.
    pub(crate) fn add(
        &mut self,
        pattern: &Pattern,
        accumulator: &Accumulator,
        set: &mut ProjectionSet,
    ) -> AccumulatorId {
        let scopes: Vec<Vec<NeedStep>> = pattern
            .paths()
            .filter_map(|(rooted, steps)| accumulator.scope.prefix(rooted, &steps))
            .collect();
        let opens_at_document = accumulator.scope == Scope::Document
            || scopes
                .iter()
                .any(|prefix| prefix.is_empty() || *prefix == [NeedStep::Descendants]);
        let node = self.register(accumulator, &scopes, None, set);
        if let Some(planned) = self.nodes.get_mut(node) {
            planned.opens_at_document = opens_at_document;
        }

        AccumulatorId(node)
    }

    /// Registers `accumulator` whose scope elements are at the paths `scopes` from the document
    /// node, nested in the accumulator `parent` if any.
    fn register(
        &mut self,
        accumulator: &Accumulator,
        scopes: &[Vec<NeedStep>],
        parent: Option<usize>,
        set: &mut ProjectionSet,
    ) -> usize {
        let node = self.nodes.len();
        let level = parent
            .and_then(|parent| self.nodes.get(parent))
            .map_or(0, |parent| parent.level.saturating_add(1));
        self.nodes.push(PlanNode {
            accumulator: accumulator.clone(),
            parent,
            level,
            children: Vec::new(),
            opens_at_document: false,
        });
        let scope_id = self.report(node, Role::Scope);
        let candidate_id = self.report(node, Role::Candidate);
        let needs = accumulator.projections();
        let mut candidate_paths = Vec::new();
        for prefix in scopes {
            if !prefix.is_empty() {
                set.push(NfaPath::report_path(prefix.clone(), scope_id));
            }
            for candidate in &accumulator.candidates {
                let path: Vec<NeedStep> = prefix.iter().chain(candidate).cloned().collect();
                set.push(NfaPath::report_path(path.clone(), candidate_id));
                if !needs.is_empty() {
                    set.push(NfaPath::keep_path(
                        path.clone(),
                        Content::Element,
                        Hold::Up(0),
                    ));
                }
                for need in needs.iter().flat_map(Projection::needs) {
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
                    set.push(NfaPath::keep_path(steps, need.content, hold));
                }
                candidate_paths.push(path);
            }
        }
        if let Some(filter) = &accumulator.filter {
            let children = filter
                .accumulators()
                .iter()
                .map(|nested| self.register(nested, &candidate_paths, Some(node), set))
                .collect();
            if let Some(planned) = self.nodes.get_mut(node) {
                planned.children = children;
            }
        }

        node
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
    /// The sum of the items.
    Sum,
    /// The average of the items.
    Avg,
    /// The minimum of the items.
    Min,
    /// The maximum of the items.
    Max,
    /// The distinct items, combined by the inner fold.
    Distinct(Box<FoldKind>),
    /// The item, if there is exactly one.
    Single,
    /// Whether some candidate decides.
    Any,
    /// Whether no candidate decides, for `every`: a candidate decides if it fails the test.
    All,
}

impl FoldKind {
    /// Whether the fold looks at the values of the items, not only at their number.
    fn needs_values(&self) -> bool {
        !matches!(self, Self::Count | Self::Exists)
    }
}

/// A registered accumulator.
#[derive(Debug)]
struct PlanNode {
    /// The accumulator.
    accumulator: Accumulator,
    /// The accumulator whose filter this one is nested in.
    parent: Option<usize>,
    /// How deeply it is nested, `0` for the accumulator of a test.
    level: usize,
    /// The accumulators nested in its filter, in the slot order of the filter.
    children: Vec<usize>,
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
