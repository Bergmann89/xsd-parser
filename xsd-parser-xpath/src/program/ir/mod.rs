//! The owned intermediate representation the compiler lowers the syntax tree into.

mod builtin;
mod stream;

use std::collections::BTreeSet;
use std::iter::once;
use std::sync::Arc;

use crate::node::{NameRef, QName};
use crate::program::{library::FunctionLibrary, regex::RegexCall};
use crate::value::{AtomicType, AtomicValue};

pub(crate) use self::builtin::BuiltIn;

/// A compiled expression the evaluator walks.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Ir {
    /// A literal atomic value.
    Literal {
        /// The value the literal evaluates to.
        value: AtomicValue,
    },
    /// The empty sequence `()`.
    Empty,
    /// The context item `.`.
    ContextItem,
    /// `/`: the root of the context node's tree (must be a document node).
    Root,
    /// A reference to a variable bound by the expression or the dynamic context.
    Var {
        /// Expanded name of the variable.
        name: QName,
    },
    /// A single axis step.
    Step {
        /// The step to evaluate against the context node.
        step: Step,
    },
    /// `E1/E2/...`: evaluates each step once per node of the previous one. Chains are flat
    /// vectors so their length costs no stack.
    Path {
        /// The steps in evaluation order.
        steps: Vec<Ir>,
    },
    /// `E1 ! E2 ! ...`: evaluates each operand but the first once per item of the previous
    /// result, with that item as focus, and concatenates the results in order, without sorting
    /// or removing duplicates. Chains are flat vectors so their length costs no stack.
    Map {
        /// The operands in evaluation order; the first one runs with the focus of the map.
        steps: Vec<Ir>,
    },
    /// Primary expression with predicates.
    Filter {
        /// The expression whose items are filtered.
        base: Box<Ir>,
        /// The predicates applied in order.
        predicates: Vec<Ir>,
    },
    /// The comma operator: the concatenation of its operands.
    Sequence {
        /// The operands in order.
        items: Vec<Ir>,
    },
    /// `from to to`: the integers between both bounds.
    Range {
        /// The lower bound.
        from: Box<Ir>,
        /// The upper bound.
        to: Box<Ir>,
    },
    /// A left-associative chain `head op1 e1 op2 e2 ...`.
    Arithmetic {
        /// The first operand.
        head: Box<Ir>,
        /// The operators with their right operands.
        tail: Vec<(ArithOp, Ir)>,
    },
    /// Unary plus or minus.
    Unary {
        /// `true` for `-`, `false` for `+`.
        negate: bool,
        /// The operand.
        expr: Box<Ir>,
    },
    /// A general comparison (`=`, `!=`, `<`, ...) with existential semantics.
    GeneralCompare {
        /// The comparison operator.
        op: CompareOp,
        /// The left operand.
        left: Box<Ir>,
        /// The right operand.
        right: Box<Ir>,
    },
    /// A value comparison (`eq`, `ne`, `lt`, ...) of two single items.
    ValueCompare {
        /// The comparison operator.
        op: CompareOp,
        /// The left operand.
        left: Box<Ir>,
        /// The right operand.
        right: Box<Ir>,
    },
    /// A node comparison (`is`, `<<`, `>>`).
    NodeCompare {
        /// The comparison operator.
        op: NodeCompareOp,
        /// The left operand.
        left: Box<Ir>,
        /// The right operand.
        right: Box<Ir>,
    },
    /// `and`, short-circuiting.
    And {
        /// The operands in order.
        operands: Vec<Ir>,
    },
    /// `or`, short-circuiting.
    Or {
        /// The operands in order.
        operands: Vec<Ir>,
    },
    /// `if (condition) then ... else ...`, and a `choose`: the first branch whose condition holds
    /// is taken. Chains are flat vectors so their length costs no stack.
    If {
        /// The conditions, taken as effective boolean value, with the branch taken when one holds.
        branches: Vec<(Ir, Ir)>,
        /// The branch taken if no condition holds.
        otherwise: Box<Ir>,
    },
    /// `for $var in source return body`.
    For {
        /// The bound variable.
        var: QName,
        /// The sequence the variable iterates over.
        source: Box<Ir>,
        /// The expression evaluated once per item.
        body: Box<Ir>,
    },
    /// `let $var := value return body`.
    Let {
        /// The bound variable.
        var: QName,
        /// The expression whose whole value the variable is bound to.
        value: Box<Ir>,
        /// The expression evaluated with the variable bound.
        body: Box<Ir>,
    },
    /// `some` or `every` quantified expression.
    Quantified {
        /// `true` for `every`, `false` for `some`.
        every: bool,
        /// The bound variable.
        var: QName,
        /// The sequence the variable iterates over.
        source: Box<Ir>,
        /// The condition tested per item.
        test: Box<Ir>,
    },
    /// A left-associative chain `head op1 e1 op2 e2 ...` of node set operators.
    Set {
        /// The first operand.
        head: Box<Ir>,
        /// The operators with their right operands.
        tail: Vec<(SetOp, Ir)>,
    },
    /// `expr cast as target`.
    Cast {
        /// The operand.
        expr: Box<Ir>,
        /// The atomic type to cast to.
        target: AtomicType,
        /// Whether the empty sequence is allowed (`?` after the type).
        optional: bool,
    },
    /// `expr castable as target`.
    Castable {
        /// The operand.
        expr: Box<Ir>,
        /// The atomic type to test.
        target: AtomicType,
        /// Whether the empty sequence is allowed (`?` after the type).
        optional: bool,
    },
    /// `expr instance of target`.
    InstanceOf {
        /// The operand.
        expr: Box<Ir>,
        /// The sequence type to match.
        target: SequenceType,
    },
    /// `expr treat as target`.
    Treat {
        /// The operand.
        expr: Box<Ir>,
        /// The sequence type the value must match.
        target: SequenceType,
    },
    /// Converts the value of `expr` to `type_` by the function conversion rules of `XPath`, the
    /// way a user function converts its arguments and its result.
    Convert {
        /// The converted expression.
        expr: Box<Ir>,
        /// The type the value is converted to and has to match.
        type_: SequenceType,
    },
    /// The result of accumulator `index`, read from the dynamic context.
    Slot {
        /// The position of the value in [`DynamicContext::slots`](crate::DynamicContext::slots).
        index: usize,
    },
    /// The result of accumulator `index` for the key `key`: the keyed accumulator folded
    /// the candidates by their keys, the key is evaluated by the evaluator.
    SlotLookup {
        /// The position of the value in [`DynamicContext::slots`](crate::DynamicContext::slots).
        index: usize,
        /// The key to look up, atomized.
        key: Box<Ir>,
    },
    /// A function call.
    Call {
        /// The function to call.
        function: FunctionRef,
        /// The argument expressions.
        args: Vec<Ir>,
    },
}

impl Ir {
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
            Ir::Call {
                function: FunctionRef::User(user),
                ..
            } => user.returns_boolean(),
            Ir::Path { steps } => matches!(steps.last(), Some(Ir::Step { .. })),
            _ => false,
        }
    }

    /// The text of a string literal.
    pub(crate) fn string_literal(&self) -> Option<&str> {
        match self {
            Ir::Literal {
                value: AtomicValue::String(text),
            } => Some(text),
            _ => None,
        }
    }

    /// The direct operands of the expression, without the predicates of steps and filters.
    pub(crate) fn operands(&self) -> Vec<&Ir> {
        match self {
            Ir::Literal { .. }
            | Ir::Empty
            | Ir::ContextItem
            | Ir::Root
            | Ir::Var { .. }
            | Ir::Step { .. } => Vec::new(),
            Ir::Slot { .. } => Vec::new(),
            Ir::Path { steps: items }
            | Ir::Map { steps: items }
            | Ir::Sequence { items }
            | Ir::And { operands: items }
            | Ir::Or { operands: items }
            | Ir::Call { args: items, .. } => items.iter().collect(),
            Ir::Filter { base: a, .. }
            | Ir::Unary { expr: a, .. }
            | Ir::Cast { expr: a, .. }
            | Ir::Convert { expr: a, .. }
            | Ir::Castable { expr: a, .. }
            | Ir::InstanceOf { expr: a, .. }
            | Ir::Treat { expr: a, .. } => vec![a],
            Ir::SlotLookup { key: a, .. } => vec![a],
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
            | Ir::Let {
                value: a, body: b, ..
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
                branches,
                otherwise,
            } => branches
                .iter()
                .flat_map(|(condition, then)| [condition, then])
                .chain(once(&**otherwise))
                .collect(),
        }
    }

    /// The number of levels of the deepest path from this expression to a leaf, this one
    /// included. Walks with a stack of its own, so a deep expression cannot exhaust the thread's.
    pub(crate) fn depth(&self) -> usize {
        let mut deepest = 0;
        let mut pending = vec![(self, 1)];
        while let Some((ir, level)) = pending.pop() {
            deepest = deepest.max(level);
            pending.extend(
                ir.operands()
                    .into_iter()
                    .chain(ir.predicates())
                    .map(|child| (child, level + 1)),
            );
        }

        deepest
    }

    /// The predicates of a step or filter, none for any other expression.
    pub(crate) fn predicates(&self) -> &[Ir] {
        match self {
            Ir::Step { step } => &step.predicates,
            Ir::Filter { predicates, .. } => predicates,
            _ => &[],
        }
    }

    /// Adds the variables the expression reads and does not bind itself to `free`; `bound` are
    /// the ones the enclosing `for`, `let` and quantified expressions bind.
    pub(crate) fn free_variables(&self, bound: &mut Vec<QName>, free: &mut BTreeSet<QName>) {
        match self {
            Ir::Var { name } => {
                if !bound.contains(name) {
                    free.insert(name.clone());
                }
            }

            Ir::For {
                var,
                source,
                body: scope,
            }
            | Ir::Let {
                var,
                value: source,
                body: scope,
            }
            | Ir::Quantified {
                var,
                source,
                test: scope,
                ..
            } => {
                source.free_variables(bound, free);
                bound.push(var.clone());
                scope.free_variables(bound, free);
                bound.pop();
            }
            other => {
                for ir in other.operands().into_iter().chain(other.predicates()) {
                    ir.free_variables(bound, free);
                }

                if let Ir::Call {
                    function: FunctionRef::User(user),
                    ..
                } = other
                {
                    free.extend(user.globals().iter().cloned());
                }
            }
        }
    }

    /// Adds the global variables the library functions called by the expression read to
    /// `found`: unlike the variables the expression reads itself, no enclosing binding hides
    /// them from the function.
    pub(crate) fn called_globals(&self, found: &mut BTreeSet<QName>) {
        if let Ir::Call {
            function: FunctionRef::User(user),
            ..
        } = self
        {
            found.extend(user.globals().iter().cloned());
        }

        for ir in self.operands().into_iter().chain(self.predicates()) {
            ir.called_globals(found);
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

    /// Whether the expression reads the focus it is evaluated with (the context item, position
    /// or size), not counting the focus the steps of a path and the predicates set up
    /// themselves.
    pub(crate) fn uses_focus(&self) -> bool {
        match self {
            Ir::ContextItem | Ir::Root | Ir::Step { .. } => true,
            Ir::Path { steps } | Ir::Map { steps } => steps.first().is_some_and(Ir::uses_focus),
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
}

/// An axis step: axis, node test and predicates.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Step {
    /// The axis to walk.
    pub(crate) axis: Axis,
    /// The test a node on the axis has to pass.
    pub(crate) test: NodeTest,
    /// The predicates applied to the selected nodes in order.
    pub(crate) predicates: Vec<Ir>,
}

/// A supported navigation axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Axis {
    /// `child::`
    Child,
    /// `descendant::`
    Descendant,
    /// `attribute::`
    Attribute,
    /// `self::`
    Self_,
    /// `descendant-or-self::`
    DescendantOrSelf,
    /// `following-sibling::`
    FollowingSibling,
    /// `following::`
    Following,
    /// `parent::`
    Parent,
    /// `ancestor::`
    Ancestor,
    /// `preceding-sibling::`
    PrecedingSibling,
    /// `preceding::`
    Preceding,
    /// `ancestor-or-self::`
    AncestorOrSelf,
}

/// The test a node on an axis has to pass.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum NodeTest {
    /// Name test against the axis' principal node kind.
    Name(NameTest),
    /// `node()`: any node.
    AnyKind,
    /// `text()`: text nodes.
    Text,
    /// `document-node()`: the document node.
    Document,
    /// `element()`, optionally restricted by a name test.
    Element(Option<NameTest>),
    /// `attribute()`, optionally restricted by a name test.
    Attribute(Option<NameTest>),
}

/// A name test split into its namespace and local name part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NameTest {
    /// The namespace the node has to be in.
    pub(crate) namespace: NamespaceTest,
    /// `None` matches any local name.
    pub(crate) local: Option<String>,
}

impl NameTest {
    /// Whether the test selects one expanded name.
    pub(crate) fn is_exact(&self) -> bool {
        self.local.is_some() && !matches!(self.namespace, NamespaceTest::Any)
    }

    /// Whether the expanded name `name` passes the test.
    pub(crate) fn matches_name(&self, name: NameRef<'_>) -> bool {
        self.local
            .as_deref()
            .is_none_or(|local| local == name.local)
            && match &self.namespace {
                NamespaceTest::Any => true,
                NamespaceTest::NoNamespace => name.namespace.is_none(),
                NamespaceTest::Uri(uri) => name.namespace == Some(uri.as_str()),
            }
    }
}

/// The namespace condition of a name test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NamespaceTest {
    /// Matches any namespace, also none.
    Any,
    /// Matches only names without a namespace.
    NoNamespace,
    /// Matches only names in this namespace.
    Uri(String),
}

/// An additive or multiplicative operator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ArithOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `div`
    Div,
    /// `idiv`
    IDiv,
    /// `mod`
    Mod,
}

/// A comparison operator shared by value and general comparisons.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum CompareOp {
    /// `eq` or `=`
    Eq,
    /// `ne` or `!=`
    Ne,
    /// `lt` or `<`
    Lt,
    /// `le` or `<=`
    Le,
    /// `gt` or `>`
    Gt,
    /// `ge` or `>=`
    Ge,
}

/// A node comparison operator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum NodeCompareOp {
    /// `is`: both operands are the same node.
    Is,
    /// `<<`: the left node precedes the right one in document order.
    Precedes,
    /// `>>`: the left node follows the right one in document order.
    Follows,
}

/// A node set operator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum SetOp {
    /// `union` or `|`
    Union,
    /// `intersect`
    Intersect,
    /// `except`
    Except,
}

/// The sequence type of `instance of` and `treat as`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SequenceType {
    /// `empty-sequence()`
    Empty,
    /// An item type with an occurrence indicator.
    Items {
        /// The test every item has to pass.
        test: ItemTest,
        /// How many items are allowed.
        occurrence: Occurrence,
    },
}

impl SequenceType {
    /// Whether the type allows atomic items only, so a value of it is atomized.
    pub(crate) fn is_atomic(&self) -> bool {
        matches!(
            self,
            Self::Items {
                test: ItemTest::Atomic(_) | ItemTest::AnyAtomic,
                ..
            }
        )
    }
}

/// The item type of a sequence type.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ItemTest {
    /// `item()`: any item.
    AnyItem,
    /// `xs:anyAtomicType`: any atomic value.
    AnyAtomic,
    /// A specific atomic type.
    Atomic(AtomicType),
    /// A node passing the test.
    Node(NodeTest),
}

/// The occurrence indicator of a sequence type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Occurrence {
    /// Exactly one item.
    One,
    /// `?`: zero or one item.
    Optional,
    /// `*`: any number of items.
    ZeroOrMore,
    /// `+`: at least one item.
    OneOrMore,
}

/// The target of a function call.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FunctionRef {
    /// A function of the built-in library.
    BuiltIn(BuiltIn),
    /// One of the regular expression functions.
    Regex(RegexCall),
    /// A function of the library of the static context, called from a program.
    User(UserRef),
    /// A function of the library of the running call frame, called from a function body.
    Local(usize),
    /// A function the host resolves at evaluation time.
    Host(QName),
}

/// A function of a [`FunctionLibrary`]. The reference owns the library, so every fragment of a
/// program stays self-contained.
#[derive(Debug, Clone)]
pub(crate) struct UserRef {
    /// The library the function lives in.
    pub(crate) library: Arc<FunctionLibrary>,
    /// The position of the function in the library.
    pub(crate) index: usize,
}

impl PartialEq for UserRef {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.library, &other.library) && self.index == other.index
    }
}

impl UserRef {
    /// Whether the function atomizes every argument, so a call streams like a built-in.
    pub(crate) fn is_atomic(&self) -> bool {
        self.library.is_atomic(self.index)
    }

    /// Whether the function declares an atomic result type.
    pub(crate) fn atomic_result(&self) -> bool {
        self.library
            .result(self.index)
            .is_some_and(SequenceType::is_atomic)
    }

    /// Whether the function declares the result type `xs:boolean`.
    pub(crate) fn returns_boolean(&self) -> bool {
        matches!(
            self.library.result(self.index),
            Some(SequenceType::Items {
                test: ItemTest::Atomic(AtomicType::Boolean),
                ..
            })
        )
    }

    /// The global variables the function reads, the functions it calls included.
    pub(crate) fn globals(&self) -> &BTreeSet<QName> {
        self.library.globals(self.index)
    }

    /// Whether the function or a function it calls calls a host function.
    pub(crate) fn calls_host(&self) -> bool {
        self.library.calls_host(self.index)
    }
}
