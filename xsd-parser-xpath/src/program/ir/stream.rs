//! The stream-only helpers of the intermediate representation.

use crate::program::KeyType;
use crate::value::AtomicValue;
use crate::QName;

use super::{Axis, BuiltIn, FunctionRef, Ir, NameTest, NamespaceTest, NodeTest};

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

    /// The conjunction of `parts`, which are not empty.
    pub(crate) fn conjunction(parts: &[Ir]) -> Ir {
        match parts {
            [one] => one.clone(),
            many => Ir::And {
                operands: many.to_vec(),
            },
        }
    }

    /// `data(self)`: the atomized items of `self`.
    pub(crate) fn data(&self) -> Ir {
        Ir::Call {
            function: FunctionRef::BuiltIn(BuiltIn::Data),
            args: vec![self.clone()],
        }
    }

    /// Whether `self` reads the variable `name`, bound or not.
    pub(crate) fn reads_variable(&self, name: &QName) -> bool {
        self.any(&|ir| matches!(ir, Ir::Var { name: var } if var == name))
    }

    /// Whether `self` is a step on the descendant or descendant-or-self axis.
    pub(crate) fn is_descendant_step(&self) -> bool {
        matches!(
            self,
            Ir::Step { step } if matches!(step.axis, Axis::Descendant | Axis::DescendantOrSelf)
        )
    }

    /// Whether `self` is a step on the attribute axis.
    pub(crate) fn is_attribute_step(&self) -> bool {
        matches!(self, Ir::Step { step } if step.axis == Axis::Attribute)
    }

    /// Whether `self` is a step without predicates.
    pub(crate) fn is_step(&self) -> bool {
        matches!(self, Ir::Step { step } if step.predicates.is_empty())
    }

    /// Whether `self` is a path of forward steps without predicates, a literal or a count of one:
    /// it cannot raise an error.
    pub(crate) fn cannot_fail(&self) -> bool {
        match self {
            Ir::Literal { .. } => true,
            Ir::Call {
                function:
                    FunctionRef::BuiltIn(
                        BuiltIn::Count
                        | BuiltIn::Exists
                        | BuiltIn::Empty
                        | BuiltIn::Boolean
                        | BuiltIn::Not,
                    ),
                args,
            } => matches!(args.as_slice(), [arg] if arg.is_forward_path()),
            other => other.is_forward_path(),
        }
    }

    /// The values of a literal, a negated literal or a sequence of them.
    pub(crate) fn literal_values(&self) -> Option<Vec<AtomicValue>> {
        match self {
            Ir::Literal { value } => Some(vec![value.clone()]),
            Ir::Empty => Some(Vec::new()),
            Ir::Unary { negate, expr } => match expr.literal_values()?.as_slice() {
                [value] => Some(vec![if *negate {
                    value.negate().ok()?
                } else {
                    value.plus().ok()?
                }]),
                _ => None,
            },
            Ir::Sequence { items } => {
                let mut values = Vec::new();
                for item in items {
                    values.extend(item.literal_values()?);
                }

                Some(values)
            }
            _ => None,
        }
    }

    /// Whether `self` is a literal, a negated literal or a sequence of them with exactly one
    /// value.
    pub(crate) fn is_single_literal(&self) -> bool {
        self.literal_values()
            .is_some_and(|literals| literals.len() == 1)
    }

    /// The type of the keys `self` evaluates to on a candidate, `None` if it is no key: a path of
    /// steps without predicates gives the untyped values of its nodes, a cast or constructor of
    /// such a path, or a path ending in one, gives values of its type.
    pub(crate) fn key_type(&self) -> Option<KeyType> {
        match self {
            Ir::Step { .. } => self.is_step().then_some(KeyType::Untyped),
            Ir::Path { steps } => {
                let (last, init) = steps.split_last()?;

                init.iter().all(Ir::is_step).then(|| last.key_type())?
            }
            Ir::Cast { expr, target, .. } => expr.is_key_operand().then(|| KeyType::of(*target)),
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Constructor(target)),
                args,
            } => match args.as_slice() {
                [arg] if arg.is_key_operand() => Some(KeyType::of(*target)),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether `self` evaluates to atomic values only, whatever the input.
    pub(crate) fn atomic_valued(&self) -> bool {
        match self {
            Ir::Literal { .. }
            | Ir::Range { .. }
            | Ir::Arithmetic { .. }
            | Ir::Unary { .. }
            | Ir::GeneralCompare { .. }
            | Ir::ValueCompare { .. }
            | Ir::NodeCompare { .. }
            | Ir::And { .. }
            | Ir::Or { .. }
            | Ir::Quantified { .. }
            | Ir::Cast { .. }
            | Ir::Castable { .. }
            | Ir::InstanceOf { .. }
            | Ir::Slot { .. }
            | Ir::SlotLookup { .. } => true,
            Ir::Convert { type_, .. } => type_.is_atomic(),
            Ir::If {
                branches,
                otherwise,
            } => branches.iter().all(|(_, then)| then.atomic_valued()) && otherwise.atomic_valued(),
            Ir::Call { function, .. } => match function {
                FunctionRef::BuiltIn(built_in) => *built_in != BuiltIn::Root,
                FunctionRef::Regex(_) => true,
                FunctionRef::User(user) => user.atomic_result(),
                FunctionRef::Local(_) | FunctionRef::Host(_) => false,
            },
            Ir::Empty
            | Ir::ContextItem
            | Ir::Root
            | Ir::Var { .. }
            | Ir::Step { .. }
            | Ir::Path { .. }
            | Ir::Map { .. }
            | Ir::Filter { .. }
            | Ir::Sequence { .. }
            | Ir::For { .. }
            | Ir::Let { .. }
            | Ir::Set { .. }
            | Ir::Treat { .. } => false,
        }
    }

    /// Whether the expression can run on the candidate: it neither reads a focus nor calls the host
    /// and reads no variable but `var`.
    pub(crate) fn is_bound_to(&self, var: &QName) -> bool {
        !self.uses_focus()
            && !self.calls_host()
            && !self.calls_global_reader()
            && !self.any(&|ir| matches!(ir, Ir::Var { name } if name != var))
    }

    /// The non-empty steps after the candidate as one program, `None` if they cannot be evaluated
    /// on the candidate. A plain path allows an attribute step and an atomic step, a path with a
    /// predicate any steps without predicates; the last one must be all nodes or all atomic
    /// values, and a descendant step is only safe if the candidates cannot nest.
    pub(crate) fn tail_program(tail: &[Ir], predicated: bool) -> Option<Ir> {
        let (last, init) = tail.split_last()?;
        let shape = if predicated {
            init.iter().all(Ir::is_step) && (last.is_step() || last.atomic_valued())
        } else {
            match tail {
                [one] => one.is_attribute_step() || one.atomic_valued(),
                [first, second] => first.is_attribute_step() && second.atomic_valued(),
                _ => false,
            }
        };

        let program = match tail {
            [one] => one.clone(),
            many => Ir::Path {
                steps: many.to_vec(),
            },
        };

        let usable = shape
            && tail
                .iter()
                .all(|ir| !matches!(ir, Ir::Step { .. }) || ir.is_step())
            && !program.any(&|ir| {
                matches!(
                    ir,
                    Ir::Var { .. } | Ir::Root | Ir::Slot { .. } | Ir::SlotLookup { .. }
                )
            })
            && !program.calls_host()
            && !program.calls_global_reader()
            && !program.uses_position();

        usable.then_some(program)
    }

    /// Whether `self` is the context item or a path of steps without predicates.
    fn is_key_operand(&self) -> bool {
        match self {
            Ir::ContextItem => true,
            Ir::Path { steps } => steps.iter().all(Ir::is_step),
            other => other.is_step(),
        }
    }

    /// Whether `self` is a path of forward steps without predicates.
    fn is_forward_path(&self) -> bool {
        match self {
            Ir::Path { steps } => steps.iter().all(Ir::is_forward_step),
            other => other.is_forward_step(),
        }
    }

    /// Whether `self` is the context item or a forward step without predicates.
    fn is_forward_step(&self) -> bool {
        match self {
            Ir::ContextItem => true,
            Ir::Step { step } => {
                step.predicates.is_empty()
                    && matches!(
                        step.axis,
                        Axis::Child
                            | Axis::Descendant
                            | Axis::Attribute
                            | Axis::Self_
                            | Axis::DescendantOrSelf
                    )
            }
            _ => false,
        }
    }
}

impl NodeTest {
    /// The name test of an element step, `None` for a test that is not about elements.
    pub(crate) fn element_name(&self) -> Option<NameTest> {
        match self {
            NodeTest::Name(test) | NodeTest::Element(Some(test)) => Some(test.clone()),
            NodeTest::Element(None) => Some(NameTest {
                namespace: NamespaceTest::Any,
                local: None,
            }),
            NodeTest::AnyKind | NodeTest::Text | NodeTest::Document | NodeTest::Attribute(_) => {
                None
            }
        }
    }
}
