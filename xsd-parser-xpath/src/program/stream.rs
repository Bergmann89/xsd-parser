//! The parts of a program only the streaming analysis uses.

use super::{CompileError, Ir, Program};

impl Program {
    /// Whether the program calls a host function anywhere, predicates included. A host function
    /// receives the context node, so such a program cannot run without its context.
    #[must_use]
    pub(crate) fn calls_host(&self) -> bool {
        self.ir.calls_host()
    }

    /// Wraps an already lowered expression.
    pub(crate) fn from_ir(ir: Ir) -> Program {
        Program { ir }
    }

    /// The lowered expression.
    pub(crate) fn ir(&self) -> &Ir {
        &self.ir
    }
}

impl CompileError {
    /// An [`Unsupported`](Self::Unsupported) error for `construct`.
    pub(crate) fn unsupported(construct: &'static str) -> Self {
        Self::Unsupported { construct }
    }
}
