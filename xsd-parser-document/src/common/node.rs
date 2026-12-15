//! Node handles into a [`Document`].

use std::cmp::Ordering;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::hash::{Hash, Hasher};
use std::ptr::from_ref;

use xsd_parser_xpath::{NameRef, NodeKind, QName, XNode};

use super::document::{lookup_namespace, Document, NodeData, NodeRef};
use super::BuildError;

/// Id of a node in one [`Document`]. Ids increase in document order and are never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub(super) u32);

impl NodeId {
    /// The number of the id. A document that was built without dropping nodes numbers them from
    /// `0` without gaps.
    #[must_use]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

impl TryFrom<usize> for NodeId {
    type Error = BuildError;

    fn try_from(value: usize) -> Result<Self, BuildError> {
        u32::try_from(value)
            .map(Self)
            .map_err(|_| BuildError::TooManyNodes)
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
    /// The id of the node.
    pub(super) id: NodeId,
    /// The position of the node in the node list of `doc`.
    pub(super) slot: usize,
}

impl<'a> Node<'a> {
    /// Id of this node inside its document.
    #[must_use]
    pub fn id(self) -> NodeId {
        self.id
    }

    /// Expanded name of an element or attribute, as stored in the document.
    #[must_use]
    pub fn qname(self) -> Option<&'a QName> {
        self.data().name.as_deref()
    }

    /// Namespace declarations (`None` is the default namespace) made on this element.
    #[must_use]
    pub fn namespace_declarations(self) -> &'a [(Option<String>, String)] {
        &self.data().namespaces
    }

    /// The position among the siblings with the same expanded name, counted from 1, siblings
    /// the projected builder dropped included; `0` for every node that is not an element.
    #[must_use]
    pub fn position(self) -> u32 {
        self.data().position
    }

    /// Id one past the last node of this node's subtree.
    pub(crate) fn subtree_end(self) -> NodeId {
        self.data().end
    }

    fn data(self) -> &'a NodeData {
        // A `Node` is only created for slots of its own document.
        &self.doc.nodes[self.slot]
    }

    fn resolve(self, node: NodeRef) -> Node<'a> {
        node.resolve(self.doc)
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
        self.data().parent.map(|node| self.resolve(node))
    }

    fn children(self) -> impl Iterator<Item = Self> {
        self.data()
            .children
            .iter()
            .map(move |&node| self.resolve(node))
    }

    fn attributes(self) -> impl Iterator<Item = Self> {
        self.data()
            .attributes
            .iter()
            .map(move |&node| self.resolve(node))
    }

    fn value(self) -> &'a str {
        &self.data().value
    }

    fn lookup_namespace(self, prefix: Option<&str>) -> Option<&'a str> {
        let start = match self.kind() {
            NodeKind::Document | NodeKind::Element => Some(self),
            NodeKind::Attribute | NodeKind::Text => self.parent(),
        };

        lookup_namespace(start, prefix)
    }

    /// The arena stores a subtree as one range of slots, so this is a slice walk. It is empty for
    /// an element that is still open, because its `end` is not final yet.
    fn descendants(self) -> impl Iterator<Item = Self> {
        let end_id = self.data().end;
        let beg = self.slot + 1;
        let tail = self.doc.nodes.get(beg..).unwrap_or_default();
        let len = tail.partition_point(|node| node.id < end_id);

        tail.iter()
            .take(len)
            .enumerate()
            .map(move |(offset, data)| {
                NodeRef {
                    id: data.id,
                    slot: beg + offset,
                }
                .resolve(self.doc)
            })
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
