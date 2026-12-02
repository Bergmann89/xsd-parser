//! Rules and rule sets.

use std::collections::HashMap;

use xsd_parser_xpath::stream::{Anchor, Pattern, ProjectionClass, ProjectionSet};
use xsd_parser_xpath::{Program, QName};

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

/// Groups of rules and everything the stream precomputes about them.
#[derive(Debug)]
pub struct RuleSet {
    /// The groups with their plans, in the order given.
    pub(super) groups: Vec<PlannedGroup>,
    /// What all rules need from the document.
    pub(super) projections: ProjectionSet,
}

impl RuleSet {
    /// Analyses the rules of `groups` and registers what they need in one projection set.
    #[must_use]
    pub fn new(groups: Vec<RuleGroup>) -> Self {
        let mut projections = ProjectionSet::new();
        let groups = groups
            .into_iter()
            .map(|group| PlannedGroup::new(group, &mut projections))
            .collect();

        Self {
            groups,
            projections,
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
    /// Plans the rules of `group` and registers what they need in `projections`.
    fn new(group: RuleGroup, projections: &mut ProjectionSet) -> Self {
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
            let plan = RulePlan::new(rule, earlier, projections);
            if let Some(anchor) = plan.decide {
                deciding.push((names, anchor));
            }
            index.add(position, &rule.context);
            plans.push(plan);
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
    /// When the lets and tests can be evaluated.
    pub(super) evaluate: Anchor,
    /// How precisely the nodes the rule needs are known.
    pub(super) class: ProjectionClass,
}

impl RulePlan {
    /// Plans `rule` and registers its needs. `earlier` is when the decisions of the rules before
    /// it in the group that can match the same element are complete: such a rule that reaches
    /// up holds this one's decision back, so its nodes have to stay until then.
    fn new(rule: &Rule, earlier: Anchor, set: &mut ProjectionSet) -> Self {
        let pattern = rule.context.projection();
        let decide = rule.context.has_predicates().then(|| pattern.anchor());
        let deferred = earlier.max(decide.unwrap_or(Anchor::Context));
        let mut evaluate = Anchor::Context;
        let mut class = pattern.class();
        let mut projections = Vec::new();

        for (position, (_, value)) in rule.lets.iter().enumerate() {
            projections.push(value.projection_with(rule.lets.get(..position).unwrap_or_default()));
        }
        for test in &rule.tests {
            projections.push(test.projection_with(&rule.lets));
        }
        for projection in &projections {
            evaluate = evaluate.max(projection.anchor());
            class = class.max(projection.class());
        }

        let hold = evaluate.max(deferred);
        set.add(&rule.context, &pattern.hold_until(hold));
        for projection in projections {
            set.add(&rule.context, &projection.hold_until(hold));
        }

        Self {
            decide,
            evaluate,
            class,
        }
    }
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
