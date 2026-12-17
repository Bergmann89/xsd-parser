//! The live accumulator instances of one stream.

use std::borrow::Borrow;
use std::cmp::Reverse;
use std::sync::Arc;

use crate::node::{QName, XNode};
use crate::program::{DynamicContext, Pass, Program, SlotValue};
use crate::value::{AtomicValue, EvalError, Item, Sequence};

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
    pub(crate) fn start<TName>(
        &mut self,
        plan: &AccumulatorPlan,
        reports: &[ReportId],
        open: &[TName],
    ) where
        TName: Borrow<QName>,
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
    pub(crate) fn end<'a, TNode, TName>(
        &mut self,
        plan: &AccumulatorPlan,
        reports: &[ReportId],
        open: &[TName],
        node: TNode,
        pass: &Arc<Pass>,
    ) -> Vec<Finished>
    where
        TNode: XNode<'a>,
        TName: Borrow<QName>,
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
                Role::Candidate => self.candidate(plan, index, open, node, &nested, pass),
                Role::Scope => {
                    let Some(instance) = self.ending(index, open.len()) else {
                        continue;
                    };

                    let value = instance.state.finish(pass);
                    if plan.nodes.get(index).is_some_and(|node| node.level > 0) {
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
    pub(crate) fn finish(&mut self, plan: &AccumulatorPlan, pass: &Arc<Pass>) -> Vec<Finished> {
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
                    value: instance.state.finish(pass),
                }));
            }
        }

        finished
    }

    /// The value of an instance of the accumulator `id` that saw nothing.
    #[must_use]
    pub(crate) fn empty(plan: &AccumulatorPlan, id: AccumulatorId, pass: &Arc<Pass>) -> SlotValue {
        match plan.nodes.get(id.0) {
            Some(node) => Instance::new(0, &node.accumulator).state.finish(pass),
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
    fn candidate<'a, TNode, TName>(
        &mut self,
        plan: &AccumulatorPlan,
        index: usize,
        open: &[TName],
        node: TNode,
        nested: &[(usize, SlotValue)],
        pass: &Arc<Pass>,
    ) where
        TNode: XNode<'a>,
        TName: Borrow<QName>,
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
                                    SlotValue::Scalar(Err(EvalError::new(
                                        "XPDY0002",
                                        "an accumulator of the predicate did not end",
                                    )))
                                },
                                |(_, value)| value.clone(),
                            )
                        })
                        .collect();

                    planned.accumulator.evaluate(node, slots, pass)
                })
                .clone();
            instance.close_candidate(entry, pass);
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
    fn reads<TName>(&self, accumulator: &Accumulator, open: &[TName]) -> bool
    where
        TName: Borrow<QName>,
    {
        let names = open.get(self.depth..).unwrap_or_default();

        accumulator
            .candidates
            .iter()
            .any(|steps| NeedStep::lead_through(steps, names))
    }

    /// The candidate that opened last closed with the contribution `own`, `None` if its
    /// predicate rejected it. A candidate inside another one waits for it to close.
    fn close_candidate(&mut self, own: Option<Entry>, pass: &Pass) {
        let mut entries: Vec<Entry> = own
            .into_iter()
            .chain(self.frames.pop().unwrap_or_default())
            .collect();
        match self.frames.last_mut() {
            Some(outer) => outer.append(&mut entries),
            None => {
                for entry in &entries {
                    self.state.add(entry, pass);
                }
            }
        }
    }
}

impl State {
    fn add(&mut self, entry: &Entry, pass: &Pass) {
        match self {
            Self::Plain(fold) => fold.add(&entry.outcome, pass),
            Self::Keyed(keyed) => keyed.absorb(&entry.keys, &entry.outcome, &entry.after, pass),
        }
    }

    fn finish(self, pass: &Pass) -> SlotValue {
        match self {
            Self::Plain(fold) => SlotValue::Scalar(fold.finish(pass)),
            Self::Keyed(keyed) => keyed.finish(pass),
        }
    }
}

impl Accumulator {
    /// What the candidate `node` contributes, `None` if its predicate rejects it. `nested` are
    /// the results of the accumulators of the predicate.
    fn evaluate<'a, TNode>(
        &self,
        node: TNode,
        nested: Vec<SlotValue>,
        pass: &Arc<Pass>,
    ) -> Option<Entry>
    where
        TNode: XNode<'a>,
    {
        let context = DynamicContext::new(node).in_pass(pass).slots(nested);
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
                .evaluate(&DynamicContext::new(node).in_pass(pass))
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
            outcome: self.outcome(node, pass),
            after,
        })
    }

    /// The items of the candidate `node`: its source items, put through the `for` body, the
    /// quantifier test or the comparison.
    fn outcome<'a, TNode>(&self, node: TNode, pass: &Arc<Pass>) -> Outcome
    where
        TNode: XNode<'a>,
    {
        let source = match &self.value {
            None => Sequence::from(node),
            Some(program) => program
                .evaluate(&DynamicContext::new(node).in_pass(pass))
                .map_err(|error| Failure::new(Stage::Value, error))?,
        };

        match &self.per_item {
            PerItem::Items => Ok(self.items(&source)),
            PerItem::For { var, program } => {
                let mut results = Vec::new();
                for item in source.into_items() {
                    let result = bound(node, var, item, program, pass)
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
                    let holds = bound(node, var, item, program, pass)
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
                    op.general(literals, &items, pass)
                } else {
                    op.general(&items, literals, pass)
                };

                decided
                    .map(Items::Decisive)
                    .map_err(|error| Failure::new(Stage::Combine, error))
            }
        }
    }

    fn items<'a, TNode>(&self, source: &Sequence<TNode>) -> Items
    where
        TNode: XNode<'a>,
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
fn bound<'a, TNode>(
    node: TNode,
    var: &QName,
    item: Item<TNode>,
    program: &Program,
    pass: &Arc<Pass>,
) -> Result<Sequence<TNode>, EvalError>
where
    TNode: XNode<'a>,
{
    let context = DynamicContext::new(node)
        .in_pass(pass)
        .variable(var.clone(), Sequence::from(vec![item]));

    program.evaluate(&context)
}
