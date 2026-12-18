//! The stream that feeds events to the rules.

use std::fmt::{Debug, Formatter, Result as FmtResult, Write};
use std::iter::successors;

use quick_xml::events::Event;
use xsd_parser_document::{BuildError, EventTarget, Node, NodeId, ProjectedBuilder, QueryStream};
use xsd_parser_types::xml::{DateTime, OperationError};
use xsd_parser_xpath::{
    stream::{Outcome, QueryId, QuerySink},
    NodeKind, XNode,
};

use super::rule::RuleSet;
use super::sink::{RuleSink, TestResult};
use super::Resolver;

/// Evaluates the rules of a [`RuleSet`] on the events of one document.
///
/// Every element is matched against the contexts of the rules when it opens. The tests of the
/// winning rule of a group run when everything they reach is complete, usually when the
/// context element closes, on a tree that holds only the nodes the rules need. The outcome of
/// every test goes to the [`RuleSink`] together with the location of the context element.
pub struct RuleStream<'r, TSink>
where
    TSink: RuleSink,
{
    /// Runs the queries of the rules and reports to the adapter.
    stream: QueryStream<'r, 'r, RuleAdapter<'r, TSink>>,
}

impl<'r, TSink> RuleStream<'r, TSink>
where
    TSink: RuleSink,
{
    /// Creates a stream that reports to `sink`. Functions the compiled programs call that the
    /// evaluator does not know are resolved by `resolver`.
    pub fn new(rules: &'r RuleSet, resolver: Option<&'r Resolver>, sink: TSink) -> Self {
        let adapter = RuleAdapter { rules, sink };

        Self {
            stream: QueryStream::new(&rules.plan, resolver, adapter),
        }
    }

    /// Sets the implicit time zone of the pass, the offset to UTC in minutes. It is UTC by
    /// default.
    ///
    /// # Errors
    ///
    /// Fails if the offset is beyond 14 hours.
    pub fn implicit_timezone(mut self, minutes: i16) -> Result<Self, OperationError> {
        self.stream = self.stream.implicit_timezone(minutes)?;

        Ok(self)
    }

    /// Sets the date and time `current-dateTime` and its relatives return, for every rule of
    /// the pass. Without it the system clock is read when an expression first asks for the
    /// time, and the value is kept for the whole pass. A value without a time zone is in the
    /// implicit one.
    ///
    /// # Errors
    ///
    /// Fails if `value` is no `xs:dateTime`.
    pub fn current_date_time(mut self, value: DateTime) -> Result<Self, OperationError> {
        self.stream = self.stream.current_date_time(value)?;

        Ok(self)
    }

    /// Feeds one event.
    ///
    /// # Errors
    ///
    /// Fails on malformed XML: unbalanced events, a second root element, an undeclared prefix.
    pub fn event(&mut self, event: &Event<'_>) -> Result<(), BuildError> {
        self.stream.event(event)
    }

    /// Ends the document, runs what waited for it and returns the sink.
    ///
    /// # Errors
    ///
    /// Fails if elements are still open or the document has no root element.
    pub fn finish(self) -> Result<TSink, BuildError> {
        Ok(self.stream.finish()?.sink)
    }

    /// The largest number of nodes the projected document held at any time.
    #[must_use]
    pub fn peak_nodes(&self) -> usize {
        self.stream.peak_nodes()
    }
}

impl<TSink> Debug for RuleStream<'_, TSink>
where
    TSink: RuleSink,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("RuleStream")
            .field("stream", &self.stream)
            .finish()
    }
}

/// Turns query results into rule results.
struct RuleAdapter<'r, TSink> {
    /// Maps queries back to rules.
    rules: &'r RuleSet,
    /// Receives the rule results.
    sink: TSink,
}

impl<TSink> QuerySink<ProjectedBuilder> for RuleAdapter<'_, TSink>
where
    TSink: RuleSink,
{
    /// The location of the context element. The evaluator shares every tag in an `Rc` already,
    /// a second one would cost an allocation per pending candidate.
    type Tag = Box<str>;

    fn candidate(&mut self, _: QueryId, _: NodeId, node: Node<'_>) -> Box<str> {
        location(node).into_boxed_str()
    }

    fn result<'n, TNode>(
        &mut self,
        query: QueryId,
        expression: usize,
        tag: &Box<str>,
        outcome: Outcome<'_, 'n, TNode>,
    ) where
        TNode: XNode<'n>,
    {
        let Some(planned) = self.rules.planned(query) else {
            return;
        };

        let Some(info) = planned.infos.get(expression) else {
            return;
        };

        let result = TestResult {
            rule: planned.id,
            test: expression,
            location: tag,
            outcome: outcome
                .value()
                .clone()
                .and_then(|sequence| sequence.effective_boolean_value()),
            info,
            messages: &|index| {
                outcome.detail(index).map(|value| {
                    value.map(|sequence| {
                        let items: Vec<_> =
                            sequence.atomize().iter().map(ToString::to_string).collect();

                        items.join(" ")
                    })
                })
            },
        };

        self.sink.result(&result);
    }
}

/// The path of `node` in the style of SVRL: `/a:b[1]/c[2]`, names as written, the position
/// counted among the siblings with the same expanded name.
fn location(node: Node<'_>) -> String {
    let mut elements: Vec<_> = successors(Some(node), |node| node.parent())
        .filter(|node| node.kind() == NodeKind::Element)
        .collect();
    elements.reverse();

    elements.into_iter().fold(String::new(), |mut path, node| {
        let local = node.name().map_or("", |name| name.local);
        let _ = match node.prefix() {
            Some(prefix) => write!(path, "/{prefix}:{local}[{}]", node.position()),
            None => write!(path, "/{local}[{}]", node.position()),
        };

        path
    })
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use xsd_parser_document::DocumentBuilder;
    use xsd_parser_xpath::XNode;

    use super::location;

    #[test]
    fn locations_count_the_positions_among_same_name_siblings() -> Result<(), Box<dyn Error>> {
        let mut builder = DocumentBuilder::new();
        builder.start_element("r", &[("xmlns:p", "urn:p")])?;
        for name in ["x", "p:x", "x"] {
            builder.start_element(name, &[])?;
            builder.end_element()?;
        }
        builder.end_element()?;
        let doc = builder.finish()?;
        let root = doc.root_node();
        let r = root.children().next().ok_or("no root element")?;
        let paths: Vec<_> = r.children().map(location).collect();

        assert_eq!(location(root), "");
        assert_eq!(location(r), "/r[1]");
        assert_eq!(paths, ["/r[1]/x[1]", "/r[1]/p:x[1]", "/r[1]/x[2]"]);

        Ok(())
    }
}
