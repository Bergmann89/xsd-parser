//! Node handles into a [`Document`].

use std::cmp::Ordering;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::hash::{Hash, Hasher};
use std::ptr::from_ref;

use super::{lookup_namespace, Document, NodeData, QName};

/// Index of a node in the arena of one [`Document`], in document order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub(super) u32);

impl NodeId {
    /// Position of the node in its document's arena.
    #[must_use]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// Kind of a [`Node`]. Comments and processing instructions are not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    /// The document node.
    Document,
    /// An element.
    Element,
    /// An attribute. Namespace declarations are not attribute nodes.
    Attribute,
    /// A text node.
    Text,
}

/// A node together with the document it belongs to.
///
/// Two nodes are equal only if they are the same node of the same document. Nodes of different
/// documents have a stable but implementation-defined order (by document address, then by node
/// id), which is the document order inside one document. The document address is stable only
/// while the documents are borrowed, so compare nodes of different documents within one
/// evaluation result.
#[derive(Clone, Copy)]
pub struct Node<'a> {
    /// The document the node lives in.
    pub(super) doc: &'a Document,
    /// The index of the node in the arena of `doc`.
    pub(super) id: NodeId,
}

impl<'a> Node<'a> {
    /// The document this node belongs to.
    #[must_use]
    pub fn document(self) -> &'a Document {
        self.doc
    }

    /// Id of this node inside its document.
    #[must_use]
    pub fn id(self) -> NodeId {
        self.id
    }

    /// Kind of this node.
    #[must_use]
    pub fn kind(self) -> NodeKind {
        self.data().kind
    }

    /// Expanded name of an element or attribute.
    #[must_use]
    pub fn name(self) -> Option<&'a QName> {
        self.data().name.as_ref()
    }

    /// Lexical prefix of an element or attribute as written in the source.
    #[must_use]
    pub fn prefix(self) -> Option<&'a str> {
        self.data().prefix.as_deref()
    }

    /// Parent node, `None` for the document node.
    #[must_use]
    pub fn parent(self) -> Option<Node<'a>> {
        self.data().parent.map(|id| self.at(id))
    }

    /// Element and text children in document order.
    pub fn children(self) -> impl Iterator<Item = Node<'a>> {
        self.data().children.iter().map(move |&id| self.at(id))
    }

    /// Attribute nodes of an element in document order.
    pub fn attributes(self) -> impl Iterator<Item = Node<'a>> {
        self.data().attributes.iter().map(move |&id| self.at(id))
    }

    /// Text of a text node or value of an attribute, the empty string otherwise.
    #[must_use]
    pub fn value(self) -> &'a str {
        &self.data().value
    }

    /// Namespace declarations (`None` is the default namespace) made on this element.
    #[must_use]
    pub fn namespace_declarations(self) -> &'a [(Option<String>, String)] {
        &self.data().namespaces
    }

    /// String value: the concatenated text of an element or document, the value otherwise.
    #[must_use]
    pub fn string_value(self) -> String {
        let data = self.data();
        match data.kind {
            NodeKind::Attribute | NodeKind::Text => data.value.clone(),
            NodeKind::Document | NodeKind::Element => self
                .doc
                .nodes
                .get(self.id.index() + 1..data.end)
                .unwrap_or_default()
                .iter()
                .filter(|node| node.kind == NodeKind::Text)
                .map(|node| node.value.as_str())
                .collect(),
        }
    }

    /// Namespace URI bound to `prefix` (`None` is the default namespace) in scope at this node.
    #[must_use]
    pub fn lookup_namespace(self, prefix: Option<&str>) -> Option<&'a str> {
        let start = match self.kind() {
            NodeKind::Document | NodeKind::Element => Some(self.id),
            NodeKind::Attribute | NodeKind::Text => self.data().parent,
        };

        lookup_namespace(&self.doc.nodes, start, prefix)
    }

    /// Arena index one past the last node of this node's subtree.
    pub(crate) fn subtree_end(self) -> usize {
        self.data().end
    }

    /// The topmost ancestor, the node itself if it has no parent.
    pub(crate) fn top(self) -> Node<'a> {
        let mut node = self;
        while let Some(parent) = node.parent() {
            node = parent;
        }

        node
    }

    fn data(self) -> &'a NodeData {
        // A `Node` is only created for ids of its own document, so the index is in range.
        &self.doc.nodes[self.id.index()]
    }

    fn at(self, id: NodeId) -> Node<'a> {
        Node { doc: self.doc, id }
    }

    fn key(self) -> (usize, NodeId) {
        (from_ref(self.doc).addr(), self.id)
    }
}

impl Debug for Node<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "Node({}, {:?})", self.id.0, self.kind())
    }
}

impl PartialEq for Node<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Node<'_> {}

impl Hash for Node<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

impl PartialOrd for Node<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Node<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key().cmp(&other.key())
    }
}
