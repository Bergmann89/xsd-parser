//! The stream that feeds events to the rules.

use std::fmt::{Debug, Formatter, Result as FmtResult, Write};
use std::iter::successors;

use quick_xml::events::Event;
use thiserror::Error;
use xsd_parser_document::{BuildError, EventTarget, Node, NodeId, ProjectedBuilder, QueryStream};
use xsd_parser_xpath::stream::{Outcome, QueryId, QuerySink};
use xsd_parser_xpath::{NodeKind, XNode};

use super::rule::RuleSet;
use super::sink::{RuleSink, TestResult};
use super::Resolver;

/// Evaluates the rules of a [`RuleSet`] on the events of one document.
///
/// Every element is matched against the contexts of the rules when it opens. The tests of the
/// winning rule of a group run when everything they reach is complete, usually when the
/// context element closes, on a tree that holds only the nodes the rules need. The outcome of
/// every test goes to the [`RuleSink`] together with the location of the context element.
pub struct RuleStream<'r, S: RuleSink> {
    /// Runs the queries of the rules and reports to the adapter.
    stream: QueryStream<'r, 'r, Rules<'r, S>>,
}

impl<'r, S: RuleSink> RuleStream<'r, S> {
    /// Creates a stream that reports to `sink`. Functions the compiled programs call that the
    /// evaluator does not know are resolved by `resolver`.
    pub fn new(rules: &'r RuleSet, resolver: Option<&'r Resolver>, sink: S) -> Self {
        let adapter = Rules { rules, sink };

        Self {
            stream: QueryStream::new(&rules.plan, resolver, adapter),
        }
    }

    /// Feeds one event.
    ///
    /// # Errors
    ///
    /// Fails on malformed XML: unbalanced events, a second root element, an undeclared prefix.
    pub fn event(&mut self, event: &Event<'_>) -> Result<(), StreamError> {
        Ok(self.stream.event(event)?)
    }

    /// Ends the document, runs what waited for it and returns the sink.
    ///
    /// # Errors
    ///
    /// Fails if elements are still open or the document has no root element.
    pub fn finish(self) -> Result<S, StreamError> {
        Ok(self.stream.finish()?.sink)
    }

    /// The largest number of nodes the projected document held at any time.
    #[must_use]
    pub fn peak_nodes(&self) -> usize {
        self.stream.peak_nodes()
    }
}

impl<S: RuleSink> Debug for RuleStream<'_, S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("RuleStream")
            .field("stream", &self.stream)
            .finish()
    }
}

/// The ways a stream can fail. Evaluation errors are outcomes, not stream errors.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum StreamError {
    /// The events do not form a well-formed document.
    #[error(transparent)]
    Build(#[from] BuildError),
}

/// Turns query results into rule results.
struct Rules<'r, S> {
    /// Maps queries back to rules.
    rules: &'r RuleSet,
    /// Receives the rule results.
    sink: S,
}

impl<S: RuleSink> QuerySink<ProjectedBuilder> for Rules<'_, S> {
    /// The location of the context element. The evaluator shares every tag in an `Rc` already,
    /// a second one would cost an allocation per pending candidate.
    type Tag = Box<str>;

    fn candidate(&mut self, _: QueryId, _: NodeId, node: Node<'_>) -> Box<str> {
        location(node).into_boxed_str()
    }

    fn result<'n, N: XNode<'n>>(
        &mut self,
        query: QueryId,
        expression: usize,
        tag: &Box<str>,
        outcome: Outcome<'_, 'n, N>,
    ) {
        let (Some(rule), Some(info)) = (
            self.rules.rule_id(query),
            self.rules.info(query, expression),
        ) else {
            return;
        };
        let messages = |index| {
            outcome.detail(index).map(|value| {
                value.map(|sequence| {
                    let items: Vec<_> =
                        sequence.atomize().iter().map(ToString::to_string).collect();

                    items.join(" ")
                })
            })
        };
        let result = TestResult {
            rule,
            test: expression,
            location: tag,
            document: None,
            outcome: outcome
                .value()
                .clone()
                .and_then(|sequence| sequence.effective_boolean_value()),
            info,
            messages: &messages,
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
