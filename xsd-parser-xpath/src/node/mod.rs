//! The node trait the evaluator walks, and expanded names.
//!
//! The evaluator never sees a concrete tree. Everything it needs from a node goes through
//! [`XNode`], so one compiled program runs on every tree type that implements it.

mod name;

#[cfg(feature = "roxmltree")]
mod roxmltree;

use std::fmt::Debug;
use std::iter::from_fn;

pub use self::name::{QName, FN_NAMESPACE, XML_NAMESPACE, XS_NAMESPACE};

#[cfg(feature = "roxmltree")]
pub use self::roxmltree::RoxNode;

/// Kind of a node. Comments and processing instructions are not nodes of the model.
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

/// An expanded name borrowed from a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NameRef<'a> {
    /// Namespace URI, `None` for names in no namespace.
    pub namespace: Option<&'a str>,
    /// Local part of the name.
    pub local: &'a str,
}

impl<'a> From<&'a QName> for NameRef<'a> {
    fn from(name: &'a QName) -> Self {
        Self {
            namespace: name.namespace.as_deref(),
            local: &name.local,
        }
    }
}

/// A node of a tree the evaluator can walk. The handle is cheap to copy; names and values
/// borrow from the tree for `'a`, and so does the handle (`Self: 'a`), so generic code needs no
/// extra `N: 'a` bound.
///
/// # Document order
///
/// `Ord` is document order: inside one tree a node comes before its
/// attributes, its attributes before its children, and children in document order. Nodes of
/// distinct trees never interleave: all nodes of one tree sort before all nodes of the other
/// (which tree comes first is up to the implementation, but it must be stable). Sorting and
/// deduplicating path results, `union`, `intersect`, `except`, `<<` and `>>` use it directly.
///
/// Attributes are nodes of the same type. Namespace declarations are not attributes.
pub trait XNode<'a>: Copy + Eq + Ord + Debug + 'a {
    /// Kind of this node.
    fn kind(self) -> NodeKind;

    /// Expanded name of an element or attribute, `None` for other kinds.
    fn name(self) -> Option<NameRef<'a>>;

    /// The prefix of the name as written, `None` if unprefixed or not known.
    fn prefix(self) -> Option<&'a str>;

    /// Parent node: the element of an attribute, `None` for the root.
    fn parent(self) -> Option<Self>;

    /// Element and text children in document order.
    fn children(self) -> impl Iterator<Item = Self>;

    /// Attribute nodes of an element in document order, nothing for other kinds.
    fn attributes(self) -> impl Iterator<Item = Self>;

    /// Text of a text node or value of an attribute, the empty string otherwise.
    fn value(self) -> &'a str;

    /// Namespace URI bound to `prefix` (`None` is the default namespace) in scope at this node.
    /// `xml` is always bound; an undeclared or undeclaring binding is `None`.
    fn lookup_namespace(self, prefix: Option<&str>) -> Option<&'a str>;

    /// String value: the concatenated text of an element or document, the value otherwise.
    fn string_value(self) -> String {
        match self.kind() {
            NodeKind::Attribute | NodeKind::Text => self.value().to_owned(),
            NodeKind::Document | NodeKind::Element => self
                .descendants()
                .filter(|node| node.kind() == NodeKind::Text)
                .map(Self::value)
                .collect(),
        }
    }

    /// The descendants (the `descendant` axis, no attributes) in document order.
    fn descendants(self) -> impl Iterator<Item = Self> {
        let mut stack: Vec<Self> = self.children().collect();
        stack.reverse();

        from_fn(move || {
            let node = stack.pop()?;
            let at = stack.len();
            stack.extend(node.children());
            if let Some(added) = stack.get_mut(at..) {
                added.reverse();
            }

            Some(node)
        })
    }
}
