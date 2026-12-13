//! The live accumulator instances of one stream.

use std::borrow::Borrow;
use std::cmp::Reverse;

use crate::node::{NameRef, QName, XNode};
use crate::program::{DynamicContext, Program};
use crate::value::{AtomicValue, EvalError, Item, Sequence, SlotValue};

use super::super::projection::{NeedStep, ReportId};
use super::fold::{Failure, Fold, Items, Outcome, Stage};
use super::keyed::{After, KeyedFold};
use super::{Accumulator, AccumulatorId, AccumulatorPlan, PerItem, Role};

/// The live accumulator instances of one stream, fed with the automaton reports of every
/// element.
#[derive(Debug)]
pub(crate) struct Accumulators {
    /// Per plan node the open instances, innermost last.
    open: Vec<Vec<Instance>>,
}

impl Accumulators {
    /// Creates the state of a stream: the instances of the document node are open from the
    /// start.
    #[must_use]
    pub(crate) fn new(plan: &AccumulatorPlan) -> Self {
        let open = plan
            .nodes
            .iter()
            .map(|node| {
                if node.opens_at_document {
                    vec![Instance::new(0, &node.accumulator)]
                } else {
                    Vec::new()
                }
            })
            .collect();

        Self { open }
    }

    /// An element opened. `reports` are the reports of the automaton state of the element and
    /// `open` the names of the open elements, outermost first, the element itself last.
    pub(crate) fn start<Q>(&mut self, plan: &AccumulatorPlan, reports: &[ReportId], open: &[Q])
    where
        Q: Borrow<QName>,
    {
        for &report in reports {
            let Some(&(index, role)) = plan.reports.get(report.index()) else {
                continue;
            };
            let (Some(planned), Some(instances)) =
                (plan.nodes.get(index), self.open.get_mut(index))
            else {
                continue;
            };
            match role {
                Role::Scope => instances.push(Instance::new(open.len(), &planned.accumulator)),
                Role::Candidate => {
                    for instance in instances {
                        if instance.reads(&planned.accumulator, open) {
                            instance.frames.push(Vec::new());
                        }
                    }
                }
            }
        }
    }

    /// An element closed. `reports` and `open` are the ones of its start, `node` is the element
    /// as the evaluator sees it. Returns the instances that end with the element.
    pub(crate) fn end<'a, N, Q>(
        &mut self,
        plan: &AccumulatorPlan,
        reports: &[ReportId],
        open: &[Q],
        node: N,
    ) -> Vec<Finished>
    where
        N: XNode<'a>,
        Q: Borrow<QName>,
    {
        let mut roles: Vec<(usize, Role)> = reports
            .iter()
            .filter_map(|report| plan.reports.get(report.index()).copied())
            .collect();
        roles.sort_by_key(|&(index, role)| {
            let level = plan.nodes.get(index).map_or(0, |planned| planned.level);

            (Reverse(level), index, matches!(role, Role::Scope))
        });

        let mut nested: Vec<(usize, SlotValue)> = Vec::new();
        let mut finished = Vec::new();
        for (index, role) in roles {
            match role {
                Role::Candidate => self.candidate(plan, index, open, node, &nested),
                Role::Scope => {
                    let Some(instance) = self.ending(index, open.len()) else {
                        continue;
                    };
                    let value = instance.state.finish();
                    if plan
                        .nodes
                        .get(index)
                        .is_some_and(|node| node.parent.is_some())
                    {
                        nested.push((index, value));
                    } else {
                        finished.push(Finished {
                            accumulator: AccumulatorId(index),
                            depth: instance.depth,
                            value,
                        });
                    }
                }
            }
        }

        finished
    }

    /// The document ended: returns the instances of the document node.
    pub(crate) fn finish(&mut self, plan: &AccumulatorPlan) -> Vec<Finished> {
        let mut finished = Vec::new();
        for (index, instances) in self.open.iter_mut().enumerate() {
            if plan
                .nodes
                .get(index)
                .is_some_and(|node| node.opens_at_document)
            {
                finished.extend(instances.pop().map(|instance| Finished {
                    accumulator: AccumulatorId(index),
                    depth: instance.depth,
                    value: instance.state.finish(),
                }));
            }
        }

        finished
    }

    /// The value of an instance of the accumulator `id` that saw nothing.
    #[must_use]
    pub(crate) fn empty(plan: &AccumulatorPlan, id: AccumulatorId) -> SlotValue {
        match plan.nodes.get(id.0) {
            Some(node) => Instance::new(0, &node.accumulator).state.finish(),
            None => SlotValue::missing(),
        }
    }

    /// The innermost instance of the plan node `index` if its scope element is the one at
    /// `depth`.
    fn ending(&mut self, index: usize, depth: usize) -> Option<Instance> {
        let instances = self.open.get_mut(index)?;
        if instances.last()?.depth == depth {
            return instances.pop();
        }

        None
    }

    /// The candidate element `node` closed: folds it into every instance it is a candidate of.
    /// `nested` are the results of the instances nested in its filter that end with it.
    fn candidate<'a, N, Q>(
        &mut self,
        plan: &AccumulatorPlan,
        index: usize,
        open: &[Q],
        node: N,
        nested: &[(usize, SlotValue)],
    ) where
        N: XNode<'a>,
        Q: Borrow<QName>,
    {
        let (Some(planned), Some(instances)) = (plan.nodes.get(index), self.open.get_mut(index))
        else {
            return;
        };
        let mut entry: Option<Option<Entry>> = None;
        for instance in instances {
            if !instance.reads(&planned.accumulator, open) {
                continue;
            }
            let entry = entry
                .get_or_insert_with(|| {
                    let slots = planned
                        .children
                        .iter()
                        .map(|child| {
                            nested.iter().find(|(index, _)| index == child).map_or_else(
                                || {
                                    SlotValue::scalar(Err(EvalError::new(
                                        "XPDY0002",
                                        "an accumulator of the predicate did not end",
                                    )))
                                },
                                |(_, value)| value.clone(),
                            )
                        })
                        .collect();

                    planned.accumulator.evaluate(node, slots)
                })
                .clone();
            instance.close_candidate(entry);
        }
    }
}

/// The result of an accumulator instance that ended.
#[derive(Debug, Clone)]
pub(crate) struct Finished {
    /// The accumulator the instance belongs to.
    pub accumulator: AccumulatorId,
    /// The depth of the scope element, `0` for the document.
    pub depth: usize,
    /// The result.
    pub value: SlotValue,
}

/// One scope instance: its depth and what it folded so far.
#[derive(Debug)]
struct Instance {
    /// The depth of the scope element, `0` for the document.
    depth: usize,
    /// The items folded so far.
    state: State,
    /// The candidates that are open, outermost first, with the contributions of the candidates
    /// that closed inside them. A nested candidate closes before the one around it, but comes
    /// after it in document order.
    frames: Vec<Vec<Entry>>,
}

/// What an instance has folded, with or without keys.
#[derive(Debug)]
enum State {
    /// One fold.
    Plain(Fold),
    /// A fold per key.
    Keyed(Box<KeyedFold>),
}

/// What one candidate contributes to an instance.
#[derive(Debug, Clone)]
struct Entry {
    /// The atomized keys of the predicate, empty for an accumulator without keys.
    keys: Result<Vec<AtomicValue>, EvalError>,
    /// The items of the candidate or its error.
    outcome: Outcome,
    /// What the conjuncts behind the key make of the candidate.
    after: After,
}

impl Instance {
    fn new(depth: usize, accumulator: &Accumulator) -> Self {
        let state = match &accumulator.key {
            Some(key) => State::Keyed(Box::new(KeyedFold::new(&accumulator.fold, key))),
            None => State::Plain(Fold::new(&accumulator.fold)),
        };

        Self {
            depth,
            state,
            frames: Vec::new(),
        }
    }

    /// Whether an element with the open elements `open` is a candidate of this instance.
    fn reads<Q>(&self, accumulator: &Accumulator, open: &[Q]) -> bool
    where
        Q: Borrow<QName>,
    {
        let names = open.get(self.depth..).unwrap_or_default();

        accumulator
            .candidates
            .iter()
            .any(|steps| matches(steps, names))
    }

    /// The candidate that opened last closed with the contribution `own`, `None` if its
    /// predicate rejected it. A candidate inside another one waits for it to close.
    fn close_candidate(&mut self, own: Option<Entry>) {
        let mut entries: Vec<Entry> = own
            .into_iter()
            .chain(self.frames.pop().unwrap_or_default())
            .collect();
        match self.frames.last_mut() {
            Some(outer) => outer.append(&mut entries),
            None => {
                for entry in &entries {
                    self.state.add(entry);
                }
            }
        }
    }
}

impl State {
    fn add(&mut self, entry: &Entry) {
        match self {
            Self::Plain(fold) => fold.add(&entry.outcome),
            Self::Keyed(keyed) => keyed.absorb(&entry.keys, &entry.outcome, &entry.after),
        }
    }

    fn finish(self) -> SlotValue {
        match self {
            Self::Plain(fold) => SlotValue::scalar(fold.finish()),
            Self::Keyed(keyed) => keyed.finish(),
        }
    }
}

impl Accumulator {
    /// What the candidate `node` contributes, `None` if its predicate rejects it. `nested` are
    /// the results of the accumulators of the predicate.
    fn evaluate<'a, N>(&self, node: N, nested: Vec<SlotValue>) -> Option<Entry>
    where
        N: XNode<'a>,
    {
        let context = DynamicContext::new(node).slots(nested);
        if let Some(filter) = &self.filter {
            match filter
                .rest()
                .evaluate(&context)
                .and_then(|result| result.effective_boolean_value())
            {
                Ok(true) => {}
                Ok(false) => return None,
                Err(error) => {
                    let failure = Failure {
                        stage: Stage::Filter,
                        error,
                    };

                    let keys = match &self.key {
                        Some(_) => Err(failure.error.clone()),
                        None => Ok(Vec::new()),
                    };

                    return Some(Entry {
                        keys,
                        outcome: Err(failure),
                        after: After::Holds,
                    });
                }
            }
        }
        let keys = match &self.key {
            Some(key) => key
                .path
                .evaluate(&DynamicContext::new(node))
                .map(|keys| keys.atomize()),
            None => Ok(Vec::new()),
        };
        let after = match &self.after {
            None => After::Holds,
            Some(after) => match after
                .evaluate(&context)
                .and_then(|result| result.effective_boolean_value())
            {
                Ok(true) => After::Holds,
                Ok(false) => After::Fails,
                Err(error) => After::Raises(error),
            },
        };

        Some(Entry {
            keys,
            outcome: self.outcome(node),
            after,
        })
    }

    /// The items of the candidate `node`: its source items, put through the `for` body, the
    /// quantifier test or the comparison.
    fn outcome<'a, N>(&self, node: N) -> Outcome
    where
        N: XNode<'a>,
    {
        let source = match &self.value {
            None => Sequence::from(node),
            Some(program) => program
                .evaluate(&DynamicContext::new(node))
                .map_err(|error| Failure::new(Stage::Value, error))?,
        };

        match &self.per_item {
            PerItem::Items => Ok(self.items(&source)),
            PerItem::For { var, program } => {
                let mut results = Vec::new();
                for item in source.into_items() {
                    let result = bound(node, var, item, program)
                        .map_err(|error| Failure::new(Stage::Value, error))?;
                    results.extend(result.into_items());
                }

                Ok(self.items(&Sequence::from(results)))
            }
            PerItem::Quantified {
                every,
                var,
                program,
            } => {
                for item in source.into_items() {
                    let holds = bound(node, var, item, program)
                        .and_then(|result| result.effective_boolean_value())
                        .map_err(|error| Failure::new(Stage::Combine, error))?;
                    if holds != *every {
                        return Ok(Items::Decisive(true));
                    }
                }

                Ok(Items::Decisive(false))
            }
            PerItem::Compare {
                op,
                literals,
                literal_left,
            } => {
                let items = source.atomize();
                let decided = if *literal_left {
                    op.general(literals, &items)
                } else {
                    op.general(&items, literals)
                };

                decided
                    .map(Items::Decisive)
                    .map_err(|error| Failure::new(Stage::Combine, error))
            }
        }
    }

    fn items<'a, N>(&self, source: &Sequence<N>) -> Items
    where
        N: XNode<'a>,
    {
        if self.fold.needs_values() {
            Items::Atoms(source.atomize())
        } else {
            Items::Len(source.len())
        }
    }
}

impl Failure {
    fn new(stage: Stage, error: EvalError) -> Self {
        Self { stage, error }
    }
}

/// Evaluates `program` on `node` with `var` bound to `item`.
fn bound<'a, N>(
    node: N,
    var: &QName,
    item: Item<N>,
    program: &Program,
) -> Result<Sequence<N>, EvalError>
where
    N: XNode<'a>,
{
    let context = DynamicContext::new(node).variable(var.clone(), Sequence::from(vec![item]));

    program.evaluate(&context)
}

/// Whether `steps` lead exactly through `names`.
fn matches<Q>(steps: &[NeedStep], names: &[Q]) -> bool
where
    Q: Borrow<QName>,
{
    match steps.split_first() {
        None => names.is_empty(),
        Some((NeedStep::Child(test), rest)) => names.split_first().is_some_and(|(name, tail)| {
            test.matches_name(NameRef::from(name.borrow())) && matches(rest, tail)
        }),
        Some((NeedStep::Descendants, rest)) => {
            (0..=names.len()).any(|skip| matches(rest, names.get(skip..).unwrap_or_default()))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::slice::from_ref;

    use roxmltree::{Document, Node, NodeId};

    use crate::stream::Pattern;
    use crate::value::SlotValue;
    use crate::{DynamicContext, Expr, Program, QName, RoxNode, StaticContext};

    use super::super::super::projection::{Anchor, Automaton, Globals, ProjectionSet, StateId};

    use super::super::{AccumulatorId, AccumulatorPlan, RuleSplit};
    use super::Accumulators;

    #[test]
    fn counts_and_existence_equal_the_full_tree() {
        let xml = r#"<r><l t="a"><v>1</v><v>2</v><c>B</c></l><l t="b"><v>x</v><c>S</c><d/><d/><d/></l><l t="a"><v>3.5</v><k>19</k><k>19.00</k></l><s><l t="a"><v>4</v></l></s><rate>19</rate></r>"#;
        for test in [
            "count(l) = 3",
            "count(//l) = 4",
            "count(l/v) = 4",
            "count(l/@t) = 3",
            "exists(s/l/v)",
            "empty(l/e)",
            "not(l/d)",
            "boolean(//d)",
            "l/c and not(//q)",
        ] {
            streamed_equals_full("/r", test, xml);
        }
        streamed_equals_full("//v", "count(../v) = 2", xml);
        streamed_equals_full(
            "//i",
            "count(.//a) = 3",
            "<r><i><a>1</a><i><a>2</a></i><a>3</a></i></r>",
        );
        streamed_equals_full("/r", "count(../../x) = 0", xml);
    }

    /// Walks `xml` like a stream, feeds the automaton and the accumulators, evaluates the rest of
    /// `test` at every element `context` matches with its slots, and compares with the
    /// evaluation of `test` on the full tree.
    fn streamed_equals_full(context: &str, test: &str, xml: &str) {
        let ctx = StaticContext::new();
        let pattern = Pattern::compile(&Expr::parse(context).unwrap(), &ctx).unwrap();
        let program = Program::compile(&Expr::parse(test).unwrap(), &ctx).unwrap();
        let split = RuleSplit::new(&[], from_ref(&program)).tests()[0].clone();
        assert!(split.is_streamed(), "{test}");
        let mut set = ProjectionSet::new();
        set.add_pattern(&pattern, &Globals::default());
        let mut plan = AccumulatorPlan::new();
        let ids: Vec<AccumulatorId> = split
            .accumulators()
            .iter()
            .map(|accumulator| plan.add(&pattern, accumulator, &mut set))
            .collect();
        let document = Document::parse(xml).unwrap();
        let mut walk = Walk {
            automaton: Automaton::new(&set),
            plan: &plan,
            accumulators: Accumulators::new(&plan),
            pattern: &pattern,
            matches: Vec::new(),
            finished: HashMap::new(),
            open: Vec::new(),
            stack: Vec::new(),
        };
        walk.element(document.root(), Automaton::ROOT);
        for finished in walk.accumulators.finish(&plan) {
            walk.finished
                .insert((finished.accumulator, None), finished.value);
        }

        assert!(!walk.matches.is_empty(), "{test}");
        for (id, stack) in &walk.matches {
            let element = document.get_node(*id).unwrap();
            let slots = split
                .accumulators()
                .iter()
                .zip(&ids)
                .map(|(accumulator, &id)| {
                    let up = match accumulator.anchor() {
                        Anchor::Context => Some(0),
                        Anchor::Ancestor(up) => Some(up),
                        Anchor::DocumentEnd => None,
                    };
                    let scope = match up {
                        None => Some(None),
                        Some(up) => stack.len().checked_sub(up).map(|depth| {
                            depth.checked_sub(1).and_then(|at| stack.get(at)).copied()
                        }),
                    };
                    scope
                        .and_then(|scope| walk.finished.get(&(id, scope)).cloned())
                        .unwrap_or_else(|| Accumulators::empty(&plan, id))
                })
                .collect();
            let node = RoxNode::new(element).unwrap();
            let streamed = DynamicContext::new(node).slots(slots);
            let full = DynamicContext::new(node);
            assert_eq!(
                split
                    .rest()
                    .evaluate(&streamed)
                    .and_then(|result| result.effective_boolean_value()),
                program
                    .evaluate(&full)
                    .and_then(|result| result.effective_boolean_value()),
                "{test} at {id:?}"
            );
        }
    }

    /// The state of the walk over a `roxmltree` document.
    struct Walk<'a> {
        automaton: Automaton<'a>,
        plan: &'a AccumulatorPlan,
        accumulators: Accumulators,
        pattern: &'a Pattern,
        /// The matched elements with the elements open at the time, itself last.
        matches: Vec<(NodeId, Vec<NodeId>)>,
        /// The results by accumulator and scope element, `None` for the document.
        finished: HashMap<(AccumulatorId, Option<NodeId>), SlotValue>,
        open: Vec<QName>,
        stack: Vec<NodeId>,
    }

    impl Walk<'_> {
        fn element(&mut self, parent: Node<'_, '_>, state: StateId) {
            for child in parent.children().filter(Node::is_element) {
                let name = child.tag_name();
                let name = match name.namespace() {
                    Some(namespace) => QName::new(namespace, name.name()),
                    None => QName::local(name.name()),
                };
                let state = self.automaton.step(state, &name);
                let reports = self.automaton.state(state).reports().to_vec();
                self.open.push(name);
                self.stack.push(child.id());
                self.accumulators.start(self.plan, &reports, &self.open);
                if self.pattern.matches(&self.open) {
                    self.matches.push((child.id(), self.stack.clone()));
                }
                self.element(child, state);
                let node = RoxNode::new(child).unwrap();
                for finished in self.accumulators.end(self.plan, &reports, &self.open, node) {
                    let scope = finished
                        .depth
                        .checked_sub(1)
                        .and_then(|at| self.stack.get(at))
                        .copied();
                    self.finished
                        .insert((finished.accumulator, scope), finished.value);
                }
                self.stack.pop();
                self.open.pop();
            }
        }
    }
}
