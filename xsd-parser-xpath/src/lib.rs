//! `XPath` parser, compiler and reference evaluator for `xsd-parser`.

pub mod ast;

pub use self::ast::{Expr, ParseError, MAX_NESTING_DEPTH};
