//! `XPath` parser, compiler and reference evaluator for `xsd-parser`.

pub mod ast;

mod tree;

pub use self::ast::{Expr, ParseError, MAX_NESTING_DEPTH};
pub use self::tree::{
    BuildError, Document, DocumentBuilder, Node, NodeId, NodeKind, QName, FN_NAMESPACE,
    XML_NAMESPACE, XS_NAMESPACE,
};
