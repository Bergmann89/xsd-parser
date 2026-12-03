//! Rules and rule sets.

use std::collections::HashMap;
use std::fmt::{Debug, Formatter, Result as FmtResult};

use xsd_parser_document::PinScope;
use xsd_parser_xpath::stream::{
    AccumulatorId, Anchor, Pattern, Projection, ProjectionClass, ProjectionSet, Split,
};
use xsd_parser_xpath::{Program, QName};

use super::strategy::sealed::Sealed;
use super::strategy::{self, Strategy};

/// A rule: a context pattern, variables and tests.
///
/// For every element the pattern matches, the lets are evaluated in order with the element as
/// context, then every test, with the lets bound as variables.
#[derive(Debug, Clone)]
pub struct Rule {
    /// The elements the rule applies to.
    pub(super) context: Pattern,
    /// The variables in the order they are evaluated.
    pub(super) lets: Vec<(QName, Program)>,
    /// The tests in the order their outcomes are reported.
    pub(super) tests: Vec<Program>,
}

impl Rule {
    /// Creates a rule without lets and tests.
    #[must_use]
    pub fn new(context: Pattern) -> Self {
        Self {
            context,
            lets: Vec::new(),
            tests: Vec::new(),
        }
    }

    /// Adds a variable. The programs of the rule must have declared it at compile time.
    #[must_use]
    pub fn with_let(mut self, name: QName, value: Program) -> Self {
        self.lets.push((name, value));

        self
    }

    /// Adds a test, its outcome is the effective boolean value of its result.
    #[must_use]
    pub fn with_test(mut self, test: Program) -> Self {
        self.tests.push(test);

        self
    }
}

/// An ordered list of rules of which only the first matching one runs for an element.
#[derive(Debug, Clone)]
pub struct RuleGroup {
    /// The rules, the first one that matches an element wins.
    pub(super) rules: Vec<Rule>,
}

impl RuleGroup {
    /// Creates a group, earlier rules win over later ones.
    #[must_use]
    pub fn new(rules: Vec<Rule>) -> Self {
        Self { rules }
    }
}

/// Groups of rules and everything the stream precomputes about them, for the evaluation
/// strategy `T`.
pub struct RuleSet<T: Strategy = strategy::Projection> {
    /// The groups with their plans, in the order given.
    pub(super) groups: Vec<PlannedGroup>,
    /// What all rules need from the document.
    pub(super) projections: ProjectionSet,
    /// What the strategy precomputed.
    pub(super) plan: <T as Sealed>::Plan,
}

impl RuleSet {
    /// Analyses the rules of `groups` for the [`strategy::Projection`] strategy and registers what they
    /// need in one projection set.
    #[must_use]
    pub fn new(groups: Vec<RuleGroup>) -> Self {
        Self::with_strategy(groups)
    }
}

impl<T: Strategy> Debug for RuleSet<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("RuleSet")
            .field("groups", &self.groups)
            .field("projections", &self.projections)
            .field("plan", &self.plan)
            .finish()
    }
}

impl<T: Strategy> RuleSet<T> {
    /// Analyses the rules of `groups` for the strategy `T` and registers what they need in one
    /// projection set, for example `RuleSet::<Hybrid>::with_strategy(groups)`.
    #[must_use]
    pub fn with_strategy(groups: Vec<RuleGroup>) -> Self {
        let mut projections = ProjectionSet::new();
        let mut plan = T::new_plan();
        let groups = groups
            .into_iter()
            .map(|group| PlannedGroup::new::<T>(group, &mut projections, &mut plan))
            .collect();

        Self {
            groups,
            projections,
            plan,
        }
    }

    /// How precisely the nodes `rule` needs are known, `None` for an unknown rule.
    #[must_use]
    pub fn class(&self, rule: RuleId) -> Option<ProjectionClass> {
        self.plan(rule).map(|plan| plan.class)
    }

    pub(super) fn plan(&self, rule: RuleId) -> Option<&RulePlan> {
        self.planned(rule).map(|planned| &planned.plan)
    }

    pub(super) fn rule(&self, rule: RuleId) -> Option<&Rule> {
        self.planned(rule).map(|planned| &planned.rule)
    }

    fn planned(&self, rule: RuleId) -> Option<&PlannedRule> {
        self.groups.get(rule.group)?.rules.get(rule.rule)
    }
}

/// Identifies a rule by its group and its position in the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RuleId {
    /// The index of the group.
    pub group: usize,
    /// The index of the rule in its group.
    pub rule: usize,
}

/// A [`RuleGroup`] with the plans of its rules and the lookup of its candidates.
#[derive(Debug)]
pub(super) struct PlannedGroup {
    /// The rules with their plans, the first one that matches an element wins.
    pub(super) rules: Vec<PlannedRule>,
    /// The lookup of the candidate rules by element name.
    pub(super) index: GroupIndex,
}

impl PlannedGroup {
    /// Plans the rules of `group` and registers what they need in `projections` and `plan`.
    fn new<T: Strategy>(
        group: RuleGroup,
        projections: &mut ProjectionSet,
        plan: &mut <T as Sealed>::Plan,
    ) -> Self {
        let mut plans = Vec::new();
        let mut index = GroupIndex::default();
        let mut deciding: Vec<(Vec<Option<&str>>, Anchor)> = Vec::new();
        for (position, rule) in group.rules.iter().enumerate() {
            let names = rule.context.local_names();
            let earlier = deciding
                .iter()
                .filter(|(other, _)| overlap(other, &names))
                .map(|&(_, anchor)| anchor)
                .max()
                .unwrap_or(Anchor::Context);
            let rule_plan = RulePlan::new::<T>(rule, earlier, projections, plan);
            if let Some(anchor) = rule_plan.decide {
                deciding.push((names, anchor));
            }
            index.add(position, &rule.context);
            plans.push(rule_plan);
        }
        let rules = group
            .rules
            .into_iter()
            .zip(plans)
            .map(|(rule, plan)| PlannedRule { rule, plan })
            .collect();

        Self { rules, index }
    }
}

/// A rule with its plan.
#[derive(Debug)]
pub(super) struct PlannedRule {
    /// The rule as given.
    pub(super) rule: Rule,
    /// When it is decided and evaluated.
    pub(super) plan: RulePlan,
}

/// When a rule is decided and evaluated, and what it costs.
#[derive(Debug)]
pub(super) struct RulePlan {
    /// When the context predicates can be decided, `None` if the pattern has none.
    pub(super) decide: Option<Anchor>,
    /// How precisely the nodes the rule needs are known.
    pub(super) class: ProjectionClass,
    /// The indices of the lets that are evaluated, in order.
    pub(super) lets: Vec<usize>,
    /// The tests with their own anchors, in the order their outcomes are reported.
    pub(super) tests: Vec<TestPlan>,
}

impl RulePlan {
    /// Plans `rule`, split into streamed and rest programs by the strategy `T`, and registers its
    /// needs and accumulators. `earlier` is when the decisions of the rules before
    /// it in the group that can match the same element are complete: such a rule that reaches
    /// up holds this one's decision back, so its nodes have to stay until then.
    ///
    /// Every test runs at its own anchor: the latest of what its rest program and its
    /// accumulators reach, what the lets reach (a failing let fails every test) and the decision.
    /// The nodes of a test are held until then only, the nodes of the lets until the latest test.
    fn new<T: Strategy>(
        rule: &Rule,
        earlier: Anchor,
        set: &mut ProjectionSet,
        plan: &mut <T as Sealed>::Plan,
    ) -> Self {
        let split = T::split(rule);
        let pattern = rule.context.projection();
        let decide = rule.context.has_predicates().then(|| pattern.anchor());
        let deferred = earlier.max(decide.unwrap_or(Anchor::Context));
        let evaluated: Vec<(QName, Program)> = rule
            .lets
            .iter()
            .enumerate()
            .filter(|&(index, _)| split.evaluates_let(index))
            .map(|(_, binding)| binding.clone())
            .collect();
        let let_projections: Vec<Projection> = evaluated
            .iter()
            .enumerate()
            .map(|(position, (_, value))| {
                value.projection_with(evaluated.get(..position).unwrap_or_default())
            })
            .collect();
        let test_projections: Vec<Projection> = split
            .tests()
            .iter()
            .map(|test| test.rest().projection_with(&evaluated))
            .collect();
        let let_anchor = let_projections
            .iter()
            .map(Projection::anchor)
            .max()
            .unwrap_or(Anchor::Context);
        let class = let_projections
            .iter()
            .chain(&test_projections)
            .map(Projection::class)
            .fold(pattern.class(), ProjectionClass::max);

        let lets: Vec<usize> = (0..rule.lets.len())
            .filter(|&index| split.evaluates_let(index))
            .collect();
        let tests: Vec<TestPlan> = split
            .tests()
            .iter()
            .zip(&test_projections)
            .map(|(test, projection)| {
                let slots = T::register(plan, &rule.context, test, set);
                TestPlan::new(
                    test,
                    projection,
                    slots,
                    (let_anchor, !lets.is_empty()),
                    deferred,
                )
            })
            .collect();
        let tests_end = tests
            .iter()
            .map(|test| test.anchor)
            .max()
            .unwrap_or(Anchor::Context);
        let context_end = tests
            .iter()
            .filter(|test| test.pin.is_some())
            .map(|test| test.anchor)
            .max()
            .unwrap_or(Anchor::Context)
            .max(deferred);

        set.add(&rule.context, &pattern.hold_until(context_end));
        for projection in let_projections {
            set.add(&rule.context, &projection.hold_until(tests_end));
        }
        for (projection, test) in test_projections.into_iter().zip(&tests) {
            set.add(&rule.context, &projection.hold_until(test.anchor));
        }

        Self {
            decide,
            class,
            lets,
            tests,
        }
    }
}

/// When one test of a rule is evaluated and what it needs from its context element.
#[derive(Debug)]
pub(super) struct TestPlan {
    /// The rest of the test: what remains after the streamed parts became slots.
    pub(super) program: Program,
    /// When everything the rest, the accumulators and the lets of its rule reach is complete.
    pub(super) anchor: Anchor,
    /// What a pending evaluation keeps of the context element, `None` if the test does not read
    /// its context: it runs on the document node and the context element is not kept for it.
    pub(super) pin: Option<PinScope>,
    /// The accumulators the rest reads, in slot order.
    pub(super) slots: Vec<SlotRef>,
}

impl TestPlan {
    /// Plans `test`, which reads the accumulators `slots` and, if `lets` says so, the lets of its
    /// rule, whose reach ends at the given anchor.
    fn new(
        test: &Split,
        projection: &Projection,
        slots: Vec<AccumulatorId>,
        lets: (Anchor, bool),
        deferred: Anchor,
    ) -> Self {
        let (let_anchor, lets_evaluated) = lets;
        let program = test.rest();
        let slots: Vec<SlotRef> = test
            .accumulators()
            .iter()
            .zip(slots)
            .map(|(accumulator, id)| SlotRef {
                accumulator: id,
                anchor: accumulator.anchor(),
            })
            .collect();
        let context_free = projection.needs_nothing() && !program.calls_host() && !lets_evaluated;
        let pin = if context_free {
            None
        } else if projection.class() >= ProjectionClass::Subtree {
            Some(PinScope::Subtree)
        } else {
            Some(PinScope::Node)
        };
        let anchor = slots.iter().map(|slot| slot.anchor).fold(
            projection.anchor().max(let_anchor).max(deferred),
            Anchor::max,
        );

        Self {
            program: program.clone(),
            anchor,
            pin,
            slots,
        }
    }

    /// Whether the test is evaluated once at the end of the document for all its matches: it
    /// does not read its context and everything it reads is document-wide.
    pub(super) fn fans_out(&self) -> bool {
        self.pin.is_none()
            && self.anchor == Anchor::DocumentEnd
            && self
                .slots
                .iter()
                .all(|slot| slot.anchor == Anchor::DocumentEnd)
    }
}

/// An accumulator a test reads and the scope its instance lives in.
#[derive(Debug, Clone, Copy)]
pub(super) struct SlotRef {
    /// The accumulator.
    pub(super) accumulator: AccumulatorId,
    /// The scope element of the instance relative to the rule context.
    pub(super) anchor: Anchor,
}

/// The rules of a group by the local name of their context.
#[derive(Debug, Default)]
pub(super) struct GroupIndex {
    /// The rules whose context names the local name, in rule order.
    pub(super) by_name: HashMap<String, Vec<usize>>,
    /// The rules whose context can match any local name, in rule order.
    pub(super) wildcard: Vec<usize>,
}

impl GroupIndex {
    /// The rules whose context may match an element with the local name `local`, in rule order.
    pub(super) fn candidates(&self, local: &str) -> Vec<usize> {
        let named = self
            .by_name
            .get(local)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut rules: Vec<usize> = named.iter().chain(&self.wildcard).copied().collect();
        rules.sort_unstable();
        rules.dedup();

        rules
    }

    fn add(&mut self, rule: usize, pattern: &Pattern) {
        for name in pattern.local_names() {
            let bucket = match name {
                Some(name) => self.by_name.entry(name.to_owned()).or_default(),
                None => &mut self.wildcard,
            };
            if bucket.last() != Some(&rule) {
                bucket.push(rule);
            }
        }
    }
}

/// Whether two rules can match the same element, judged by the local names of their contexts.
fn overlap(left: &[Option<&str>], right: &[Option<&str>]) -> bool {
    left.iter()
        .any(|a| right.iter().any(|b| a.is_none() || b.is_none() || a == b))
}

#[cfg(test)]
mod tests {
    use xsd_parser_xpath::stream::Pattern;
    use xsd_parser_xpath::{Expr, FunctionSignatures, Program, QName, StaticContext, FN_NAMESPACE};

    use super::super::strategy::Hybrid;
    use super::{Rule, RuleGroup, RuleId, RuleSet};

    /// Declares `document#1`.
    struct Documents;

    impl FunctionSignatures for Documents {
        fn has_function(&self, name: &QName, arity: usize) -> bool {
            *name == QName::new(FN_NAMESPACE, "document") && arity == 1
        }
    }

    #[test]
    fn host_calls_keep_their_context() {
        let ctx = StaticContext::new().resolver(&Documents);
        let context = Pattern::compile(&Expr::parse("//line").unwrap(), &ctx).unwrap();
        let test = Program::compile(
            &Expr::parse("count(document('x')//enumeration) > 1").unwrap(),
            &ctx,
        )
        .unwrap();
        let rules =
            RuleSet::<Hybrid>::with_strategy(vec![RuleGroup::new(vec![
                Rule::new(context).with_test(test)
            ])]);
        let plan = rules.plan(RuleId { group: 0, rule: 0 }).unwrap();

        assert!(plan.tests[0].pin.is_some(), "a host call keeps its context");
    }
}
