//! Compiles syntax trees into programs and evaluates them.
//!
//! [`Program::compile`] lowers an [`Expr`] into an owned intermediate representation and rejects
//! every construct outside the supported `XPath` 2.0 subset with a
//! [`CompileError::Unsupported`], so the evaluator never meets a construct it cannot run.
//! [`Program::evaluate`] is the reference semantics of the crate: it follows the `XPath` 2.0
//! rules for the supported subset and reports every dynamic error with its W3C code.

mod compile;
mod context;
mod eval;
mod ir;
mod library;
mod regex;
mod slot;
mod stream;

pub use self::context::{DynamicContext, FunctionResolver, FunctionSignatures, StaticContext};
pub use self::eval::{MAX_CALL_DEPTH, MAX_RANGE_ITEMS};
pub use self::library::{
    FunctionBody, FunctionDefinition, FunctionError, FunctionLibrary, FunctionResult,
    FunctionValue, FunctionVariable, MAX_BODY_DEPTH,
};

use std::collections::BTreeSet;

use thiserror::Error;

use crate::ast::Expr;
use crate::node::{QName, XNode};
use crate::value::{EvalError, Item, Sequence};

pub(crate) use self::ir::Ir;

use self::compile::Compiler;
use self::eval::{Evaluator, Focus};

pub(crate) use self::eval::{extreme_of, is_nan, numeric_value, same_value};
pub(crate) use self::ir::{
    ArithOp, Axis, BuiltIn, CompareOp, FunctionRef, NameTest, NamespaceTest, NodeTest, SetOp, Step,
};
pub(crate) use self::slot::{Applies, Key, KeyError, KeyType, KeyedValue, Scalar, SlotValue};

/// An expression compiled to an owned, shareable program.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    /// The lowered expression.
    ir: Ir,
}

impl Program {
    /// Compiles `ast`, resolving names through `ctx`.
    ///
    /// # Errors
    ///
    /// Fails if a prefix, variable or function is unknown or the expression uses a construct
    /// outside the supported subset.
    pub fn compile(ast: &Expr<'_>, ctx: &StaticContext<'_>) -> Result<Program, CompileError> {
        Ok(Program {
            ir: compile_ir(ast, ctx)?,
        })
    }

    /// Evaluates the program with the context node of `ctx` as the context item.
    ///
    /// # Errors
    ///
    /// Returns the dynamic error with its W3C code, e.g. `FORG0001` for an invalid cast or
    /// `XPDY0002` for a declared variable the context does not bind.
    pub fn evaluate<'a, N>(&self, ctx: &DynamicContext<'a, N>) -> Result<Sequence<N>, EvalError>
    where
        N: XNode<'a>,
    {
        let focus = Focus {
            item: Item::Node(ctx.context_node()),
            position: 1,
            size: 1,
        };

        Evaluator::new(ctx).eval(&self.ir, &focus)
    }

    /// The free variables: the names the program reads and does not bind itself (`for`, `let`,
    /// quantified expressions), including the global variables read by the library functions
    /// the program calls, transitively.
    #[must_use]
    pub fn variables(&self) -> BTreeSet<QName> {
        let mut free = BTreeSet::new();
        self.ir.free_variables(&mut Vec::new(), &mut free);

        free
    }

    /// The global variables the library functions the program calls read, transitively.
    #[must_use]
    pub fn called_globals(&self) -> BTreeSet<QName> {
        let mut found = BTreeSet::new();
        self.ir.called_globals(&mut found);

        found
    }

    /// Whether the value can never be a number: a comparison, a boolean function, a path to
    /// nodes and the like. `1` and `$a` are not.
    #[must_use]
    pub fn is_boolean_valued(&self) -> bool {
        self.ir.is_boolean_valued()
    }
}

/// Error returned by [`Program::compile`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CompileError {
    /// No built-in or host function with this name and arity exists.
    #[error("unknown function {name}#{arity}")]
    UnknownFunction {
        /// Expanded name of the function.
        name: QName,
        /// Number of arguments in the call.
        arity: usize,
    },

    /// A prefix is not bound in the static context.
    #[error("unknown namespace prefix `{prefix}`")]
    UnknownPrefix {
        /// The unbound prefix.
        prefix: String,
    },

    /// A variable is neither declared in the static context nor bound by the expression.
    #[error("undeclared variable ${name}")]
    UndeclaredVariable {
        /// Expanded name of the variable.
        name: QName,
    },

    /// The construct is outside the supported subset. The message names it, for example
    /// `simple map operator`, `string concatenation operator`, `namespace axis`,
    /// `schema-element test` or `cast target type` (a type other than the five atomic ones).
    #[error("unsupported construct: {construct}")]
    Unsupported {
        /// Name of the unsupported construct.
        construct: &'static str,
    },

    /// A regular expression in a literal pattern or flags argument is invalid.
    #[error("invalid regular expression ({code}): {message}")]
    InvalidRegex {
        /// The W3C error code: `FORX0001` for the flags, `FORX0002` for the pattern, `FORX0003`
        /// for a pattern that matches the empty string where the function forbids it.
        code: &'static str,
        /// What is wrong.
        message: String,
    },
}

impl CompileError {
    /// An [`Unsupported`](Self::Unsupported) error for `construct`.
    pub(crate) fn unsupported(construct: &'static str) -> Self {
        Self::Unsupported { construct }
    }
}

/// Lowers `ast` without wrapping it in a [`Program`].
pub(crate) fn compile_ir(ast: &Expr<'_>, ctx: &StaticContext<'_>) -> Result<Ir, CompileError> {
    Compiler::new(ctx).expr(ast)
}
