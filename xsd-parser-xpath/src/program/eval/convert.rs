//! The function conversion rules of a declared type.

use crate::node::XNode;
use crate::program::ir::{ItemTest, SequenceType};
use crate::value::{EvalError, Item, Sequence};

impl SequenceType {
    /// Converts `value` to this type the way a function call converts an argument or a result: an
    /// atomic type atomizes the value, casts an untyped value to the type and promotes a number to a
    /// wider numeric type. The result has to match the type and its occurrence, or the conversion
    /// fails with `XPTY0004`.
    pub(super) fn convert<'a, TNode>(
        &self,
        value: Sequence<TNode>,
    ) -> Result<Sequence<TNode>, EvalError>
    where
        TNode: XNode<'a>,
    {
        let value = match self {
            SequenceType::Items {
                test: ItemTest::Atomic(target),
                ..
            } => value
                .into_atomized()
                .into_iter()
                .map(|item| item.promote(*target).map(Item::Atomic))
                .collect::<Result<Sequence<TNode>, _>>()?,
            SequenceType::Items {
                test: ItemTest::AnyAtomic,
                ..
            } => value
                .into_atomized()
                .into_iter()
                .map(Item::Atomic)
                .collect(),
            SequenceType::Empty | SequenceType::Items { .. } => value,
        };

        if self.matches(&value) {
            Ok(value)
        } else {
            Err(EvalError::new(
                "XPTY0004",
                "the value does not match the declared type",
            ))
        }
    }
}
