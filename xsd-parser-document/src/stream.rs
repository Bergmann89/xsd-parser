//! Projected documents: the tree of only the nodes a set of `XPath` queries needs, built from an
//! event stream.
//!
//! A [`ProjectedBuilder`] is fed the events of a document and builds the tree of only the nodes
//! an [`Evaluator`](xsd_parser_xpath::stream::Evaluator) asks for, in one shared arena: it hands
//! the name of every element to the evaluator and keeps what the answer, a
//! [`Need`](xsd_parser_xpath::stream::Need), says. When an element closes it removes the nodes of
//! its subtree nobody needs anymore, without renumbering the others. It is the
//! [`NodeStore`](xsd_parser_xpath::stream::NodeStore) of the evaluator: pinned nodes stay alive, and
//! [`ProjectedBuilder::peak_nodes`] reports the memory use.
//!
//! [`QueryStream`](crate::QueryStream) wires builder and evaluator together; drive the two by hand
//! only to inspect the arena while elements are open.

use std::collections::BTreeMap;

use xsd_parser_xpath::stream::{Content, Hold, Need, NodeOf, NodeStore, PinScope};
use xsd_parser_xpath::{NodeKind, QName, XNode};

use crate::common::{ArenaBuilder, BuildError, Document, Node, NodeId};

/// Builds the projected document of an event stream.
///
/// Fed like a [`DocumentBuilder`](crate::DocumentBuilder), it asks for every element what to keep
/// and keeps text only inside elements whose string value is needed, or, for
/// [`Content::OwnText`], until the element's first child element starts. A dropped element is not
/// kept beyond its end, but still checked: an undeclared prefix is an error also in a dropped
/// subtree, and so are unbalanced events.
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
pub struct ProjectedBuilder {
    /// The tree of the kept nodes.
    inner: ArenaBuilder,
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

impl ProjectedBuilder {
    /// Creates a builder that holds only the document node.
    #[must_use]
    pub fn new() -> Self {
        let inner = ArenaBuilder::new();
        let peak = inner.len();

        Self {
            inner,
            open: Vec::new(),
            holds: Vec::new(),
            pins: BTreeMap::new(),
            closed: None,
            peak,
        }
    }

    /// Opens an element, like
    /// [`DocumentBuilder::start_element`](crate::DocumentBuilder::start_element), and asks `need`
    /// what to keep of it. `need` is not called for an element inside a dropped one. Returns the
    /// element, `None` if it is dropped; the caller makes no evaluator call for a dropped element.
    ///
    /// # Errors
    ///
    /// Fails if a second root element is started, a prefix is not declared or the document
    /// becomes too large.
    pub fn start_element<F>(
        &mut self,
        name: &str,
        attributes: &[(&str, &str)],
        need: F,
    ) -> Result<Option<NodeId>, BuildError>
    where
        F: FnOnce(&QName) -> Need,
    {
        self.sweep();
        let start = self.inner.resolve_start(name, attributes)?;
        let depth = self.open.len() + 1;
        let need = match self.open.last() {
            Some(parent) if parent.dropped => Need::Drop,
            _ => need(&start.name),
        };
        let (kept, content, hold) = match need {
            Need::Drop => (false, Content::Element, depth),
            Need::Keep { content, hold } => (
                hold.is_some() || content == Content::Subtree,
                content,
                match hold {
                    Some(Hold::Up(levels)) => depth.saturating_sub(levels),
                    Some(Hold::DocumentEnd) => 0,
                    None => depth,
                },
            ),
        };

        if let Some(parent) = self
            .open
            .last_mut()
            .filter(|parent| parent.content == Content::OwnText)
        {
            parent.content = Content::Element;
            self.remove_text();
        }
        self.inner.open_element(start, kept)?;
        self.peak = self.peak.max(self.inner.len());
        let node = self.inner.current();
        if kept {
            self.holds.extend(node.map(|node| (node, hold)));
        }
        let dropped = need == Need::Drop;
        self.open.push(Open { content, dropped });

        Ok(node.filter(|_| !dropped))
    }

    /// Adds text to the open element, like
    /// [`DocumentBuilder::text`](crate::DocumentBuilder::text). The text is kept only at the top
    /// level, where the root checks of the document builder run, inside elements whose string
    /// value is needed and inside elements that keep their own text and have no child element
    /// yet.
    ///
    /// # Errors
    ///
    /// Fails if there is no open element and the text is not whitespace only.
    pub fn text(&mut self, text: &str) -> Result<(), BuildError> {
        self.sweep();
        if self
            .open
            .last()
            .is_none_or(|open| open.content != Content::Element)
        {
            self.inner.text(text)?;
            self.peak = self.peak.max(self.inner.len());
        }

        Ok(())
    }

    /// Closes the innermost open element and returns it, `None` if it was dropped.
    ///
    /// # Errors
    ///
    /// Fails if no element is open.
    pub fn end_element(&mut self) -> Result<Option<NodeId>, BuildError> {
        self.sweep();
        let depth = self.open.len();
        let open = self.open.pop().ok_or(BuildError::UnexpectedEnd)?;
        let node = self.inner.current().ok_or(BuildError::UnexpectedEnd)?;
        self.inner.end_element()?;
        // The next event compacts the element, so until then the caller can still evaluate it and
        // pin what it needs. A dropped or passed-through element has no hold and goes with it.
        self.closed = Some(Closed { node, depth });

        Ok((!open.dropped).then_some(node))
    }

    /// The kept nodes built so far. Closed elements have their final extent, open ones do not.
    #[must_use]
    pub fn document(&self) -> &Document {
        self.inner.document()
    }

    /// Ends the document: checks that no element is open and the root element exists, and gives
    /// the document node its final extent, so evaluations at the end see the whole tree.
    /// Returns the document node for [`Evaluator::finish`](xsd_parser_xpath::stream::Evaluator::finish);
    /// [`finish`](Self::finish) may follow.
    ///
    /// # Errors
    ///
    /// Fails if elements are still open or the document has no root element.
    pub fn end_document(&mut self) -> Result<NodeId, BuildError> {
        self.sweep();
        if !self.open.is_empty() {
            return Err(BuildError::UnclosedElements(self.open.len()));
        }
        self.inner.end_document()?;

        Ok(self.inner.document().root())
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

    /// Deletes the text of the innermost open element: while it has no child element, its text is
    /// the last node of the arena.
    fn remove_text(&mut self) {
        let text = self
            .inner
            .open_node()
            .and_then(|open| open.children().last())
            .filter(|last| last.kind() == NodeKind::Text)
            .map(Node::id);
        if let Some(text) = text {
            self.inner.compact(text, &[]);
        }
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

impl Default for ProjectedBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl<'n> NodeOf<'n> for ProjectedBuilder {
    type Node = Node<'n>;
}

impl NodeStore for ProjectedBuilder {
    type Handle = NodeId;

    fn node(&self, handle: NodeId) -> Option<Node<'_>> {
        self.document().node(handle)
    }

    fn pin(&mut self, handle: NodeId, scope: PinScope) {
        let pins = self.pins.entry(handle).or_default();
        let count = pins.count_mut(scope);
        *count = count.saturating_add(1);
    }

    fn unpin(&mut self, handle: NodeId, scope: PinScope) {
        if let Some(pins) = self.pins.get_mut(&handle) {
            let count = pins.count_mut(scope);
            *count = count.saturating_sub(1);
            if pins.node == 0 && pins.subtree == 0 {
                self.pins.remove(&handle);
            }
        }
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
    /// What is kept of the element besides itself and its attributes.
    content: Content,
    /// Whether the element was dropped: nothing inside it is asked for.
    dropped: bool,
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
