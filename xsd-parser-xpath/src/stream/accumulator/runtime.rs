//! The live accumulator instances of one stream.

use std::borrow::Borrow;

use crate::node::{NameRef, QName, XNode};
use crate::program::DynamicContext;
use crate::value::{EvalError, SlotValue};

use super::super::automaton::ReportId;
use super::super::projection::NeedStep;
use super::fold::{Fold, Stage};
use super::{Accumulator, AccumulatorId, AccumulatorPlan, Role};

/// The live accumulator instances of one stream, fed with the automaton reports of every
/// element.
#[derive(Debug)]
pub struct Accumulators {
    /// Per plan node the open instances, innermost last.
    open: Vec<Vec<Instance>>,
}

impl Accumulators {
    /// Creates the state of a stream: the instances of the document node are open from the
    /// start.
    #[must_use]
    pub fn new(plan: &AccumulatorPlan) -> Self {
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
    pub fn start<Q>(&mut self, plan: &AccumulatorPlan, reports: &[ReportId], open: &[Q]) {
        for &report in reports {
            if let Some(&(node, Role::Scope)) = plan.reports.get(report.index()) {
                if let (Some(node), Some(instances)) =
                    (plan.nodes.get(node), self.open.get_mut(node))
                {
                    instances.push(Instance::new(open.len(), &node.accumulator));
                }
            }
        }
    }

    /// An element closed. `reports` and `open` are the ones of its start, `node` is the element
    /// as the evaluator sees it. Returns the instances that end with the element.
    pub fn end<'a, N, Q>(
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
        let mut finished = Vec::new();
        for &report in reports {
            match plan.reports.get(report.index()) {
                Some(&(index, Role::Candidate)) => self.candidate(plan, index, open, node),
                Some(&(index, Role::Scope)) => {
                    let instances = self.open.get_mut(index);
                    let ends = instances
                        .as_ref()
                        .is_some_and(|i| i.last().is_some_and(|i| i.depth == open.len()));
                    if let (true, Some(instances)) = (ends, instances) {
                        finished.extend(instances.pop().map(|instance| Finished {
                            accumulator: AccumulatorId(index),
                            depth: instance.depth,
                            value: instance.fold.finish(),
                        }));
                    }
                }
                None => {}
            }
        }

        finished
    }

    /// The document ended: returns the instances of the document node.
    pub fn finish(&mut self, plan: &AccumulatorPlan) -> Vec<Finished> {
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
                    value: instance.fold.finish(),
                }));
            }
        }

        finished
    }

    /// The value of an instance of the accumulator `id` that saw nothing.
    #[must_use]
    pub fn empty(plan: &AccumulatorPlan, id: AccumulatorId) -> SlotValue {
        match plan.nodes.get(id.0) {
            Some(node) => Instance::new(0, &node.accumulator).fold.finish(),
            None => SlotValue::scalar(Err(EvalError::new(
                "XPDY0002",
                "the accumulator is not part of the plan",
            ))),
        }
    }

    /// Folds the candidate element `node` into every instance it is a candidate of.
    fn candidate<'a, N, Q>(&mut self, plan: &AccumulatorPlan, index: usize, open: &[Q], node: N)
    where
        N: XNode<'a>,
        Q: Borrow<QName>,
    {
        let (Some(planned), Some(instances)) = (plan.nodes.get(index), self.open.get_mut(index))
        else {
            return;
        };
        let mut items = None;
        for instance in instances {
            let names = open.get(instance.depth..).unwrap_or_default();
            if !planned
                .accumulator
                .candidates
                .iter()
                .any(|steps| matches(steps, names))
            {
                continue;
            }
            match items.get_or_insert_with(|| planned.accumulator.items(node)) {
                Ok(items) => instance.fold.add(*items),
                Err(error) => instance.fold.fail(Stage::Value, error.clone()),
            }
        }
    }
}

/// The result of an accumulator instance that ended.
#[derive(Debug, Clone)]
pub struct Finished {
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
    fold: Fold,
}

impl Instance {
    fn new(depth: usize, accumulator: &Accumulator) -> Self {
        Self {
            depth,
            fold: Fold::new(&accumulator.fold),
        }
    }
}

impl Accumulator {
    /// The number of items the candidate `node` contributes.
    fn items<'a, N>(&self, node: N) -> Result<usize, EvalError>
    where
        N: XNode<'a>,
    {
        match &self.value {
            None => Ok(1),
            Some(program) => program
                .evaluate(&DynamicContext::new(node))
                .map(|items| items.len()),
        }
    }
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

    use crate::stream::{Anchor, Automaton, Pattern, ProjectionSet, StateId};
    use crate::{DynamicContext, Expr, Program, QName, RoxNode, SlotValue, StaticContext};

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
        set.add_pattern(&pattern);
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
