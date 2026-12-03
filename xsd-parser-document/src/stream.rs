//! Projected documents: the tree of only the nodes a set of `XPath` rules needs, built from an
//! event stream.
//!
//! A [`ProjectionSet`](xsd_parser_xpath::stream::ProjectionSet) collects the patterns and
//! projections of all rules of one stream into a path automaton. A [`ProjectedBuilder`] is fed
//! the events of a document and builds the tree of only the nodes the set needs, in one shared
//! arena. When an element closes it removes the nodes of its subtree nobody needs anymore,
//! without renumbering the others; [`ProjectedBuilder::pin`] keeps a node of a pending
//! evaluation alive, with or without its subtree (see [`PinScope`]), and
//! [`ProjectedBuilder::peak_nodes`] reports the memory use.
//!
//! # Example
//!
//! Test `price > 10` on every `item` of a document without keeping more than one item at a time:
//!
//! ```
//! use xsd_parser_document::ProjectedBuilder;
//! use xsd_parser_xpath::stream::{Pattern, ProjectionSet};
//! use xsd_parser_xpath::{DynamicContext, Expr, Program, StaticContext};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let ctx = StaticContext::new();
//! let pattern = Pattern::compile(&Expr::parse("//item")?, &ctx)?;
//! let test = Program::compile(&Expr::parse("price > 10")?, &ctx)?;
//!
//! let mut set = ProjectionSet::new();
//! set.add_pattern(&pattern);
//! set.add(&pattern, &test.projection());
//!
//! let mut builder = ProjectedBuilder::new(&set);
//! let mut outcomes = Vec::new();
//! builder.start_element("list", &[])?;
//! for price in ["5", "20"] {
//!     builder.start_element("item", &[])?;
//!     assert!(pattern.matches(&builder.open_names()));
//!     let item = builder.current().ok_or("the item is open")?;
//!     builder.start_element("price", &[])?;
//!     builder.text(price)?;
//!     builder.end_element()?;
//!
//!     // Everything the test reads is complete when the item closes, before its data goes.
//!     let node = builder.document().node(item).ok_or("the item is kept")?;
//!     outcomes.push(test.evaluate(&DynamicContext::new(node))?.effective_boolean_value()?);
//!     builder.end_element()?;
//! }
//! builder.end_element()?;
//! builder.finish()?;
//!
//! assert_eq!(outcomes, [false, true]);
//! # Ok(())
//! # }
//! ```

use std::collections::BTreeMap;
use std::iter::successors;

use xsd_parser_xpath::stream::{Automaton, Hold, ProjectionSet, ReportId, StateId};
use xsd_parser_xpath::{NodeKind, QName, XNode};

use crate::common::{ArenaBuilder, BuildError, Document, Node, NodeId};

#[cfg(feature = "quick-xml")]
use crate::common::EventTarget;

/// Builds the projected document of an event stream.
///
/// Fed like a [`DocumentBuilder`](crate::DocumentBuilder), it keeps an element only if some
/// registered projection needs it or reaches a needed node below it, and text only inside
/// elements whose string value is needed. Everything else is skipped with its whole subtree, but
/// still checked: an undeclared prefix is an error also in a skipped subtree, and so are
/// unbalanced events.
///
/// The kept nodes live in one arena in document order. When an element closes, everything in its
/// subtree that no open element and no pin still needs is removed from the arena, so the arena
/// only holds what is still in use. The nodes that stay keep their [`NodeId`]; ids are neither
/// renumbered nor reused, so ids held by pending evaluations stay valid and the arena has gaps.
/// [`peak_nodes`](Self::peak_nodes) is the largest size it had.
///
/// The compaction of a closed element happens when the next event (or
/// [`finish`](Self::finish)) arrives, so the caller can evaluate what is due at the close
/// before the data goes.
#[derive(Debug)]
pub struct ProjectedBuilder<'s> {
    /// The tree of the kept nodes.
    inner: ArenaBuilder,
    /// Tells for every open element which projection paths still run below it.
    automaton: Automaton<'s>,
    /// All open elements, innermost last: what the arena does not know about them.
    open: Vec<Open>,
    /// The kept elements sorted by id, each with the depth whose close ends its own need, `0`
    /// for the end of the document.
    holds: Vec<(NodeId, usize)>,
    /// The nodes pending evaluations still need, with the number of pins per scope.
    pins: BTreeMap<NodeId, Pins>,
    /// The element closed last, whose subtree is not yet compacted.
    closed: Option<Closed>,
    /// The largest size the arena had.
    peak: usize,
}

/// What a [`pin`](ProjectedBuilder::pin) protects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinScope {
    /// The node itself; the nodes below survive only by their own holds.
    Node,
    /// The node and its whole subtree, for evaluations that read string values of complex
    /// elements (a `Subtree` projection).
    Subtree,
}

impl<'s> ProjectedBuilder<'s> {
    /// Creates a builder that keeps what `set` needs.
    #[must_use]
    pub fn new(set: &'s ProjectionSet) -> Self {
        let inner = ArenaBuilder::new();
        let peak = inner.len();

        Self {
            inner,
            automaton: Automaton::new(set),
            open: Vec::new(),
            holds: Vec::new(),
            pins: BTreeMap::new(),
            closed: None,
            peak,
        }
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
        self.sweep();
        let start = self.inner.resolve_start(name, attributes)?;

        let depth = self.open.len() + 1;
        let parent = self.open.last();
        let hold_of = |hold| match hold {
            Hold::Up(levels) => depth.saturating_sub(levels),
            Hold::DocumentEnd => 0,
        };
        let root = self.automaton.state(Automaton::ROOT);
        let inherited = match parent {
            Some(parent) => parent.keep_all.then_some(parent.base),
            None => root.needed().filter(|_| root.subtree()).map(hold_of),
        };
        let from = parent.map_or(Automaton::ROOT, |parent| parent.state);
        // An element no path runs in has a state without paths, which steps to itself: its
        // whole subtree is skipped without a flag.
        let state = self.automaton.step(from, &start.name);
        let info = self.automaton.state(state);
        let needed = info.needed().map(hold_of);
        let kept = parent.is_none() || inherited.is_some() || needed.is_some() || info.live();
        let keep_all = inherited.is_some() || info.subtree();
        let hold = match (inherited, needed) {
            (Some(inherited), Some(needed)) => inherited.min(needed),
            (Some(hold), None) | (None, Some(hold)) => hold,
            (None, None) => depth,
        };

        self.inner.open_element(start, kept)?;
        self.peak = self.peak.max(self.inner.len());
        if kept {
            self.holds
                .extend(self.inner.current().map(|node| (node, hold)));
        }
        self.open.push(Open {
            state,
            keep_all,
            base: hold,
        });

        Ok(())
    }

    /// Adds text to the open element, like
    /// [`DocumentBuilder::text`](crate::DocumentBuilder::text). The text is kept only at the top
    /// level, where the root checks of the document builder run, and inside elements whose string
    /// value is needed.
    ///
    /// # Errors
    ///
    /// Fails if there is no open element and the text is not whitespace only.
    pub fn text(&mut self, text: &str) -> Result<(), BuildError> {
        self.sweep();
        if self.open.last().is_none_or(|open| open.keep_all) {
            self.inner.text(text)?;
            self.peak = self.peak.max(self.inner.len());
        }

        Ok(())
    }

    /// Closes the innermost open element.
    ///
    /// # Errors
    ///
    /// Fails if no element is open.
    pub fn end_element(&mut self) -> Result<(), BuildError> {
        self.sweep();
        let depth = self.open.len();
        self.open.pop().ok_or(BuildError::UnexpectedEnd)?;
        let node = self.inner.current().ok_or(BuildError::UnexpectedEnd)?;
        self.inner.end_element()?;
        // The element is compacted by the sweep at the start of the next event, not here: until
        // then its subtree is complete, so the caller can evaluate it and pin what it still
        // needs. A skipped element has no hold, so that sweep removes it with its subtree.
        self.closed = Some(Closed { node, depth });

        Ok(())
    }

    /// The kept nodes built so far. Closed elements have their final extent, open ones do not.
    #[must_use]
    pub fn document(&self) -> &Document {
        self.inner.document()
    }

    /// The innermost open element, `None` if none is open. Every open element is in the arena.
    #[must_use]
    pub fn current(&self) -> Option<NodeId> {
        self.inner.current()
    }

    /// The expanded names of all open elements, outermost first, read from the arena.
    #[must_use]
    pub fn open_names(&self) -> Vec<&QName> {
        let mut names: Vec<&QName> = successors(self.inner.open_node(), |node| node.parent())
            .filter_map(Node::qname)
            .collect();
        names.reverse();

        names
    }

    /// The reports of the automaton for the innermost open element, empty if none is open. They
    /// tell the consumer which report paths of the projection set end at the element.
    #[must_use]
    pub fn reports(&self) -> &[ReportId] {
        self.open
            .last()
            .map_or(&[], |open| self.automaton.state(open.state).reports())
    }

    /// The number of open elements.
    #[must_use]
    pub fn depth(&self) -> usize {
        self.open.len()
    }

    /// Protects `node` from the compaction of an element around it until it is
    /// [unpinned](Self::unpin) as often as it was pinned with the same `scope`. Pin before the
    /// element of `node` ends.
    pub fn pin(&mut self, node: NodeId, scope: PinScope) {
        let pins = self.pins.entry(node).or_default();
        let count = pins.count_mut(scope);
        *count = count.saturating_add(1);
    }

    /// Releases one pin of `node` with `scope`.
    pub fn unpin(&mut self, node: NodeId, scope: PinScope) {
        if let Some(pins) = self.pins.get_mut(&node) {
            let count = pins.count_mut(scope);
            *count = count.saturating_sub(1);
            if pins.node == 0 && pins.subtree == 0 {
                self.pins.remove(&node);
            }
        }
    }

    /// The largest number of nodes the document held at any time, the document node included.
    #[must_use]
    pub fn peak_nodes(&self) -> usize {
        self.peak
    }

    /// Finishes the document.
    ///
    /// # Errors
    ///
    /// Fails if elements are still open or the document has no root element.
    pub fn finish(mut self) -> Result<Document, BuildError> {
        self.sweep();
        if !self.open.is_empty() {
            return Err(BuildError::UnclosedElements(self.open.len()));
        }

        self.inner.finish()
    }

    /// Compacts the subtree of the element closed by the previous event: everything in it that
    /// nothing open or pinned still needs is removed, together with the elements that have no
    /// needed node below them. Every event calls it first, so an element is compacted one event
    /// after it closed.
    fn sweep(&mut self) {
        let Some(closed) = self.closed.take() else {
            return;
        };
        if closed.depth <= 1 {
            return;
        }

        let first = self.holds.partition_point(|&(id, _)| id < closed.node);
        let survivors = self.survivors(&closed, first);
        let tail = self.holds.split_off(first);
        let doc = self.inner.document();
        let mut keep = Vec::new();
        for (&(id, _), survivor) in tail.iter().zip(&survivors) {
            let Some(node) = doc.node(id).filter(|_| survivor.alive) else {
                continue;
            };
            keep.push(id);
            keep.extend(node.attributes().map(Node::id));
            if survivor.needed {
                keep.extend(
                    node.children()
                        .filter(|child| child.kind() == NodeKind::Text)
                        .map(Node::id),
                );
            }
        }
        keep.sort_unstable();

        self.holds.extend(
            tail.into_iter()
                .zip(survivors)
                .filter_map(|(hold, survivor)| survivor.alive.then_some(hold)),
        );
        self.inner.compact(closed.node, &keep);
    }

    /// What happens to each kept element from `holds[first..]` on. Elements stay if they are
    /// needed or have a needed element below. A pinned element counts as needed, with its subtree
    /// for a [`PinScope::Subtree`] pin.
    fn survivors(&self, closed: &Closed, first: usize) -> Vec<Survivor> {
        let doc = self.inner.document();
        let tail = self.holds.get(first..).unwrap_or_default();
        let mut survivors: Vec<Survivor> = tail
            .iter()
            .map(|&(_, hold)| Survivor::new(hold < closed.depth))
            .collect();
        for (&pin, pins) in self.pins.range(closed.node..) {
            let from = tail.partition_point(|&(id, _)| id < pin);
            let to = if pins.subtree > 0 {
                let end = doc.node(pin).map(Node::subtree_end);
                end.map_or(0, |end| tail.partition_point(|&(id, _)| id < end))
            } else {
                tail.binary_search_by_key(&pin, |&(id, _)| id)
                    .map_or(0, |index| index.saturating_add(1))
            };
            for pinned in survivors.get_mut(from..to).unwrap_or_default() {
                *pinned = Survivor::new(true);
            }
        }

        for index in (0..tail.len()).rev() {
            if !survivors[index].alive {
                continue;
            }
            let parent = doc.node(tail[index].0).and_then(Node::parent).map(Node::id);
            let above = parent.and_then(|id| tail.binary_search_by_key(&id, |&(id, _)| id).ok());
            if let Some(above) = above {
                survivors[above].alive = true;
            }
        }

        survivors
    }
}

#[cfg(feature = "quick-xml")]
impl EventTarget for ProjectedBuilder<'_> {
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

/// The pins of one node, counted per scope.
#[derive(Debug, Default)]
struct Pins {
    /// The pins of [`PinScope::Node`].
    node: usize,
    /// The pins of [`PinScope::Subtree`].
    subtree: usize,
}

impl Pins {
    fn count_mut(&mut self, scope: PinScope) -> &mut usize {
        match scope {
            PinScope::Node => &mut self.node,
            PinScope::Subtree => &mut self.subtree,
        }
    }
}

/// An open element: what the arena does not know about it.
#[derive(Debug)]
struct Open {
    /// The state of the element in the automaton.
    state: StateId,
    /// Whether the whole subtree is kept.
    keep_all: bool,
    /// The hold that nodes kept only because of an enclosing subtree need get.
    base: usize,
}

/// A closed element whose subtree may still be compacted.
#[derive(Debug)]
struct Closed {
    /// The closed element.
    node: NodeId,
    /// The number of open elements including this one when it was open.
    depth: usize,
}

/// What the compaction does with a kept element of the closed subtree.
#[derive(Debug, Clone, Copy)]
struct Survivor {
    /// Whether the element stays: it is needed or has a needed element below.
    alive: bool,
    /// Whether the element itself is needed, its text included.
    needed: bool,
}

impl Survivor {
    fn new(needed: bool) -> Self {
        Self {
            alive: needed,
            needed,
        }
    }
}
