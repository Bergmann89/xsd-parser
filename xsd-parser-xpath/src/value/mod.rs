//! Atomic values, items, sequences and evaluation errors.
//!
//! Evaluation works on [`Sequence`]s of [`Item`]s. An item is a node of any
//! [`XNode`](crate::XNode) tree or an [`AtomicValue`] of one of the supported types: `xs:string`,
//! `xs:boolean`, `xs:integer` (`i64`), `xs:decimal` ([`rust_decimal::Decimal`], at most 28
//! fraction digits and 28-29 significant digits in total) and `xs:double` (`f64`). Node values
//! are `xs:untypedAtomic`.

mod atomic;
mod decimal;
mod error;
mod sequence;

#[cfg(feature = "stream")]
mod slot;

pub use self::atomic::{AtomicType, AtomicValue};
pub use self::error::EvalError;
pub use self::sequence::{Item, Sequence};

#[cfg(feature = "stream")]
pub use self::slot::SlotValue;

pub(crate) use self::decimal::{exact_decimal, DecimalError};

#[cfg(feature = "stream")]
pub(crate) use self::slot::{multiple_keys, Applies, Key, KeyError, KeyType, KeyedValue, Scalar};
