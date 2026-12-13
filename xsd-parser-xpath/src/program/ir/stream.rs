//! The stream-only helpers of the intermediate representation.

use super::{BuiltIn, FunctionRef, Ir};

impl Ir {
    /// Whether `ir` or any of its operands and predicates calls a host function.
    pub(crate) fn calls_host(&self) -> bool {
        self.any(&|ir| {
            matches!(
                ir,
                Ir::Call {
                    function: FunctionRef::Host(_),
                    ..
                }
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

    /// Whether the expression reads the focus it is evaluated with (the context item, position
    /// or size), not counting the focus the steps of a path and the predicates set up
    /// themselves.
    pub(crate) fn uses_focus(&self) -> bool {
        match self {
            Ir::ContextItem | Ir::Root | Ir::Step { .. } => true,
            Ir::Path { steps } => steps.first().is_some_and(Ir::uses_focus),
            Ir::Filter { base, .. } => base.uses_focus(),
            Ir::Call {
                function: FunctionRef::BuiltIn(function),
                args,
            } if args.is_empty() => matches!(
                function,
                BuiltIn::String
                    | BuiltIn::StringLength
                    | BuiltIn::NormalizeSpace
                    | BuiltIn::Number
                    | BuiltIn::Name
                    | BuiltIn::LocalName
                    | BuiltIn::NamespaceUri
                    | BuiltIn::Root
                    | BuiltIn::Position
                    | BuiltIn::Last
            ),
            other => other.operands().into_iter().any(Ir::uses_focus),
        }
    }

    /// Whether `test` holds for the expression or any expression below it, predicates of steps
    /// and filters included.
    pub(crate) fn any(&self, test: &dyn Fn(&Ir) -> bool) -> bool {
        test(self)
            || self
                .operands()
                .into_iter()
                .chain(self.predicates())
                .any(|ir| ir.any(test))
    }
}
