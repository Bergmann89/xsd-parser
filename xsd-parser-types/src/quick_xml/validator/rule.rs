//! Rules and rule sets.

use std::sync::Arc;

use xsd_parser_xpath::stream::{
    Pattern, ProjectionClass, Query, QueryExpression, QueryId, QueryPlan,
};
use xsd_parser_xpath::{Program, QName};

/// A rule: a context pattern, variables and tests.
///
/// For every element the pattern matches, the lets are evaluated in order with the element as
/// context, then every test, with the lets bound as variables.
#[derive(Debug, Clone)]
pub struct Rule {
    /// The rule as a query: its context, lets and tests.
    pub(super) query: Query,
    /// What a sink gets to know about each test, in test order.
    infos: Vec<Arc<TestInfo>>,
}

impl Rule {
    /// Creates a rule without lets and tests.
    #[must_use]
    pub fn new(context: Pattern) -> Self {
        Self {
            query: Query::new().with_context(context),
            infos: Vec::new(),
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
    pub fn with_test(self, test: Program) -> Self {
        self.with_test_info(test, TestInfo::default(), Vec::new())
    }

    /// Adds a test with its description. The [`TemplatePart::Value`] indices of `info` address
    /// `messages`: programs a sink can evaluate for a test result, at the context of the test with
    /// the lets bound and only when it asks for them.
    #[must_use]
    pub fn with_test_info(mut self, test: Program, info: TestInfo, messages: Vec<Program>) -> Self {
        let expression = messages
            .into_iter()
            .fold(QueryExpression::new(test), QueryExpression::with_detail);
        self.query = self.query.with_expression(expression);
        self.infos.push(Arc::new(info));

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
    /// What the stream needs to report a query as a rule, indexed like the queries of the plan.
    queries: Vec<PlannedRule>,
}

impl RuleSet {
    /// Plans the rules of `groups` with projection only.
    #[must_use]
    pub fn new(groups: Vec<RuleGroup>) -> Self {
        Self::with_variables(Vec::new(), groups, false)
    }

    /// Plans the rules of `groups` with projection and accumulators: the streamable parts of
    /// the tests are computed while the events pass by and keep no nodes.
    #[must_use]
    pub fn with_accumulators(groups: Vec<RuleGroup>) -> Self {
        Self::with_variables(Vec::new(), groups, true)
    }

    /// Plans the rules of `groups` with document variables: each is evaluated once per document
    /// at the document node, in the given order, so a variable may read the ones before it. Rules
    /// read them as `$name` unless a let of the same name shadows them. The programs must have
    /// declared all names at compile time. With `accumulators` the streamable parts of the tests
    /// are computed while the events pass by. Rule `k` of a group becomes its query excluding the
    /// contexts of the rules `0..k`.
    #[must_use]
    pub fn with_variables(
        variables: Vec<(QName, Program)>,
        groups: Vec<RuleGroup>,
        accumulators: bool,
    ) -> Self {
        let mut queries = Vec::new();
        let mut planned = Vec::new();
        for (group_index, group) in groups.into_iter().enumerate() {
            let contexts: Vec<Option<Pattern>> = group
                .rules
                .iter()
                .map(|rule| rule.query.context().cloned())
                .collect();
            for (position, rule) in group.rules.into_iter().enumerate() {
                let earlier = contexts.iter().take(position).flatten().cloned();

                planned.push(PlannedRule {
                    id: RuleId {
                        group: group_index,
                        rule: position,
                    },
                    infos: rule.infos,
                });
                queries.push(earlier.fold(rule.query, Query::excluding));
            }
        }

        Self {
            plan: QueryPlan::with_variables(variables, queries, accumulators),
            queries: planned,
        }
    }

    /// How precisely the nodes `rule` needs are known, `None` for an unknown rule.
    #[must_use]
    pub fn class(&self, rule: RuleId) -> Option<ProjectionClass> {
        self.plan.class(self.query_id(rule)?)
    }

    /// The rule of `query` with the descriptions of its tests, `None` for an unknown query.
    pub(super) fn planned(&self, query: QueryId) -> Option<&PlannedRule> {
        self.queries.get(query.0)
    }

    fn query_id(&self, rule: RuleId) -> Option<QueryId> {
        self.queries
            .binary_search_by_key(&rule, |planned| planned.id)
            .ok()
            .map(QueryId)
    }
}

/// A query of the plan as the rule it was planned from.
#[derive(Debug)]
pub(super) struct PlannedRule {
    /// The rule.
    pub(super) id: RuleId,
    /// The description of every test of the rule, in test order.
    pub(super) infos: Vec<Arc<TestInfo>>,
}

/// Identifies a rule by its group and its position in the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RuleId {
    /// The index of the group.
    pub group: usize,
    /// The index of the rule in its group.
    pub rule: usize,
}

/// What a rule set knows about a test besides its expression: whether it is an `assert` or a
/// `report`, its attributes and its message with the diagnostics and properties it references.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TestInfo {
    /// Whether the test is an `assert` or a `report`.
    pub kind: TestKind,
    /// The id of the pattern the test belongs to.
    pub pattern: Option<String>,
    /// The `id` of the test.
    pub id: Option<String>,
    /// The `flag` of the test.
    pub flag: Option<String>,
    /// The `role` of the test.
    pub role: Option<String>,
    /// The `see` attribute.
    pub see: Option<String>,
    /// The `icon` attribute.
    pub icon: Option<String>,
    /// The `fpi` attribute.
    pub fpi: Option<String>,
    /// The message of the test.
    pub message: Template,
    /// The referenced diagnostics.
    pub diagnostics: Vec<Detail>,
    /// The referenced properties.
    pub properties: Vec<PropertyDetail>,
}

/// Whether a test fires when it fails or when it holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TestKind {
    /// An `assert`: fires when the test is false.
    #[default]
    Assert,
    /// A `report`: fires when the test is true.
    Report,
}

/// A message: text and values in order.
pub type Template = Vec<TemplatePart>;

/// A part of a [`Template`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplatePart {
    /// Literal text, as written.
    Text(String),
    /// The result of message expression `n` of the test, see [`TestResult::message_value`].
    ///
    /// [`TestResult::message_value`]: super::TestResult::message_value
    Value(usize),
}

/// A referenced `diagnostic`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detail {
    /// The id of the diagnostic.
    pub id: String,
    /// Its message.
    pub template: Template,
}

/// A referenced `property`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyDetail {
    /// The id of the property.
    pub id: String,
    /// The `role` attribute.
    pub role: Option<String>,
    /// The `scheme` attribute.
    pub scheme: Option<String>,
    /// Its message.
    pub template: Template,
}
