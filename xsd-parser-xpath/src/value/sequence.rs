//! Items and sequences.

use std::iter::FilterMap;
use std::slice::Iter;

use crate::node::XNode;

use super::{AtomicValue, EvalError};

/// An item of a [`Sequence`]: a node or an atomic value.
#[derive(Debug, Clone, PartialEq)]
pub enum Item<N> {
    /// A node of some tree.
    Node(N),
    /// An atomic value.
    Atomic(AtomicValue),
}

impl<N> Item<N> {
    /// The node, `None` for an atomic value.
    fn node(&self) -> Option<N>
    where
        N: Copy,
    {
        match self {
            Self::Node(node) => Some(*node),
            Self::Atomic(_) => None,
        }
    }
}

/// A flat sequence of items. All nodes of one sequence have the same node type.
#[derive(Debug, Clone, PartialEq)]
pub struct Sequence<N>(Vec<Item<N>>);

impl<N> Sequence<N> {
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
    pub fn items(&self) -> &[Item<N>] {
        &self.0
    }

    /// Consumes the sequence and returns its items.
    #[must_use]
    pub fn into_items(self) -> Vec<Item<N>> {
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
    pub fn nodes(&self) -> Nodes<'_, N>
    where
        N: Copy,
    {
        self.0.iter().filter_map(Item::node)
    }

    /// Atomizes the sequence: nodes become `xs:untypedAtomic` values of their string value.
    #[must_use]
    pub fn atomize<'a>(&self) -> Vec<AtomicValue>
    where
        N: XNode<'a>,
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
        N: XNode<'a>,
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
        N: XNode<'a>,
    {
        if self.len() > 1 {
            return Err(EvalError::several_items());
        }

        Ok(self.atomize().pop())
    }
}

/// The iterator of [`Sequence::nodes`].
pub type Nodes<'s, N> = FilterMap<Iter<'s, Item<N>>, fn(&Item<N>) -> Option<N>>;

impl<N> Default for Sequence<N> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<N> From<Vec<Item<N>>> for Sequence<N> {
    fn from(items: Vec<Item<N>>) -> Self {
        Self(items)
    }
}

impl<N> From<AtomicValue> for Sequence<N> {
    fn from(value: AtomicValue) -> Self {
        Self(vec![Item::Atomic(value)])
    }
}

impl<N> From<bool> for Sequence<N> {
    fn from(value: bool) -> Self {
        Self::from(AtomicValue::Boolean(value))
    }
}

impl<N> From<String> for Sequence<N> {
    fn from(text: String) -> Self {
        Self::from(AtomicValue::String(text))
    }
}

impl<'a, N> From<N> for Sequence<N>
where
    N: XNode<'a>,
{
    fn from(node: N) -> Self {
        Self(vec![Item::Node(node)])
    }
}

impl<'a, N> From<Vec<N>> for Sequence<N>
where
    N: XNode<'a>,
{
    fn from(nodes: Vec<N>) -> Self {
        nodes.into_iter().map(Item::Node).collect()
    }
}

impl<N> FromIterator<Item<N>> for Sequence<N> {
    fn from_iter<T: IntoIterator<Item = Item<N>>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}
