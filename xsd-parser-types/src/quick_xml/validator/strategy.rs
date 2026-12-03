//! How a rule stream evaluates its tests, chosen at compile time by type.

/// The evaluation strategy of a [`RuleSet`](super::RuleSet) and its
/// [`RuleStream`](super::RuleStream).
///
/// Sealed: the strategies are [`Projection`] and [`Hybrid`], the hooks behind them are not part
/// of the stable API.
pub trait Strategy: sealed::Sealed {}

/// Keeps every node a test reaches in a projected tree and evaluates the test there.
#[derive(Debug, Clone, Copy, Default)]
pub struct Projection;

/// Computes the streamable parts of a test while the events pass by and evaluates only the rest
/// on the projected tree, which then keeps fewer nodes. Gives the same results as [`Projection`].
#[derive(Debug, Clone, Copy, Default)]
pub struct Hybrid;

impl Strategy for Projection {}
impl Strategy for Hybrid {}

pub(super) mod sealed {
    use std::fmt::Debug;

    use xsd_parser_document::Node;
    use xsd_parser_xpath::stream::{
        AccumulatorId, AccumulatorPlan, Accumulators, Finished, Pattern, ProjectionSet, ReportId,
        RuleSplit, Split,
    };
    use xsd_parser_xpath::{QName, SlotValue};

    use super::super::rule::Rule;
    use super::{Hybrid, Projection};

    /// The hooks of a [`Strategy`](super::Strategy).
    pub trait Sealed {
        /// What the strategy precomputes per rule set.
        type Plan: Debug;
        /// What the strategy keeps per stream.
        type State: Debug;

        /// Splits the tests of `rule` into what the strategy streams and what it evaluates.
        fn split(rule: &Rule) -> RuleSplit;

        /// Creates the empty plan.
        fn new_plan() -> Self::Plan;

        /// Registers the accumulators of `split` for the rule context `pattern` and returns
        /// their ids in slot order.
        fn register(
            plan: &mut Self::Plan,
            pattern: &Pattern,
            split: &Split,
            set: &mut ProjectionSet,
        ) -> Vec<AccumulatorId>;

        /// Creates the state of a new stream.
        fn new_state(plan: &Self::Plan) -> Self::State;

        /// An element opened, `open` are the names of the open elements, the element last.
        fn start(state: &mut Self::State, plan: &Self::Plan, reports: &[ReportId], open: &[&QName]);

        /// An element closed, `node` is the closed element. Returns the instances that ended.
        fn end(
            state: &mut Self::State,
            plan: &Self::Plan,
            reports: &[ReportId],
            open: &[&QName],
            node: Node<'_>,
        ) -> Vec<Finished>;

        /// The document ended. Returns the instances that ended with it.
        fn finish(state: &mut Self::State, plan: &Self::Plan) -> Vec<Finished>;

        /// The value of an instance of accumulator `id` that saw nothing.
        fn empty(plan: &Self::Plan, id: AccumulatorId) -> SlotValue;
    }

    impl Sealed for Projection {
        type Plan = ();
        type State = ();

        fn split(rule: &Rule) -> RuleSplit {
            RuleSplit::unsplit(&rule.lets, &rule.tests)
        }

        fn new_plan() {}

        fn register(
            (): &mut (),
            _: &Pattern,
            _: &Split,
            _: &mut ProjectionSet,
        ) -> Vec<AccumulatorId> {
            Vec::new()
        }

        fn new_state((): &()) {}

        fn start((): &mut (), (): &(), _: &[ReportId], _: &[&QName]) {}

        fn end((): &mut (), (): &(), _: &[ReportId], _: &[&QName], _: Node<'_>) -> Vec<Finished> {
            Vec::new()
        }

        fn finish((): &mut (), (): &()) -> Vec<Finished> {
            Vec::new()
        }

        fn empty((): &(), id: AccumulatorId) -> SlotValue {
            Accumulators::empty(&AccumulatorPlan::new(), id)
        }
    }

    impl Sealed for Hybrid {
        type Plan = AccumulatorPlan;
        type State = Accumulators;

        fn split(rule: &Rule) -> RuleSplit {
            RuleSplit::new(&rule.lets, &rule.tests)
        }

        fn new_plan() -> AccumulatorPlan {
            AccumulatorPlan::new()
        }

        fn register(
            plan: &mut AccumulatorPlan,
            pattern: &Pattern,
            split: &Split,
            set: &mut ProjectionSet,
        ) -> Vec<AccumulatorId> {
            split
                .accumulators()
                .iter()
                .map(|accumulator| plan.add(pattern, accumulator, set))
                .collect()
        }

        fn new_state(plan: &AccumulatorPlan) -> Accumulators {
            Accumulators::new(plan)
        }

        fn start(
            state: &mut Accumulators,
            plan: &AccumulatorPlan,
            reports: &[ReportId],
            open: &[&QName],
        ) {
            state.start(plan, reports, open);
        }

        fn end(
            state: &mut Accumulators,
            plan: &AccumulatorPlan,
            reports: &[ReportId],
            open: &[&QName],
            node: Node<'_>,
        ) -> Vec<Finished> {
            state.end(plan, reports, open, node)
        }

        fn finish(state: &mut Accumulators, plan: &AccumulatorPlan) -> Vec<Finished> {
            state.finish(plan)
        }

        fn empty(plan: &AccumulatorPlan, id: AccumulatorId) -> SlotValue {
            Accumulators::empty(plan, id)
        }
    }
}
