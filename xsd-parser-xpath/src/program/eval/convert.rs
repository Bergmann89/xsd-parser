//! The function conversion rules of a declared type.

use crate::node::XNode;
use crate::program::ir::{ItemTest, SequenceType};
use crate::value::{AtomicType, AtomicValue, EvalError, Item, Sequence};

/// Converts `value` to `type_` the way a function call converts an argument or a result: an
/// atomic type atomizes the value, casts an untyped value to the type and promotes a number to a
/// wider numeric type. The result has to match the type and its occurrence, or the conversion
/// fails with `XPTY0004`.
pub(super) fn convert<'a, N>(
    value: Sequence<N>,
    type_: &SequenceType,
) -> Result<Sequence<N>, EvalError>
where
    N: XNode<'a>,
{
    let value = match type_ {
        SequenceType::Items {
            test: ItemTest::Atomic(target),
            ..
        } => value
            .into_atomized()
            .into_iter()
            .map(|item| promote(item, *target).map(Item::Atomic))
            .collect::<Result<Sequence<N>, _>>()?,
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
    if type_.matches(&value) {
        Ok(value)
    } else {
        Err(EvalError::new(
            "XPTY0004",
            "the value does not match the declared type",
        ))
    }
}

/// `value` as an item of `target`, as far as the conversion rules reach.
fn promote(value: AtomicValue, target: AtomicType) -> Result<AtomicValue, EvalError> {
    match (&value, target) {
        (AtomicValue::UntypedAtomic(_), target) if target != AtomicType::UntypedAtomic => {
            value.cast(target)
        }
        (AtomicValue::Integer(_) | AtomicValue::Decimal(_), AtomicType::Double) => {
            value.cast(target)
        }
        _ => Ok(value),
    }
}
