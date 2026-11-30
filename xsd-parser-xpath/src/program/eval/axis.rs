//! Axis walking and the node, name, sequence type and item tests.

use std::iter::{once, successors};
use std::ops::Range;

use crate::program::ir::{
    Axis, ItemTest, NameTest, NamespaceTest, NodeTest, Occurrence, SequenceType,
};
use crate::tree::{Node, NodeKind};
use crate::value::{AtomicType, AtomicValue, Item, Sequence};

impl Axis {
    /// The nodes on this axis of `node`, in axis order: nearest first on reverse axes.
    pub(super) fn nodes<'a>(self, node: Node<'a>) -> Vec<Node<'a>> {
        let doc = node.document();
        let index = node.id().index();
        let end = node.subtree_end();
        let not_attribute = |node: &Node<'a>| node.kind() != NodeKind::Attribute;
        let range = |range: Range<usize>| -> Vec<Node<'a>> {
            range
                .filter_map(|index| doc.at(index))
                .filter(not_attribute)
                .collect()
        };
        let ancestors = || successors(node.parent(), |node| node.parent());
        let siblings = || -> Vec<Node<'a>> {
            match (node.kind(), node.parent()) {
                (NodeKind::Element | NodeKind::Text, Some(parent)) => parent.children().collect(),
                _ => Vec::new(),
            }
        };

        match self {
            Axis::Child => node.children().collect(),
            Axis::Attribute => node.attributes().collect(),
            Axis::Self_ => vec![node],
            Axis::Parent => node.parent().into_iter().collect(),
            Axis::Descendant => range(index + 1..end),
            Axis::DescendantOrSelf => once(node).chain(range(index + 1..end)).collect(),
            Axis::Ancestor => ancestors().collect(),
            Axis::AncestorOrSelf => once(node).chain(ancestors()).collect(),
            Axis::FollowingSibling => siblings()
                .into_iter()
                .skip_while(|n| *n != node)
                .skip(1)
                .collect(),
            Axis::PrecedingSibling => {
                let mut before: Vec<_> =
                    siblings().into_iter().take_while(|n| *n != node).collect();
                before.reverse();

                before
            }
            Axis::Following => range(end..doc.len()),
            Axis::Preceding => (0..index)
                .rev()
                .filter_map(|index| doc.at(index))
                .filter(not_attribute)
                .filter(|candidate| candidate.subtree_end() <= node.id().index())
                .collect(),
        }
    }
}

impl NodeTest {
    pub(super) fn matches(&self, principal: NodeKind, node: Node<'_>) -> bool {
        match self {
            Self::Name(test) => node.kind() == principal && test.matches(node),
            Self::AnyKind => true,
            Self::Text => node.kind() == NodeKind::Text,
            Self::Document => node.kind() == NodeKind::Document,
            Self::Element(test) => {
                node.kind() == NodeKind::Element
                    && test.as_ref().is_none_or(|test| test.matches(node))
            }
            Self::Attribute(test) => {
                node.kind() == NodeKind::Attribute
                    && test.as_ref().is_none_or(|test| test.matches(node))
            }
        }
    }
}

impl NameTest {
    pub(super) fn matches(&self, node: Node<'_>) -> bool {
        let Some(name) = node.name() else {
            return false;
        };
        let namespace = match &self.namespace {
            NamespaceTest::Any => true,
            NamespaceTest::NoNamespace => name.namespace.is_none(),
            NamespaceTest::Uri(uri) => name.namespace.as_ref() == Some(uri),
        };

        namespace && self.local.as_ref().is_none_or(|local| *local == name.local)
    }
}

impl SequenceType {
    pub(super) fn matches(&self, value: &Sequence<'_>) -> bool {
        match self {
            Self::Empty => value.is_empty(),
            Self::Items { test, occurrence } => {
                let count = match occurrence {
                    Occurrence::One => value.len() == 1,
                    Occurrence::Optional => value.len() <= 1,
                    Occurrence::ZeroOrMore => true,
                    Occurrence::OneOrMore => !value.is_empty(),
                };

                count && value.items().iter().all(|item| test.matches(item))
            }
        }
    }
}

impl ItemTest {
    pub(super) fn matches(&self, item: &Item<'_>) -> bool {
        match (self, item) {
            (Self::AnyItem, _) | (Self::AnyAtomic, Item::Atomic(_)) => true,
            (Self::Atomic(ty), Item::Atomic(value)) => {
                value.atomic_type() == *ty
                    || (matches!(value, AtomicValue::Integer(_)) && *ty == AtomicType::Decimal)
            }
            (Self::Node(test), Item::Node(node)) => test.matches(NodeKind::Element, *node),
            _ => false,
        }
    }
}
