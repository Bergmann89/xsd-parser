//! `XPath`-level building blocks for evaluating expressions on an event stream.
//!
//! A streaming consumer cannot keep the whole document, but the evaluator needs a tree. The
//! module closes the gap: a [`Projection`] says which nodes of the tree an
//! expression reaches and when everything it reaches is complete (its [`Anchor`]), so the
//! consumer keeps only those nodes and evaluates at that point on the unchanged evaluator.
//!
//! [`Program::projection`](crate::Program::projection) analyses a compiled program. Expressions
//! whose needs no path can bound are never rejected: they fall back to a whole subtree or the
//! whole document, see [`ProjectionClass`]. A fallback costs memory, never correctness.
//!
//! A [`Pattern`] is a rule context in the form of an XSLT match pattern. Its name steps are
//! matched against the names of the open elements without a tree, its predicates are programs
//! that run on the projected tree.

mod analyse;
mod pattern;
mod projection;

pub use self::pattern::Pattern;
pub use self::projection::{Anchor, Projection, ProjectionClass};
