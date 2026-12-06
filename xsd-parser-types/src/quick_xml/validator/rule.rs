//! Rules and rule sets.

use xsd_parser_xpath::stream::{Pattern, ProjectionClass, Query, QueryId, QueryPlan};
use xsd_parser_xpath::{Program, QName};

/// A rule: a context pattern, variables and tests.
///
/// For every element the pattern matches, the lets are evaluated in order with the element as
/// context, then every test, with the lets bound as variables.
#[derive(Debug, Clone)]
pub struct Rule {
    /// The rule as a query: its context, lets and tests.
    pub(super) query: Query,
}

impl Rule {
    /// Creates a rule without lets and tests.
    #[must_use]
    pub fn new(context: Pattern) -> Self {
        Self {
            query: Query::new().with_context(context),
        }
    }

    /// Adds a variable. The programs of the rule must have declared it at compile time.
    #[must_use]
    pub fn with_let(mut self, name: QName, value: Program) -> Self {
        self.query = self.query.with_let(name, value);

        self
    }

    /// Adds a test, its outcome is the effective boolean value of its result.
    #[must_use]
    pub fn with_test(mut self, test: Program) -> Self {
        self.query = self.query.with_expression(test);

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

/// Groups of rules and the query plan the stream runs.
#[derive(Debug)]
pub struct RuleSet {
    /// The queries of all rules, group after group.
    pub(super) plan: QueryPlan,
    /// The first query of each group, then the number of queries.
    offsets: Vec<usize>,
}

impl RuleSet {
    /// Plans the rules of `groups` with projection only.
    #[must_use]
    pub fn new(groups: Vec<RuleGroup>) -> Self {
        Self::plan(groups, QueryPlan::new)
    }

    /// Plans the rules of `groups` with projection and accumulators: the streamable parts of
    /// the tests are computed while the events pass by and keep no nodes.
    #[must_use]
    pub fn with_accumulators(groups: Vec<RuleGroup>) -> Self {
        Self::plan(groups, QueryPlan::with_accumulators)
    }

    /// How precisely the nodes `rule` needs are known, `None` for an unknown rule.
    #[must_use]
    pub fn class(&self, rule: RuleId) -> Option<ProjectionClass> {
        self.plan.class(self.query_id(rule)?)
    }

    /// The rule of `query`, `None` for an unknown query.
    pub(super) fn rule_id(&self, query: QueryId) -> Option<RuleId> {
        let group = self
            .offsets
            .partition_point(|&first| first <= query.0)
            .checked_sub(1)?;
        let first = *self.offsets.get(group)?;
        let last = *self.offsets.last()?;

        (query.0 < last).then(|| RuleId {
            group,
            rule: query.0 - first,
        })
    }

    /// Rule `k` of a group becomes its query excluding the contexts of the rules `0..k`.
    fn plan(groups: Vec<RuleGroup>, build: fn(Vec<Query>) -> QueryPlan) -> Self {
        let mut queries = Vec::new();
        let mut offsets = vec![0];
        for group in groups {
            let contexts: Vec<Option<Pattern>> = group
                .rules
                .iter()
                .map(|rule| rule.query.context().cloned())
                .collect();
            for (position, rule) in group.rules.into_iter().enumerate() {
                let earlier = contexts.iter().take(position).flatten().cloned();

                queries.push(earlier.fold(rule.query, Query::excluding));
            }
            offsets.push(queries.len());
        }

        Self {
            plan: build(queries),
            offsets,
        }
    }

    fn query_id(&self, rule: RuleId) -> Option<QueryId> {
        let first = *self.offsets.get(rule.group)?;
        let end = *self.offsets.get(rule.group.checked_add(1)?)?;
        let query = first.checked_add(rule.rule)?;

        (query < end).then_some(QueryId(query))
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
