//! The unit of the stream API: what is evaluated where.

use crate::node::QName;
use crate::program::Program;

use super::pattern::Pattern;

/// Expressions evaluated at every element a context pattern matches, or once at the document
/// node, with variables evaluated before them.
///
/// The lets are evaluated in order at the context, later lets may read earlier ones; the first
/// let error is the outcome of every expression of the query at that context.
#[derive(Debug, Clone, Default)]
pub struct Query {
    /// The elements the query applies to, `None` for the document node.
    pub(super) context: Option<Pattern>,
    /// Elements one of these patterns matches are no context, as XSLT 3.0 `except`.
    pub(super) excluding: Vec<Pattern>,
    /// The variables in evaluation order.
    pub(super) lets: Vec<(QName, Program)>,
    /// The expressions in the order of their indices.
    pub(super) expressions: Vec<QueryExpression>,
}

impl Query {
    /// Creates a query on the document node without lets and expressions.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Evaluates the query at every element `pattern` matches. A second call replaces the first.
    #[must_use]
    pub fn with_context(mut self, pattern: Pattern) -> Self {
        self.context = Some(pattern);

        self
    }

    /// Excludes the elements `pattern` matches. Repeatable; without a context pattern it has no
    /// effect. A dynamic error in a predicate of `pattern` means it does not match.
    #[must_use]
    pub fn excluding(mut self, pattern: Pattern) -> Self {
        self.excluding.push(pattern);

        self
    }

    /// Adds a variable. The programs of the query must have declared it at compile time.
    #[must_use]
    pub fn with_let(mut self, name: QName, value: Program) -> Self {
        self.lets.push((name, value));

        self
    }

    /// Adds an expression, its index is the number of expressions added before. A [`Program`]
    /// is an expression without details.
    #[must_use]
    pub fn with_expression<TExpression>(mut self, expression: TExpression) -> Self
    where
        TExpression: Into<QueryExpression>,
    {
        self.expressions.push(expression.into());

        self
    }

    /// The context pattern, `None` for the document node.
    #[must_use]
    pub fn context(&self) -> Option<&Pattern> {
        self.context.as_ref()
    }
}

/// An expression of a query with its details.
#[derive(Debug, Clone)]
pub struct QueryExpression {
    /// The expression.
    pub(super) program: Program,
    /// The details in the order they were added.
    pub(super) details: Vec<Program>,
}

impl QueryExpression {
    /// Creates an expression without details.
    #[must_use]
    pub fn new(program: Program) -> Self {
        Self {
            program,
            details: Vec::new(),
        }
    }

    /// Adds a detail: evaluated only when the sink asks for it while it receives the result of
    /// the expression, at the same context with the same lets and variables.
    #[must_use]
    pub fn with_detail(mut self, detail: Program) -> Self {
        self.details.push(detail);

        self
    }
}

impl From<Program> for QueryExpression {
    fn from(program: Program) -> Self {
        Self::new(program)
    }
}

/// Identifies a query by its index in the list a [`QueryPlan`](super::QueryPlan) was built from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct QueryId(pub usize);
