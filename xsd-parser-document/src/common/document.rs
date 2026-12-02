//! The arena that backs a [`Document`].

use super::{Node, NodeId};
use xsd_parser_xpath::{NodeKind, QName, XML_NAMESPACE};

/// Immutable XML document with nodes in document order.
#[derive(Debug, Clone)]
pub struct Document {
    /// The arena of all nodes, the document node first.
    pub(crate) nodes: Vec<NodeData>,
}

impl Document {
    /// Id of the document node.
    #[must_use]
    #[allow(
        clippy::unused_self,
        reason = "the document node is always the first node"
    )]
    pub fn root(&self) -> NodeId {
        NodeId(0)
    }

    /// The node with id `id`, `None` if the id does not belong to this document.
    #[must_use]
    pub fn node(&self, id: NodeId) -> Option<Node<'_>> {
        (id.index() < self.nodes.len()).then_some(Node { doc: self, id })
    }

    /// The document node.
    #[must_use]
    pub fn root_node(&self) -> Node<'_> {
        Node {
            doc: self,
            id: self.root(),
        }
    }

    /// The node at arena index `index`, `None` if the index is out of range.
    pub(crate) fn at(&self, index: usize) -> Option<Node<'_>> {
        self.node(NodeId(u32::try_from(index).ok()?))
    }
}

/// The arena entry of one node.
#[derive(Debug, Clone)]
pub(crate) struct NodeData {
    /// What kind of node this is.
    pub(crate) kind: NodeKind,
    /// Expanded name of an element or attribute.
    pub(crate) name: Option<QName>,
    /// The prefix the name was written with, if any.
    pub(crate) prefix: Option<String>,
    /// Text content of a text node or value of an attribute.
    pub(crate) value: String,
    /// The parent node, `None` for the document node.
    pub(crate) parent: Option<NodeId>,
    /// The child nodes in document order.
    pub(crate) children: Vec<NodeId>,
    /// The attribute nodes in document order.
    pub(crate) attributes: Vec<NodeId>,
    /// Namespace declarations made on this node as `(prefix, uri)` pairs.
    pub(crate) namespaces: Vec<(Option<String>, String)>,
    /// Arena index one past the last descendant of this node.
    pub(crate) end: usize,
}

impl NodeData {
    pub(crate) fn new(
        kind: NodeKind,
        name: Option<QName>,
        prefix: Option<&str>,
        parent: Option<NodeId>,
    ) -> Self {
        Self {
            kind,
            name,
            prefix: prefix.map(str::to_owned),
            value: String::new(),
            parent,
            children: Vec::new(),
            attributes: Vec::new(),
            namespaces: Vec::new(),
            end: 0,
        }
    }
}

/// Innermost binding of `prefix` on `start` or its ancestors. An empty URI undeclares the prefix
/// and yields `None`.
pub(crate) fn lookup_namespace<'n>(
    nodes: &'n [NodeData],
    start: Option<NodeId>,
    prefix: Option<&str>,
) -> Option<&'n str> {
    let mut current = start;
    while let Some(id) = current {
        let data = nodes.get(id.index())?;
        if let Some((_, uri)) = data
            .namespaces
            .iter()
            .find(|(declared, _)| declared.as_deref() == prefix)
        {
            return Some(uri.as_str()).filter(|uri| !uri.is_empty());
        }
        current = data.parent;
    }

    (prefix == Some("xml")).then_some(XML_NAMESPACE)
}
