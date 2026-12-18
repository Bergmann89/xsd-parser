//! Queries evaluated on an event stream.

use std::fmt::{Debug, Formatter, Result as FmtResult};

use xsd_parser_types::xml::{DateTime, OperationError};
use xsd_parser_xpath::{
    stream::{Evaluator, NodeType, Outcome, QueryId, QueryPlan, QuerySink, Resolver},
    AtomicValue, EvalError, XNode,
};

use crate::common::{BuildError, NodeId};
use crate::stream::ProjectedBuilder;

#[cfg(feature = "quick-xml")]
use crate::common::EventTarget;

/// Evaluates the queries of a [`QueryPlan`] on the events of one document.
///
/// The stream builds a [`ProjectedBuilder`] tree of only the nodes the queries need and runs an
/// [`Evaluator`] on it: results reach the sink as soon as everything an expression reads is
/// complete, usually when the context element closes, and the nodes nobody needs anymore are
/// dropped. Feed it with `start_element`, `text` and `end_element`, or with `quick-xml` events
/// through [`EventTarget`] (feature `quick-xml`).
///
/// # Example
///
/// ```
/// use xsd_parser_document::{QueryResult, QueryStream};
/// use xsd_parser_xpath::stream::{Pattern, Query, QueryPlan};
/// use xsd_parser_xpath::{AtomicValue, Expr, Program, StaticContext};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let ctx = StaticContext::new();
/// let query = Query::new()
///     .with_context(Pattern::compile(&Expr::parse("//item")?, &ctx)?)
///     .with_expression(Program::compile(&Expr::parse("xs:integer(price) > 10")?, &ctx)?);
/// let plan = QueryPlan::new(vec![query]);
///
/// let mut stream = QueryStream::new(&plan, None, Vec::<QueryResult>::new());
/// stream.start_element("list", &[])?;
/// for price in ["5", "20"] {
///     stream.start_element("item", &[])?;
///     stream.start_element("price", &[])?;
///     stream.text(price)?;
///     stream.end_element()?;
///     stream.end_element()?;
/// }
/// stream.end_element()?;
///
/// let outcomes: Vec<_> = stream.finish()?.into_iter().map(|(_, _, _, outcome)| outcome).collect();
/// assert_eq!(outcomes, [Ok(vec![AtomicValue::from(false)]), Ok(vec![AtomicValue::from(true)])]);
/// # Ok(())
/// # }
/// ```
pub struct QueryStream<'p, 'r, TSink>
where
    TSink: QuerySink<ProjectedBuilder>,
{
    /// Builds the tree of the nodes the queries need.
    builder: ProjectedBuilder,
    /// Decides what the builder keeps and evaluates the queries.
    evaluator: Evaluator<'p, NodeId, TSink::Tag>,
    /// Provides the functions the evaluator does not know.
    resolver: Option<&'r Resolver<'r, ProjectedBuilder>>,
    /// Receives the candidates and the results.
    sink: TSink,
}

impl<'p, 'r, TSink> QueryStream<'p, 'r, TSink>
where
    TSink: QuerySink<ProjectedBuilder>,
{
    /// Creates a stream that reports to `sink`. Functions the compiled programs call that the
    /// evaluator does not know are resolved by `resolver`.
    pub fn new(
        plan: &'p QueryPlan,
        resolver: Option<&'r Resolver<'r, ProjectedBuilder>>,
        sink: TSink,
    ) -> Self {
        Self {
            builder: ProjectedBuilder::new(),
            evaluator: plan.evaluator(),
            resolver,
            sink,
        }
    }

    /// Sets the implicit time zone of the pass, the offset to UTC in minutes, see
    /// [`Evaluator::implicit_timezone`]. It is UTC by default.
    ///
    /// # Errors
    ///
    /// Fails if the offset is beyond 14 hours.
    pub fn implicit_timezone(mut self, minutes: i16) -> Result<Self, OperationError> {
        self.evaluator = self.evaluator.implicit_timezone(minutes)?;

        Ok(self)
    }

    /// Sets the date and time `current-dateTime` and its relatives return, for every query of
    /// the pass, see [`Evaluator::current_date_time`]. Without it the system clock is read when
    /// an expression first asks for the time, and the value is kept for the whole pass. A value
    /// without a time zone is in the implicit one.
    ///
    /// # Errors
    ///
    /// Fails if `value` is no `xs:dateTime`.
    pub fn current_date_time(mut self, value: DateTime) -> Result<Self, OperationError> {
        self.evaluator = self.evaluator.current_date_time(value)?;

        Ok(self)
    }

    /// Opens an element, like
    /// [`DocumentBuilder::start_element`](crate::DocumentBuilder::start_element).
    ///
    /// # Errors
    ///
    /// Fails if a second root element is started, a prefix is not declared or the document
    /// becomes too large.
    pub fn start_element(
        &mut self,
        name: &str,
        attributes: &[(&str, &str)],
    ) -> Result<(), BuildError> {
        let evaluator = &mut self.evaluator;
        let element = self
            .builder
            .start_element(name, attributes, |qname| evaluator.open(qname))?;
        if let Some(element) = element {
            self.evaluator.start::<ProjectedBuilder, TSink>(
                element,
                &mut self.builder,
                &mut self.sink,
                self.resolver,
            );
        }

        Ok(())
    }

    /// Adds text to the open element, like
    /// [`DocumentBuilder::text`](crate::DocumentBuilder::text).
    ///
    /// # Errors
    ///
    /// Fails if there is no open element and the text is not whitespace only.
    pub fn text(&mut self, text: &str) -> Result<(), BuildError> {
        self.builder.text(text)
    }

    /// Closes the innermost open element and runs what waited for it.
    ///
    /// # Errors
    ///
    /// Fails if no element is open.
    pub fn end_element(&mut self) -> Result<(), BuildError> {
        if let Some(element) = self.builder.end_element()? {
            self.evaluator.end::<ProjectedBuilder, TSink>(
                element,
                &mut self.builder,
                &mut self.sink,
                self.resolver,
            );
        }

        Ok(())
    }

    /// The largest number of nodes the projected document held at any time.
    #[must_use]
    pub fn peak_nodes(&self) -> usize {
        self.builder.peak_nodes()
    }

    /// Ends the document, runs what waited for it and returns the sink.
    ///
    /// # Errors
    ///
    /// Fails if elements are still open or the document has no root element.
    pub fn finish(self) -> Result<TSink, BuildError> {
        let Self {
            mut builder,
            evaluator,
            resolver,
            mut sink,
        } = self;

        let document = builder.end_document()?;
        evaluator.finish::<ProjectedBuilder, TSink>(document, &mut builder, &mut sink, resolver);
        builder.finish()?;

        Ok(sink)
    }
}

#[cfg(feature = "quick-xml")]
impl<TSink> EventTarget for QueryStream<'_, '_, TSink>
where
    TSink: QuerySink<ProjectedBuilder>,
{
    fn start_element(&mut self, name: &str, attributes: &[(&str, &str)]) -> Result<(), BuildError> {
        Self::start_element(self, name, attributes)
    }

    fn text(&mut self, text: &str) -> Result<(), BuildError> {
        Self::text(self, text)
    }

    fn end_element(&mut self) -> Result<(), BuildError> {
        Self::end_element(self)
    }
}

impl<TSink> Debug for QueryStream<'_, '_, TSink>
where
    TSink: QuerySink<ProjectedBuilder>,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("QueryStream")
            .field("evaluator", &self.evaluator)
            .field("peak_nodes", &self.builder.peak_nodes())
            .finish_non_exhaustive()
    }
}

/// The outcome of one expression of a query: the query, the index of the expression, the context
/// node and the atomized result.
pub type QueryResult = (QueryId, usize, NodeId, Result<Vec<AtomicValue>, EvalError>);

impl QuerySink<ProjectedBuilder> for Vec<QueryResult> {
    type Tag = NodeId;

    fn candidate(
        &mut self,
        _: QueryId,
        handle: NodeId,
        _: NodeType<'_, ProjectedBuilder>,
    ) -> NodeId {
        handle
    }

    fn result<'n, TNode>(
        &mut self,
        query: QueryId,
        expression: usize,
        tag: &NodeId,
        outcome: Outcome<'_, 'n, TNode>,
    ) where
        TNode: XNode<'n>,
    {
        self.push((
            query,
            expression,
            *tag,
            outcome.into_value().map(|sequence| sequence.atomize()),
        ));
    }
}
