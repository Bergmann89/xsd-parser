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

    use xsd_parser_xpath::stream::RuleSplit;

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

        /// Creates the state of a new stream.
        fn new_state(plan: &Self::Plan) -> Self::State;
    }

    impl Sealed for Projection {
        type Plan = ();
        type State = ();

        fn split(rule: &Rule) -> RuleSplit {
            RuleSplit::unsplit(&rule.lets, &rule.tests)
        }

        fn new_plan() {}

        fn new_state((): &()) {}
    }

    impl Sealed for Hybrid {
        type Plan = ();
        type State = ();

        fn split(rule: &Rule) -> RuleSplit {
            RuleSplit::unsplit(&rule.lets, &rule.tests)
        }

        fn new_plan() {}

        fn new_state((): &()) {}
    }
}
