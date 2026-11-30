//! The arena that backs a [`Document`].

#[cfg(feature = "quick-xml")]
use std::io::BufRead;

#[cfg(feature = "quick-xml")]
use quick_xml::events::Event;
#[cfg(feature = "quick-xml")]
use quick_xml::Reader;

#[cfg(feature = "quick-xml")]
use super::{BuildError, DocumentBuilder};
use super::{Node, NodeId, NodeKind, QName, XML_NAMESPACE};

/// Immutable XML document with nodes in document order.
#[derive(Debug, Clone)]
pub struct Document {
    /// The arena of all nodes, the document node first.
    pub(super) nodes: Vec<NodeData>,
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

    /// Reads a document from an XML reader.
    ///
    /// Reads the whole input into memory. This is the reference path for tests and for small
    /// code lists loaded through `document()`; it is not the streaming path.
    ///
    /// Comments, processing instructions and the DTD are dropped, entity and character
    /// references are resolved.
    ///
    /// # Errors
    ///
    /// Returns a [`BuildError`] if the XML is malformed or uses an undeclared prefix or entity.
    #[cfg(feature = "quick-xml")]
    pub fn from_reader<R: BufRead>(reader: R) -> Result<Self, BuildError> {
        let mut reader = Reader::from_reader(reader);
        let mut builder = DocumentBuilder::new();
        let mut buffer = Vec::new();
        loop {
            match reader.read_event_into(&mut buffer)? {
                Event::Eof => break,
                event => builder.event(&event)?,
            }
            buffer.clear();
        }

        builder.finish()
    }

    /// Number of nodes in the arena.
    pub(crate) fn len(&self) -> usize {
        self.nodes.len()
    }

    /// The node at arena index `index`, `None` if the index is out of range.
    pub(crate) fn at(&self, index: usize) -> Option<Node<'_>> {
        self.node(NodeId(u32::try_from(index).ok()?))
    }
}

/// The arena entry of one node.
#[derive(Debug, Clone)]
pub(super) struct NodeData {
    /// What kind of node this is.
    pub(super) kind: NodeKind,
    /// Expanded name of an element or attribute.
    pub(super) name: Option<QName>,
    /// The prefix the name was written with, if any.
    pub(super) prefix: Option<String>,
    /// Text content of a text node or value of an attribute.
    pub(super) value: String,
    /// The parent node, `None` for the document node.
    pub(super) parent: Option<NodeId>,
    /// The child nodes in document order.
    pub(super) children: Vec<NodeId>,
    /// The attribute nodes in document order.
    pub(super) attributes: Vec<NodeId>,
    /// Namespace declarations made on this node as `(prefix, uri)` pairs.
    pub(super) namespaces: Vec<(Option<String>, String)>,
    /// Arena index one past the last descendant of this node.
    pub(super) end: usize,
}

impl NodeData {
    pub(super) fn new(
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
pub(super) fn lookup_namespace<'n>(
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
