//! Items and sequences.

use crate::tree::Node;

use super::{AtomicValue, EvalError};

/// An item of a [`Sequence`]: a node or an atomic value.
#[derive(Debug, Clone, PartialEq)]
pub enum Item<'a> {
    /// A node of some document.
    Node(Node<'a>),
    /// An atomic value.
    Atomic(AtomicValue),
}

/// A flat sequence of items.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sequence<'a>(Vec<Item<'a>>);

impl<'a> Sequence<'a> {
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
    pub fn items(&self) -> &[Item<'a>] {
        &self.0
    }

    /// Consumes the sequence and returns its items.
    #[must_use]
    pub fn into_items(self) -> Vec<Item<'a>> {
        self.0
    }

    /// The node items, skipping atomic values.
    pub fn nodes(&self) -> impl Iterator<Item = Node<'a>> + '_ {
        self.0.iter().filter_map(|item| match item {
            Item::Node(node) => Some(*node),
            Item::Atomic(_) => None,
        })
    }

    /// Atomizes the sequence: nodes become `xs:untypedAtomic` values of their string value.
    #[must_use]
    pub fn atomize(&self) -> Vec<AtomicValue> {
        self.0
            .iter()
            .map(|item| match item {
                Item::Node(node) => AtomicValue::UntypedAtomic(node.string_value()),
                Item::Atomic(value) => value.clone(),
            })
            .collect()
    }

    /// The atomized single value of the sequence, `None` if it is empty.
    pub(crate) fn single_atomic(&self) -> Result<Option<AtomicValue>, EvalError> {
        if self.len() > 1 {
            return Err(EvalError::new(
                "XPTY0004",
                "a single item was expected, found a sequence of several",
            ));
        }

        Ok(self.atomize().pop())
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
}

impl<'a> From<Vec<Item<'a>>> for Sequence<'a> {
    fn from(items: Vec<Item<'a>>) -> Self {
        Self(items)
    }
}

impl From<AtomicValue> for Sequence<'_> {
    fn from(value: AtomicValue) -> Self {
        Self(vec![Item::Atomic(value)])
    }
}

impl<'a> From<Node<'a>> for Sequence<'a> {
    fn from(node: Node<'a>) -> Self {
        Self(vec![Item::Node(node)])
    }
}

impl From<bool> for Sequence<'_> {
    fn from(value: bool) -> Self {
        Self::from(AtomicValue::Boolean(value))
    }
}

impl From<String> for Sequence<'_> {
    fn from(text: String) -> Self {
        Self::from(AtomicValue::String(text))
    }
}

impl<'a> From<Vec<Node<'a>>> for Sequence<'a> {
    fn from(nodes: Vec<Node<'a>>) -> Self {
        nodes.into_iter().map(Item::Node).collect()
    }
}

impl<'a> FromIterator<Item<'a>> for Sequence<'a> {
    fn from_iter<T: IntoIterator<Item = Item<'a>>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}
