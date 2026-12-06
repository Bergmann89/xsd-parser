//! The stream-only helpers of the intermediate representation.

use std::iter::once;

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

    /// Whether the predicate can never be a position, which a predicate with only the step element
    /// as focus item cannot evaluate.
    pub(crate) fn is_boolean_valued(&self) -> bool {
        match self {
            Ir::GeneralCompare { .. }
            | Ir::ValueCompare { .. }
            | Ir::NodeCompare { .. }
            | Ir::And { .. }
            | Ir::Or { .. }
            | Ir::Quantified { .. }
            | Ir::Step { .. }
            | Ir::InstanceOf { .. }
            | Ir::Castable { .. } => true,
            Ir::Call {
                function: FunctionRef::BuiltIn(function),
                ..
            } => matches!(
                function,
                BuiltIn::Not
                    | BuiltIn::Boolean
                    | BuiltIn::Exists
                    | BuiltIn::Empty
                    | BuiltIn::True
                    | BuiltIn::False
                    | BuiltIn::Contains
                    | BuiltIn::StartsWith
                    | BuiltIn::EndsWith
            ),
            Ir::Path { steps } => matches!(steps.last(), Some(Ir::Step { .. })),
            _ => false,
        }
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
        let predicates: &[Ir] = match self {
            Ir::Step { step } => &step.predicates,
            Ir::Filter { predicates, .. } => predicates,
            _ => &[],
        };

        test(self)
            || self
                .operands()
                .into_iter()
                .chain(predicates)
                .any(|ir| ir.any(test))
    }

    /// The direct operands of the expression, without the predicates of steps and filters.
    pub(crate) fn operands(&self) -> Vec<&Ir> {
        match self {
            Ir::Literal { .. }
            | Ir::Empty
            | Ir::ContextItem
            | Ir::Root
            | Ir::Var { .. }
            | Ir::Slot { .. }
            | Ir::Step { .. } => Vec::new(),
            Ir::Path { steps: items }
            | Ir::Sequence { items }
            | Ir::And { operands: items }
            | Ir::Or { operands: items }
            | Ir::Call { args: items, .. } => items.iter().collect(),
            Ir::Filter { base: a, .. }
            | Ir::Unary { expr: a, .. }
            | Ir::Cast { expr: a, .. }
            | Ir::Castable { expr: a, .. }
            | Ir::InstanceOf { expr: a, .. }
            | Ir::Treat { expr: a, .. }
            | Ir::SlotLookup { key: a, .. } => vec![a],
            Ir::Range { from: a, to: b }
            | Ir::GeneralCompare {
                left: a, right: b, ..
            }
            | Ir::ValueCompare {
                left: a, right: b, ..
            }
            | Ir::NodeCompare {
                left: a, right: b, ..
            }
            | Ir::For {
                source: a, body: b, ..
            }
            | Ir::Quantified {
                source: a, test: b, ..
            } => vec![a, b],
            Ir::Arithmetic { head, tail } => once(&**head)
                .chain(tail.iter().map(|(_, operand)| operand))
                .collect(),
            Ir::Set { head, tail } => once(&**head)
                .chain(tail.iter().map(|(_, operand)| operand))
                .collect(),
            Ir::If {
                condition,
                then,
                otherwise,
            } => vec![condition, then, otherwise],
        }
    }
}
