//! Items and sequences.

use std::iter::FilterMap;
use std::slice::Iter;

use crate::node::XNode;

use super::{AtomicValue, EvalError};

/// An item of a [`Sequence`]: a node or an atomic value.
#[derive(Debug, Clone, PartialEq)]
pub enum Item<TNode> {
    /// A node of some tree.
    Node(TNode),
    /// An atomic value.
    Atomic(AtomicValue),
}

impl<TNode> Item<TNode> {
    /// The node, `None` for an atomic value.
    fn node(&self) -> Option<TNode>
    where
        TNode: Copy,
    {
        match self {
            Self::Node(node) => Some(*node),
            Self::Atomic(_) => None,
        }
    }
}

/// A flat sequence of items. All nodes of one sequence have the same node type.
#[derive(Debug, Clone, PartialEq)]
pub struct Sequence<TNode>(Vec<Item<TNode>>);

impl<TNode> Sequence<TNode> {
    /// Creates an empty sequence.
    #[must_use]
    pub fn new() -> Self {
        Self(Vec::new())
    }

    /// Number of items.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the sequence has no items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The items.
    #[must_use]
    pub fn items(&self) -> &[Item<TNode>] {
        &self.0
    }

    /// Consumes the sequence and returns its items.
    #[must_use]
    pub fn into_items(self) -> Vec<Item<TNode>> {
        self.0
    }

    /// The effective boolean value of the sequence.
    ///
    /// # Errors
    ///
    /// Fails with `FORG0006` if the sequence has no effective boolean value.
    pub fn effective_boolean_value(&self) -> Result<bool, EvalError> {
        match self.0.as_slice() {
            [] => Ok(false),
            [Item::Node(_), ..] => Ok(true),
            [Item::Atomic(value)] => Ok(match value {
                AtomicValue::Boolean(value) => *value,
                AtomicValue::String(text) | AtomicValue::UntypedAtomic(text) => !text.is_empty(),
                AtomicValue::Integer(value) => *value != 0,
                AtomicValue::Decimal(value) => !value.is_zero(),
                AtomicValue::Double(value) => value.abs() > 0.0,
            }),
            _ => Err(EvalError::new(
                "FORG0006",
                "a sequence of several atomic values has no effective boolean value",
            )),
        }
    }

    /// The node items, skipping atomic values.
    pub fn nodes(&self) -> Nodes<'_, TNode>
    where
        TNode: Copy,
    {
        self.0.iter().filter_map(Item::node)
    }

    /// Atomizes the sequence: nodes become `xs:untypedAtomic` values of their string value.
    #[must_use]
    pub fn atomize<'a>(&self) -> Vec<AtomicValue>
    where
        TNode: XNode<'a>,
    {
        self.0
            .iter()
            .map(|item| match item {
                Item::Node(node) => AtomicValue::UntypedAtomic(node.string_value()),
                Item::Atomic(value) => value.clone(),
            })
            .collect()
    }

    /// Atomizes the sequence by moving its atomic items instead of cloning them.
    pub(crate) fn into_atomized<'a>(self) -> Vec<AtomicValue>
    where
        TNode: XNode<'a>,
    {
        self.0
            .into_iter()
            .map(|item| match item {
                Item::Node(node) => AtomicValue::UntypedAtomic(node.string_value()),
                Item::Atomic(value) => value,
            })
            .collect()
    }

    /// The atomized single value of the sequence, `None` if it is empty.
    pub(crate) fn single_atomic<'a>(&self) -> Result<Option<AtomicValue>, EvalError>
    where
        TNode: XNode<'a>,
    {
        if self.len() > 1 {
            return Err(EvalError::several_items());
        }

        Ok(self.atomize().pop())
    }
}

/// The iterator of [`Sequence::nodes`].
pub type Nodes<'s, TNode> = FilterMap<Iter<'s, Item<TNode>>, fn(&Item<TNode>) -> Option<TNode>>;

impl<TNode> Default for Sequence<TNode> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<TNode> From<Vec<Item<TNode>>> for Sequence<TNode> {
    fn from(items: Vec<Item<TNode>>) -> Self {
        Self(items)
    }
}

impl<TNode> From<AtomicValue> for Sequence<TNode> {
    fn from(value: AtomicValue) -> Self {
        Self(vec![Item::Atomic(value)])
    }
}

impl<TNode> From<bool> for Sequence<TNode> {
    fn from(value: bool) -> Self {
        Self::from(AtomicValue::Boolean(value))
    }
}

impl<TNode> From<String> for Sequence<TNode> {
    fn from(text: String) -> Self {
        Self::from(AtomicValue::String(text))
    }
}

impl<'a, TNode> From<TNode> for Sequence<TNode>
where
    TNode: XNode<'a>,
{
    fn from(node: TNode) -> Self {
        Self(vec![Item::Node(node)])
    }
}

impl<'a, TNode> From<Vec<TNode>> for Sequence<TNode>
where
    TNode: XNode<'a>,
{
    fn from(nodes: Vec<TNode>) -> Self {
        nodes.into_iter().map(Item::Node).collect()
    }
}

impl<TNode> FromIterator<Item<TNode>> for Sequence<TNode> {
    fn from_iter<T: IntoIterator<Item = Item<TNode>>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}
