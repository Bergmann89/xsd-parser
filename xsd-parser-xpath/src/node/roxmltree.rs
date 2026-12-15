//! The node trait for `roxmltree` documents.

use std::cmp::Ordering;
use std::ptr::from_ref;

use ::roxmltree::{Attribute, Document, Node, NodeType};

use super::{NameRef, NodeKind, XNode, XML_NAMESPACE};

/// A node of a `roxmltree` document as an [`XNode`].
///
/// roxmltree attributes are not nodes, so an attribute is its element plus the index of the
/// attribute. The order is (document address, node id, attribute index + 1): attributes after
/// their element and before its children, and two documents never interleave.
///
/// # Limits
///
/// - roxmltree does not keep the prefix a name was written with. [`XNode::prefix`] of an element
///   reads it from the start tag in the input text, falling back to the lookup below if the tag
///   is not in the text. Of an attribute it is the prefix in scope for the namespace of the name,
///   which differs from the written one when several prefixes (or a prefix and the default
///   namespace) bind the same URI; `name()` in `XPath` follows it.
/// - Comments and processing instructions are skipped, so text around a comment stays two text
///   nodes, as in XDM.
/// - roxmltree rejects a DTD unless its parsing options allow one.
#[derive(Debug, Clone, Copy)]
pub struct RoxNode<'a, 'input> {
    /// The node, the owning element for an attribute.
    node: Node<'a, 'input>,
    /// The index of the attribute among the attributes of `node`.
    attribute: Option<usize>,
}

impl<'a, 'input> RoxNode<'a, 'input> {
    /// The document node of `document`.
    #[must_use]
    pub fn root(document: &'a Document<'input>) -> Self {
        Self {
            node: document.root(),
            attribute: None,
        }
    }

    /// `node` as a node of the model, `None` for comments and processing instructions.
    #[must_use]
    pub fn new(node: Node<'a, 'input>) -> Option<Self> {
        (node.is_root() || node.is_element() || node.is_text()).then_some(Self {
            node,
            attribute: None,
        })
    }

    /// The wrapped roxmltree node, the element for an attribute.
    #[must_use]
    pub fn node(self) -> Node<'a, 'input> {
        self.node
    }

    fn attribute_data(self) -> Option<Attribute<'a, 'input>> {
        self.attribute
            .and_then(|index| self.node.attributes().nth(index))
    }

    fn key(self) -> (usize, usize, usize) {
        (
            from_ref(self.node.document()).addr(),
            self.node.id().get_usize(),
            self.attribute.map_or(0, |index| index + 1),
        )
    }
}

impl<'a, 'input: 'a> XNode<'a> for RoxNode<'a, 'input> {
    fn kind(self) -> NodeKind {
        if self.attribute.is_some() {
            return NodeKind::Attribute;
        }

        match self.node.node_type() {
            NodeType::Root => NodeKind::Document,
            NodeType::Element => NodeKind::Element,
            // `new` never wraps comments and processing instructions.
            NodeType::Text | NodeType::Comment | NodeType::PI => NodeKind::Text,
        }
    }

    fn name(self) -> Option<NameRef<'a>> {
        if let Some(attribute) = self.attribute_data() {
            return Some(NameRef {
                namespace: attribute.namespace(),
                local: attribute.name(),
            });
        }

        self.node.is_element().then(|| {
            let name = self.node.tag_name();

            NameRef {
                namespace: name.namespace(),
                local: name.name(),
            }
        })
    }

    /// The prefix of an element is the one of its start tag, read from the input text. Where that
    /// fails, and for an attribute (`roxmltree` does not keep its written prefix), it is looked up
    /// by the namespace; if the namespace is also the default namespace that can be `None`.
    fn prefix(self) -> Option<&'a str> {
        let namespace = self.name()?.namespace?;
        let written = self.attribute.is_none().then(|| {
            let tag = self.node.document().input_text().get(self.node.range())?;
            let (name, _) = tag
                .strip_prefix('<')?
                .split_once(|c: char| c.is_whitespace() || matches!(c, '>' | '/'))?;

            Some(name.split_once(':').map(|(prefix, _)| prefix))
        });

        if let Some(Some(prefix)) = written {
            return prefix;
        }

        self.node.lookup_prefix(namespace)
    }

    fn parent(self) -> Option<Self> {
        if self.attribute.is_some() {
            return Some(Self {
                node: self.node,
                attribute: None,
            });
        }

        self.node.parent().and_then(Self::new)
    }

    fn children(self) -> impl Iterator<Item = Self> {
        self.attribute
            .is_none()
            .then(|| self.node.children().filter_map(Self::new))
            .into_iter()
            .flatten()
    }

    fn attributes(self) -> impl Iterator<Item = Self> {
        let count = match self.attribute {
            Some(_) => 0,
            None => self.node.attributes().len(),
        };

        (0..count).map(move |index| Self {
            node: self.node,
            attribute: Some(index),
        })
    }

    fn value(self) -> &'a str {
        match self.attribute_data() {
            Some(attribute) => attribute.value(),
            None => self
                .node
                .text()
                .filter(|_| self.node.is_text())
                .unwrap_or_default(),
        }
    }

    fn lookup_namespace(self, prefix: Option<&str>) -> Option<&'a str> {
        let scope = if self.node.is_text() {
            self.node.parent()?
        } else {
            self.node
        };

        match scope.lookup_namespace_uri(prefix) {
            Some(uri) => Some(uri).filter(|uri| !uri.is_empty()),
            None => (prefix == Some("xml")).then_some(XML_NAMESPACE),
        }
    }
}

impl PartialEq for RoxNode<'_, '_> {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for RoxNode<'_, '_> {}

impl PartialOrd for RoxNode<'_, '_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RoxNode<'_, '_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key().cmp(&other.key())
    }
}
