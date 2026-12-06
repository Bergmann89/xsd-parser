//! `XPath` parser, compiler and reference evaluator for `xsd-parser`.
//!
//! An expression goes through three steps: [`Expr::parse`] builds a lossless syntax tree,
//! [`Program::compile`] resolves names against a [`StaticContext`] and lowers the tree into an
//! owned program, and [`Program::evaluate`] runs the program against any tree whose nodes
//! implement [`XNode`] in a [`DynamicContext`]. The crate exists to run Schematron assertions as a reference, it is not
//! a general purpose `XPath` engine.
//!
//! # Supported subset
//!
//! The evaluator implements `XPath` 2.0 semantics for `xs:string`, `xs:boolean`, `xs:integer`,
//! `xs:decimal`, `xs:double` and `xs:untypedAtomic` (the type of every node value), with path
//! expressions, predicates, general and value comparisons, arithmetic, `for`, `some` and
//! `every`, `if`, `to` ranges, set operators and a library of the common string, numeric,
//! boolean, node and sequence functions. The processor is not schema-aware: nothing is typed
//! by a schema, node values stay untyped and need an explicit `xs:decimal(..)` or similar.
//!
//! The parser accepts the `XPath` 3.1 grammar, the compiler rejects every construct it cannot
//! evaluate (for example `let`, maps, arrays, arrow and simple map operators, `schema-element`
//! tests, the namespace axis) with [`CompileError::Unsupported`], and unknown functions with
//! [`CompileError::UnknownFunction`]. Functions that are not built in, such as `document()`,
//! are provided by the host through a [`FunctionResolver`]. The same resolver is handed to the
//! [`StaticContext`] as [`FunctionSignatures`], so the compiler knows which calls exist.
//!
//! # Streaming
//!
//! The `stream` module (feature `stream`) analyses which nodes of a document a compiled program
//! reaches (`Program::projection`), so a consumer of an event stream can keep only those nodes and run
//! the evaluator on the reduced tree.
//!
//! # Features
//!
//! The `roxmltree` feature implements the node trait for `roxmltree` documents (`RoxNode`). The
//! arena document of `xsd-parser` lives in the crate `xsd-parser-document`.
//!
//! # Limits
//!
//! - `xs:decimal` is [`rust_decimal::Decimal`]: at most 28 fraction digits and 28-29 significant
//!   digits in total (its 96-bit mantissa). Results beyond the range fail with `FOAR0002`,
//!   casts and decimal literals with more digits fail with `FOCA0006` or are parse errors.
//! - Expressions are limited by [`MAX_NESTING_DEPTH`] (16 levels of nesting) and `to` ranges by
//!   [`MAX_RANGE_ITEMS`] (10 million items, `XPDY0130`). Both are fixed constants that protect
//!   the stack and the memory against untrusted expressions. Operator and path chains are
//!   evaluated in loops, so only real nesting costs stack, not the length of a chain.
//! - Nodes of several trees can share one sequence (for example code lists from `document()`).
//!   They are ordered by the `Ord` of the node type, which never interleaves two trees. Host
//!   functions such as `document()` own the trees they return nodes from.
//! - `namespace-uri()` returns `xs:string`, there is no `xs:anyURI`.
//! - Names in expressions are ASCII only.
//! - There are no date and time types and no regex functions.
//!
//! # Example
//!
//! ```
//! use xsd_parser_xpath::{DynamicContext, Expr, Program, RoxNode, StaticContext};
//!
//! let doc = roxmltree::Document::parse(r#"<invoice total="10.50"/>"#)?;
//! let expr = Expr::parse("xs:decimal(/invoice/@total) > 10")?;
//! let program = Program::compile(&expr, &StaticContext::new())?;
//! let result = program.evaluate(&DynamicContext::new(RoxNode::root(&doc)))?;
//! assert!(result.effective_boolean_value()?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub mod ast;

#[cfg(feature = "stream")]
pub mod stream;

mod node;
mod program;
mod value;

pub use self::ast::{Expr, ParseError, MAX_NESTING_DEPTH};
pub use self::node::{NameRef, NodeKind, QName, XNode, FN_NAMESPACE, XML_NAMESPACE, XS_NAMESPACE};
pub use self::program::{
    CompileError, DynamicContext, FunctionResolver, FunctionSignatures, Program, StaticContext,
    MAX_RANGE_ITEMS,
};
pub use self::value::{AtomicType, AtomicValue, EvalError, Item, Sequence};

#[cfg(feature = "stream")]
pub use self::value::SlotValue;

#[cfg(feature = "roxmltree")]
pub use self::node::RoxNode;
