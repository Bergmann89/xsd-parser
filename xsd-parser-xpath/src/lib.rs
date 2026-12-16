#![doc = include_str!("../README.md")]

mod ast;

pub mod stream;

mod node;
mod operator;
mod program;
mod value;

pub use self::ast::{Expr, ParseError, MAX_NESTING_DEPTH};
pub use self::node::{NameRef, NodeKind, QName, XNode, FN_NAMESPACE, XML_NAMESPACE, XS_NAMESPACE};
pub use self::program::{
    CompileError, DynamicContext, FunctionBody, FunctionDefinition, FunctionError, FunctionLibrary,
    FunctionResolver, FunctionResult, FunctionSignatures, FunctionValue, FunctionVariable, Program,
    StaticContext, MAX_EVAL_DEPTH, MAX_PROGRAM_DEPTH, MAX_RANGE_ITEMS,
};
pub use self::value::{AtomicType, AtomicValue, EvalError, Item, Nodes, Sequence};

#[cfg(feature = "roxmltree")]
pub use self::node::RoxNode;

#[cfg(test)]
mod test_support;
