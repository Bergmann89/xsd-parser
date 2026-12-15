//! The arena that backs a [`Document`].

use std::sync::Arc;

use xsd_parser_xpath::{NodeKind, QName, XNode, XML_NAMESPACE};

use super::{Node, NodeId};

/// Immutable XML document with nodes in document order.
///
/// The nodes are stored sorted by their id, the document node first. The ids of a fully built
/// document are the consecutive numbers from `0`, so a node sits at the slot of its id. A
/// document that was thinned out while it was built has gaps in its ids and finds its nodes by
/// binary search; ids are never renumbered or reused.
#[derive(Debug, Clone)]
pub struct Document {
    /// The nodes sorted by id, the document node first.
    pub(super) nodes: Vec<NodeData>,
}

impl Document {
    /// The node with id `id`, `None` if the id does not belong to this document.
    #[must_use]
    pub fn node(&self, id: NodeId) -> Option<Node<'_>> {
        self.slot(id).map(|slot| NodeRef { id, slot }.resolve(self))
    }

    /// The document node.
    #[must_use]
    pub fn root_node(&self) -> Node<'_> {
        NodeRef::DOCUMENT.resolve(self)
    }

    /// Position of the node `id` in the sorted node list.
    ///
    /// The slot at `id - first id` holds the node in a document without gaps, which is the only
    /// check a fully built document ever needs; otherwise the id is searched.
    pub(super) fn slot(&self, id: NodeId) -> Option<usize> {
        let guess = id.index().checked_sub(self.nodes.first()?.id.index())?;
        if self.nodes.get(guess).is_some_and(|node| node.id == id) {
            return Some(guess);
        }

        let slot = self.nodes.partition_point(|node| node.id < id);

        self.nodes
            .get(slot)
            .is_some_and(|node| node.id == id)
            .then_some(slot)
    }
}

/// The arena entry of one node.
#[derive(Debug, Clone)]
pub(super) struct NodeData {
    /// The id of the node, unique and increasing in document order.
    pub(super) id: NodeId,
    /// What kind of node this is.
    pub(super) kind: NodeKind,
    /// Expanded name of an element or attribute.
    pub(super) name: Option<Arc<QName>>,
    /// The prefix the name was written with, if any.
    pub(super) prefix: Option<String>,
    /// Text content of a text node or value of an attribute.
    pub(super) value: String,
    /// The parent node, `None` for the document node.
    pub(super) parent: Option<NodeRef>,
    /// The child nodes in document order.
    pub(super) children: Vec<NodeRef>,
    /// The attribute nodes in document order.
    pub(super) attributes: Vec<NodeRef>,
    /// Namespace declarations made on this node as `(prefix, uri)` pairs.
    pub(super) namespaces: Vec<(Option<String>, String)>,
    /// Id one past the last descendant of this node, an id that no descendant has.
    pub(super) end: NodeId,
    /// The position among the siblings with the same expanded name, `0` for non-elements.
    pub(super) position: u32,
}

impl NodeData {
    pub(super) fn new(
        kind: NodeKind,
        name: Option<Arc<QName>>,
        prefix: Option<&str>,
        parent: Option<NodeRef>,
    ) -> Self {
        Self {
            id: NodeId(0),
            kind,
            name,
            prefix: prefix.map(str::to_owned),
            value: String::new(),
            parent,
            children: Vec::new(),
            attributes: Vec::new(),
            namespaces: Vec::new(),
            end: NodeId(0),
            position: 0,
        }
    }
}

/// A reference from one node to another that needs no search: the id of the node and its slot,
/// the position in the node list of the document.
///
/// A slot changes only when the builder compacts the list, and then the references of the moved
/// nodes are updated with them.
#[derive(Debug, Clone, Copy)]
pub(super) struct NodeRef {
    /// The id of the node.
    pub(super) id: NodeId,
    /// The position of the node in the node list of the document.
    pub(super) slot: usize,
}

impl NodeRef {
    /// The reference to the document node.
    pub(super) const DOCUMENT: Self = Self {
        id: NodeId(0),
        slot: 0,
    };

    /// The node the reference points to in `doc`.
    pub(super) fn resolve(self, doc: &Document) -> Node<'_> {
        Node {
            doc,
            id: self.id,
            slot: self.slot,
        }
    }

    /// Moves the reference to its place after `compact` removed the nodes from `from` on that
    /// are not in `keep`, which starts at the slot `start`. Gives `false` for a removed node.
    pub(super) fn remap(&mut self, from: NodeId, start: usize, keep: &[NodeId]) -> bool {
        if self.id < from {
            return true;
        }

        let Ok(index) = keep.binary_search(&self.id) else {
            return false;
        };

        self.slot = start + index;

        true
    }
}

/// Innermost binding of `prefix` on `start` or its ancestors. An empty URI undeclares the prefix
/// and yields `None`.
pub(super) fn lookup_namespace<'n>(
    start: Option<Node<'n>>,
    prefix: Option<&str>,
) -> Option<&'n str> {
    let mut current = start;
    while let Some(node) = current {
        if let Some((_, uri)) = node
            .namespace_declarations()
            .iter()
            .find(|(declared, _)| declared.as_deref() == prefix)
        {
            return Some(uri.as_str()).filter(|uri| !uri.is_empty());
        }

        current = node.parent();
    }

    (prefix == Some("xml")).then_some(XML_NAMESPACE)
}
