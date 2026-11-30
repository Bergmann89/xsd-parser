//! The implementations of the built-in functions.

use std::borrow::Cow;

use crate::program::ir::{BuiltIn, BuiltIn as B};
use crate::tree::{Node, NodeKind};
use crate::value::{AtomicValue, EvalError, Item, Sequence};

use super::Focus;

impl BuiltIn {
    /// Calls the function with the evaluated `args`.
    pub(super) fn call<'a>(
        self,
        args: &[Sequence<'a>],
        focus: &Focus<'a>,
    ) -> Result<Sequence<'a>, EvalError> {
        match self {
            B::Count => integer(arg(args, 0)?.len()),
            B::String => string(args, focus),
            B::Name => {
                let name = match node_arg(args, focus)? {
                    Some(node) => prefixed_name(node),
                    None => String::new(),
                };

                Ok(Sequence::from(AtomicValue::String(name)))
            }
            B::True => Ok(Sequence::from(AtomicValue::Boolean(true))),
            B::False => Ok(Sequence::from(AtomicValue::Boolean(false))),
            B::Position => integer(focus.position),
            B::Last => integer(focus.size),
            B::Constructor(target) => match arg(args, 0)?.single_atomic()? {
                Some(value) => value.cast(target).map(Sequence::from),
                None => Ok(Sequence::new()),
            },
            _ => Err(EvalError::new(
                "XPST0017",
                format!("{self:?} is not implemented yet"),
            )),
        }
    }
}

fn string<'a>(args: &[Sequence<'a>], focus: &Focus<'a>) -> Result<Sequence<'a>, EvalError> {
    let text = match context_or_arg(args, focus).items() {
        [] => String::new(),
        [Item::Node(node)] => node.string_value(),
        [Item::Atomic(value)] => value.to_string(),
        _ => return Err(single_item_expected()),
    };

    Ok(Sequence::from(AtomicValue::String(text)))
}

fn prefixed_name(node: Node<'_>) -> String {
    match (node.kind(), node.name(), node.prefix()) {
        (NodeKind::Element | NodeKind::Attribute, Some(name), Some(prefix)) => {
            format!("{prefix}:{}", name.local)
        }
        (NodeKind::Element | NodeKind::Attribute, Some(name), None) => name.local.clone(),
        _ => String::new(),
    }
}

fn integer<'a>(value: usize) -> Result<Sequence<'a>, EvalError> {
    i64::try_from(value)
        .map(|value| Sequence::from(AtomicValue::Integer(value)))
        .map_err(|_| EvalError::new("FOAR0002", "integer overflow"))
}

/// The argument at `index`. The compiler checks the arity, so a missing one is an error of the
/// function table and reported as such.
fn arg<'s, 'a>(args: &'s [Sequence<'a>], index: usize) -> Result<&'s Sequence<'a>, EvalError> {
    args.get(index)
        .ok_or_else(|| EvalError::new("XPST0017", "missing function argument"))
}

/// The first argument, or the context item for the zero-argument form.
fn context_or_arg<'s, 'a>(args: &'s [Sequence<'a>], focus: &Focus<'a>) -> Cow<'s, Sequence<'a>> {
    match args.first() {
        Some(arg) => Cow::Borrowed(arg),
        None => Cow::Owned(Sequence::from(vec![focus.item.clone()])),
    }
}

fn node_arg<'a>(args: &[Sequence<'a>], focus: &Focus<'a>) -> Result<Option<Node<'a>>, EvalError> {
    match context_or_arg(args, focus).items() {
        [] => Ok(None),
        [Item::Node(node)] => Ok(Some(*node)),
        _ => Err(EvalError::new("XPTY0004", "a single node was expected")),
    }
}

fn single_item_expected() -> EvalError {
    EvalError::new("XPTY0004", "a single item was expected")
}
