//! Compiles syntax trees into programs.
//!
//! [`Program::compile`] lowers an [`Expr`] into an owned intermediate representation and rejects
//! every construct outside the supported `XPath` 2.0 subset with a
//! [`CompileError::Unsupported`], so the evaluator never meets a construct it cannot run.

mod compile;
mod context;
mod ir;

pub use self::context::{DynamicContext, FunctionResolver, StaticContext};

use thiserror::Error;

use crate::ast::Expr;
use crate::tree::QName;

use self::compile::Compiler;
use self::ir::Ir;

/// An expression compiled to an owned, shareable program.
#[derive(Debug, Clone)]
pub struct Program {
    /// The lowered expression.
    #[expect(dead_code, reason = "read by the evaluator")]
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
        let ir = Compiler::new(ctx).expr(ast)?;

        Ok(Program { ir })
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
    /// `let expression`, `map constructor`, `arrow operator`, `simple map operator`,
    /// `string concatenation operator`, `namespace axis`, `schema-element test`,
    /// `function item` or `cast target type` (a type other than the five atomic ones).
    #[error("unsupported construct: {construct}")]
    Unsupported {
        /// Name of the unsupported construct.
        construct: &'static str,
    },
}
