//! The stream-only helpers of the intermediate representation.

use super::{BuiltIn, FunctionRef, Ir};

impl Ir {
    /// Whether `ir` or any of its operands and predicates calls a host function.
    pub(crate) fn calls_host(&self) -> bool {
        self.any(&|ir| match ir {
            Ir::Call {
                function: FunctionRef::Host(_),
                ..
            } => true,
            Ir::Call {
                function: FunctionRef::User(user),
                ..
            } => user.calls_host(),
            _ => false,
        })
    }

    /// Whether `ir` or any of its operands and predicates calls a library function that reads a
    /// global variable: the program needs the globals of the dynamic context it runs in.
    pub(crate) fn calls_global_reader(&self) -> bool {
        self.any(&|ir| {
            matches!(
                ir,
                Ir::Call {
                    function: FunctionRef::User(user),
                    ..
                } if !user.globals().is_empty()
            )
        })
    }

    /// Whether `position()` or `last()` is called with the focus of the expression itself, not
    /// inside the predicates of a nested step.
    pub(crate) fn uses_position(&self) -> bool {
        let position = matches!(
            self,
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Position | BuiltIn::Last),
                ..
            }
        );

        position || self.operands().into_iter().any(Ir::uses_position)
    }
}
