//! Axis walking and the node, name, sequence type and item tests.

use std::iter::{once, successors};

use crate::node::{NodeKind, XNode};
use crate::program::ir::{Axis, ItemTest, NameTest, NodeTest, Occurrence, SequenceType, Step};
use crate::value::{AtomicType, AtomicValue, Item, Sequence};

impl Axis {
    /// The nodes on this axis of `node`, in axis order: nearest first on reverse axes.
    pub(super) fn nodes<'a, TNode>(self, node: TNode) -> Vec<TNode>
    where
        TNode: XNode<'a>,
    {
        match self {
            Axis::Child => node.children().collect(),
            Axis::Attribute => node.attributes().collect(),
            Axis::Self_ => vec![node],
            Axis::Parent => node.parent().into_iter().collect(),
            Axis::Descendant => node.descendants().collect(),
            Axis::DescendantOrSelf => once(node).chain(node.descendants()).collect(),
            Axis::Ancestor => node.ancestors().collect(),
            Axis::AncestorOrSelf => once(node).chain(node.ancestors()).collect(),
            Axis::FollowingSibling => node
                .siblings()
                .into_iter()
                .skip_while(|n| *n != node)
                .skip(1)
                .collect(),
            Axis::PrecedingSibling => {
                let mut before: Vec<_> = node
                    .siblings()
                    .into_iter()
                    .take_while(|n| *n != node)
                    .collect();
                before.reverse();

                before
            }
            Axis::Following => node.following(),
            Axis::Preceding => node.preceding(),
        }
    }
}

impl Step {
    /// The nodes on the axis of `node` that pass the test, in axis order. Child and attribute
    /// nodes are tested while they are iterated.
    pub(super) fn axis_items<'a, TNode>(&self, principal: NodeKind, node: TNode) -> Vec<Item<TNode>>
    where
        TNode: XNode<'a>,
    {
        match self.axis {
            Axis::Child => node
                .children()
                .filter(|node| self.test.matches(principal, *node))
                .map(Item::Node)
                .collect(),
            Axis::Attribute => node
                .attributes()
                .filter(|node| self.test.matches(principal, *node))
                .map(Item::Node)
                .collect(),
            axis => axis
                .nodes(node)
                .into_iter()
                .filter(|node| self.test.matches(principal, *node))
                .map(Item::Node)
                .collect(),
        }
    }
}

/// Tree walks the evaluator builds on top of [`XNode`].
pub(super) trait NodeExt<'a>: XNode<'a> {
    /// The ancestors of the node, nearest first.
    fn ancestors(self) -> impl Iterator<Item = Self>;

    /// The topmost ancestor of the node, the node itself if it has no parent.
    fn top(self) -> Self;

    /// The children of the parent, the node included, for elements and text nodes. Other nodes
    /// have no siblings.
    fn siblings(self) -> Vec<Self>;

    /// The nodes after the subtree of the node in document order, attributes excluded. For an
    /// attribute the subtree of its element comes first, because attributes precede the
    /// children.
    fn following(self) -> Vec<Self>;

    /// The nodes before the node that are not its ancestors, nearest first, attributes excluded.
    fn preceding(self) -> Vec<Self>;
}

impl<'a, TNode> NodeExt<'a> for TNode
where
    TNode: XNode<'a>,
{
    fn ancestors(self) -> impl Iterator<Item = Self> {
        successors(self.parent(), |node| node.parent())
    }

    fn top(self) -> Self {
        self.ancestors().last().unwrap_or(self)
    }

    fn siblings(self) -> Vec<Self> {
        match (self.kind(), self.parent()) {
            (NodeKind::Element | NodeKind::Text, Some(parent)) => parent.children().collect(),
            _ => Vec::new(),
        }
    }

    /// The nodes after `self` in document order that are not its descendants, in document order. An
    /// attribute follows the descendants of its element.
    fn following(self) -> Vec<Self> {
        let mut nodes = Vec::new();
        let mut current = self;
        if self.kind() == NodeKind::Attribute {
            if let Some(element) = self.parent() {
                nodes.extend(element.descendants());
                current = element;
            }
        }

        while let Some(parent) = current.parent() {
            for sibling in parent
                .children()
                .skip_while(|child| *child != current)
                .skip(1)
            {
                nodes.push(sibling);
                nodes.extend(sibling.descendants());
            }

            current = parent;
        }

        nodes
    }

    /// The nodes before `self` in document order that are not its ancestors, in reverse document
    /// order.
    fn preceding(self) -> Vec<Self> {
        let mut nodes = Vec::new();
        let mut current = if self.kind() == NodeKind::Attribute {
            match self.parent() {
                Some(element) => element,
                None => return nodes,
            }
        } else {
            self
        };

        while let Some(parent) = current.parent() {
            let before: Vec<Self> = parent
                .children()
                .take_while(|child| *child != current)
                .collect();
            for sibling in before.into_iter().rev() {
                let mut below: Vec<Self> = sibling.descendants().collect();
                below.reverse();
                nodes.extend(below);
                nodes.push(sibling);
            }

            current = parent;
        }

        nodes
    }
}

impl NodeTest {
    pub(super) fn matches<'a, TNode>(&self, principal: NodeKind, node: TNode) -> bool
    where
        TNode: XNode<'a>,
    {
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
    pub(super) fn matches<'a, TNode>(&self, node: TNode) -> bool
    where
        TNode: XNode<'a>,
    {
        node.name().is_some_and(|name| self.matches_name(name))
    }
}

impl SequenceType {
    pub(super) fn matches<'a, TNode>(&self, value: &Sequence<TNode>) -> bool
    where
        TNode: XNode<'a>,
    {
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
    pub(super) fn matches<'a, TNode>(&self, item: &Item<TNode>) -> bool
    where
        TNode: XNode<'a>,
    {
        match (self, item) {
            (Self::AnyItem, _) | (Self::AnyAtomic, Item::Atomic(_)) => true,
            (Self::Atomic(atomic_type), Item::Atomic(value)) => {
                value.atomic_type() == *atomic_type
                    || (matches!(value, AtomicValue::Integer(_))
                        && *atomic_type == AtomicType::Decimal)
            }
            (Self::Node(test), Item::Node(node)) => test.matches(NodeKind::Element, *node),
            _ => false,
        }
    }
}
