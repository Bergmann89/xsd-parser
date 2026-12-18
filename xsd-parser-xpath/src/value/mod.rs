//! Atomic values, items, sequences and evaluation errors.
//!
//! Evaluation works on [`Sequence`]s of [`Item`]s. An item is a node of any
//! [`XNode`](crate::XNode) tree or an [`AtomicValue`], which is a
//! [`TypedValue`](xsd_parser_types::xml::TypedValue) or an `xs:untypedAtomic` text, the
//! type of node values. The evaluator knows every atomic built-in type of XSD but `xs:NOTATION`
//! and `xs:anyAtomicType`, among them `xs:integer` (up to 10,000 digits), `xs:decimal` (at most
//! 28 fraction digits and 28-29 significant digits in total), the eight date and time types
//! (years -9999 to 9999) and the three duration types.

mod atomic;
mod casts;
mod error;
mod number;
mod sequence;
mod temporal;

pub use self::atomic::{AtomicType, AtomicValue};
pub use self::error::EvalError;
pub use self::sequence::{Item, Nodes, Sequence};

pub(crate) use self::atomic::XML_WHITESPACE;
pub(crate) use self::number::Number;
pub(crate) use self::temporal::compare_date_times;
