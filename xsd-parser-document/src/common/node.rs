//! Node handles into a [`Document`].

use std::cmp::Ordering;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::hash::{Hash, Hasher};
use std::ptr::from_ref;

use xsd_parser_xpath::{NameRef, NodeKind, QName, XNode};

use super::document::{lookup_namespace, Document, NodeData};

/// Index of a node in the arena of one [`Document`], in document order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub(crate) u32);

impl NodeId {
    /// Position of the node in its document's arena.
    #[must_use]
    pub fn index(self) -> usize {
        self.0 as usize
    }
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

    /// Expanded name of an element or attribute, as stored in the document.
    #[must_use]
    pub fn qname(self) -> Option<&'a QName> {
        self.data().name.as_ref()
    }

    /// Namespace declarations (`None` is the default namespace) made on this element.
    #[must_use]
    pub fn namespace_declarations(self) -> &'a [(Option<String>, String)] {
        &self.data().namespaces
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

impl<'a> XNode<'a> for Node<'a> {
    fn kind(self) -> NodeKind {
        self.data().kind
    }

    fn name(self) -> Option<NameRef<'a>> {
        self.qname().map(NameRef::from)
    }

    fn prefix(self) -> Option<&'a str> {
        self.data().prefix.as_deref()
    }

    fn parent(self) -> Option<Self> {
        self.data().parent.map(|id| self.at(id))
    }

    fn children(self) -> impl Iterator<Item = Self> {
        self.data().children.iter().map(move |&id| self.at(id))
    }

    fn attributes(self) -> impl Iterator<Item = Self> {
        self.data().attributes.iter().map(move |&id| self.at(id))
    }

    fn value(self) -> &'a str {
        &self.data().value
    }

    fn lookup_namespace(self, prefix: Option<&str>) -> Option<&'a str> {
        let start = match self.kind() {
            NodeKind::Document | NodeKind::Element => Some(self.id),
            NodeKind::Attribute | NodeKind::Text => self.data().parent,
        };

        lookup_namespace(&self.doc.nodes, start, prefix)
    }

    /// The arena stores a subtree as one id range, so this is a slice walk.
    fn descendants(self) -> impl Iterator<Item = Self> {
        let doc = self.doc;

        (self.id.index() + 1..self.data().end)
            .filter_map(move |index| doc.at(index))
            .filter(|node| node.kind() != NodeKind::Attribute)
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
