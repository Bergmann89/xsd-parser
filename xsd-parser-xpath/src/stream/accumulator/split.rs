//! The decomposition of the programs of a rule into accumulators and a rest program.

use std::iter::once;
use std::slice::from_ref;

use crate::node::QName;
use crate::program::{
    Axis, BuiltIn, CompareOp, FunctionRef, Ir, KeyType, NameTest, NamespaceTest, NodeTest, Program,
    SetOp,
};
use crate::value::AtomicValue;

use super::super::projection::{Anchor, NeedStep};
use super::{Accumulator, FoldKind, Key, PerItem, Scope};

/// The programs of one rule decomposed into accumulators and rest programs.
#[derive(Debug, Clone)]
pub(crate) struct RuleSplit {
    /// The split of every test, in order.
    tests: Vec<Split>,
    /// The lets that are evaluated, in order.
    lets: Vec<(QName, Program)>,
}

impl RuleSplit {
    /// Splits the `tests` of a rule with the variables `lets` into accumulators and rest
    /// programs. A let that cannot fail and that no program still reads after the split is not
    /// evaluated, see [`lets`](Self::lets): the accumulators read what it
    /// stands for themselves.
    #[must_use]
    pub(crate) fn new(lets: &[(QName, Program)], tests: &[Program]) -> Self {
        let inlinable: Vec<(QName, Ir)> = lets
            .iter()
            .enumerate()
            .filter(|&(position, (name, value))| {
                let read_later = lets
                    .get(position + 1..)
                    .unwrap_or_default()
                    .iter()
                    .any(|(_, later)| reads_variable(later.ir(), name));
                let named_once = lets.iter().filter(|(other, _)| other == name).count() == 1;

                cannot_fail(value.ir()) && !read_later && named_once
            })
            .map(|(_, (name, value))| (name.clone(), value.ir().clone()))
            .collect();
        let tests: Vec<Split> = tests
            .iter()
            .map(|test| {
                let mut splitter = Splitter {
                    scope: inlinable
                        .iter()
                        .map(|(name, value)| (name.clone(), Binding::Inlined(value.clone())))
                        .collect(),
                    ..Splitter::default()
                };
                let rest = splitter.rest(test.ir(), true);

                Split {
                    rest: Program::from_ir(rest),
                    accumulators: splitter.accumulators,
                }
            })
            .collect();
        let lets = lets
            .iter()
            .filter(|(name, _)| {
                let inlined = inlinable.iter().any(|(inlined, _)| inlined == name);

                !inlined
                    || tests
                        .iter()
                        .any(|test| reads_variable(test.rest.ir(), name))
            })
            .cloned()
            .collect();

        Self { tests, lets }
    }

    /// The split that streams nothing: every test is its own rest program and every let is
    /// evaluated.
    #[must_use]
    pub(crate) fn unsplit(lets: &[(QName, Program)], tests: &[Program]) -> Self {
        let tests = tests
            .iter()
            .map(|test| Split {
                rest: test.clone(),
                accumulators: Vec::new(),
            })
            .collect();

        Self {
            tests,
            lets: lets.to_vec(),
        }
    }

    /// The split of every test, in order.
    #[must_use]
    pub(crate) fn tests(&self) -> &[Split] {
        &self.tests
    }

    /// The lets the rest programs evaluate, in order.
    #[must_use]
    pub(crate) fn lets(&self) -> &[(QName, Program)] {
        &self.lets
    }
}

/// One test split into its accumulators and the program that reads their results.
#[derive(Debug, Clone)]
pub(crate) struct Split {
    /// The test with the streamed parts replaced by slots.
    rest: Program,
    /// The streamed parts, slot `n` of the rest program reads accumulator `n`.
    accumulators: Vec<Accumulator>,
}

impl Split {
    /// The program that remains: slot `n` stands for `accumulators()[n]`.
    #[must_use]
    pub(crate) fn rest(&self) -> &Program {
        &self.rest
    }

    /// The streamed parts of the test.
    #[must_use]
    pub(crate) fn accumulators(&self) -> &[Accumulator] {
        &self.accumulators
    }
}

/// Replaces the streamable subexpressions of one program at the rule focus by slots.
#[derive(Default)]
struct Splitter {
    /// The accumulators found so far, slot `n` reads `accumulators[n]`.
    accumulators: Vec<Accumulator>,
    /// The variables in scope, the innermost last: the lets that cannot fail and the variables
    /// bound around the expression being split.
    scope: Vec<(QName, Binding)>,
}

/// What a variable in scope stands for.
enum Binding {
    /// A let that cannot fail: read through its value wherever it is read at the rule context.
    Inlined(Ir),
    /// A variable of a `for` or quantified expression: one item.
    Item,
    /// A let that is evaluated.
    Value,
}

/// A path split into the parts of an accumulator.
struct Form {
    /// Where the instance lives.
    scope: Scope,
    /// The paths from the scope to the candidates.
    candidates: Vec<Vec<NeedStep>>,
    /// The predicate of the candidate.
    filter: Option<Box<Split>>,
    /// The steps after the candidate, `None` if the candidate itself is the item.
    tail: Option<Ir>,
    /// The predicate as a key comparison.
    key: Option<KeyForm>,
    /// The conjuncts behind the key comparison.
    after: Option<Program>,
}

/// The predicate `K = E` of a candidate that is looked up by `E`.
struct KeyForm {
    /// `K`, atomized.
    path: Ir,
    /// The type of the values of `K`.
    key_type: KeyType,
    /// `E`, evaluated by the rest.
    lookup: Ir,
    /// Whether the comparison is a value comparison.
    value_comparison: bool,
    /// Whether `K` is the left operand.
    key_first: bool,
}

impl Splitter {
    /// The rest of `ir`; `ebv` is true where only the effective boolean value is used.
    fn rest(&mut self, ir: &Ir, ebv: bool) -> Ir {
        if let Ir::Var { name } = ir {
            if let Some(value) = self.let_value(name).cloned() {
                return self.rest(&value, ebv);
            }
        }
        if let Some(slot) = self.accumulator(ir, ebv) {
            return slot;
        }
        match ir {
            Ir::And { operands } => Ir::And {
                operands: self.all(operands, true),
            },
            Ir::Or { operands } => Ir::Or {
                operands: self.all(operands, true),
            },
            Ir::If {
                condition,
                then,
                otherwise,
            } => Ir::If {
                condition: Box::new(self.rest(condition, true)),
                then: Box::new(self.rest(then, ebv)),
                otherwise: Box::new(self.rest(otherwise, ebv)),
            },
            Ir::Sequence { items } => Ir::Sequence {
                items: self.all(items, false),
            },
            Ir::For { var, source, body } => {
                let source = self.rest(source, false);
                self.scope.push((var.clone(), Binding::Item));
                let body = self.rest(body, false);
                self.scope.pop();

                Ir::For {
                    var: var.clone(),
                    source: Box::new(source),
                    body: Box::new(body),
                }
            }
            Ir::Let { var, value, body } if atomic_valued(value) => {
                let value = self.rest(value, false);
                let shadows = !self.is_bound(var);
                if shadows {
                    self.scope.push((var.clone(), Binding::Value));
                }
                let body = self.rest(body, false);
                if shadows {
                    self.scope.pop();
                }

                Ir::Let {
                    var: var.clone(),
                    value: Box::new(value),
                    body: Box::new(body),
                }
            }
            Ir::Quantified {
                every,
                var,
                source,
                test,
            } => {
                let source = self.rest(source, false);
                self.scope.push((var.clone(), Binding::Item));
                let test = self.rest(test, true);
                self.scope.pop();

                Ir::Quantified {
                    every: *every,
                    var: var.clone(),
                    source: Box::new(source),
                    test: Box::new(test),
                }
            }
            Ir::Call {
                function: function @ FunctionRef::BuiltIn(built_in),
                args,
            } => Ir::Call {
                function: function.clone(),
                args: self.all(args, matches!(built_in, BuiltIn::Not | BuiltIn::Boolean)),
            },
            Ir::Call {
                function: function @ FunctionRef::User(user),
                args,
            } if user.is_atomic() => Ir::Call {
                function: function.clone(),
                args: self.all(args, false),
            },
            _ => self.operators(ir),
        }
    }

    /// The rest of an operator whose operands are used as values, anything else is kept.
    fn operators(&mut self, ir: &Ir) -> Ir {
        match ir {
            Ir::Range { from, to } => Ir::Range {
                from: Box::new(self.rest(from, false)),
                to: Box::new(self.rest(to, false)),
            },
            Ir::Arithmetic { head, tail } => Ir::Arithmetic {
                head: Box::new(self.rest(head, false)),
                tail: tail
                    .iter()
                    .map(|(op, operand)| (*op, self.rest(operand, false)))
                    .collect(),
            },
            Ir::Unary { negate, expr } => Ir::Unary {
                negate: *negate,
                expr: Box::new(self.rest(expr, false)),
            },
            Ir::GeneralCompare { op, left, right } => Ir::GeneralCompare {
                op: *op,
                left: Box::new(self.rest(left, false)),
                right: Box::new(self.rest(right, false)),
            },
            Ir::ValueCompare { op, left, right } => Ir::ValueCompare {
                op: *op,
                left: Box::new(self.rest(left, false)),
                right: Box::new(self.rest(right, false)),
            },
            Ir::NodeCompare { op, left, right } => Ir::NodeCompare {
                op: *op,
                left: Box::new(self.rest(left, false)),
                right: Box::new(self.rest(right, false)),
            },
            Ir::Cast {
                expr,
                target,
                optional,
            } => Ir::Cast {
                expr: Box::new(self.rest(expr, false)),
                target: *target,
                optional: *optional,
            },
            Ir::Castable {
                expr,
                target,
                optional,
            } => Ir::Castable {
                expr: Box::new(self.rest(expr, false)),
                target: *target,
                optional: *optional,
            },
            Ir::InstanceOf { expr, target } => Ir::InstanceOf {
                expr: Box::new(self.rest(expr, false)),
                target: target.clone(),
            },
            Ir::Treat { expr, target } => Ir::Treat {
                expr: Box::new(self.rest(expr, false)),
                target: target.clone(),
            },
            Ir::Literal { .. }
            | Ir::Empty
            | Ir::ContextItem
            | Ir::Root
            | Ir::Var { .. }
            | Ir::Slot { .. }
            | Ir::SlotLookup { .. }
            | Ir::Step { .. }
            | Ir::Path { .. }
            | Ir::Filter { .. }
            | Ir::Set { .. }
            | Ir::And { .. }
            | Ir::Or { .. }
            | Ir::If { .. }
            | Ir::Sequence { .. }
            | Ir::For { .. }
            | Ir::Let { .. }
            | Ir::Quantified { .. }
            | Ir::Convert { .. }
            | Ir::Call { .. } => ir.clone(),
        }
    }

    /// The rest of every operand of `irs`.
    fn all(&mut self, irs: &[Ir], ebv: bool) -> Vec<Ir> {
        irs.iter().map(|ir| self.rest(ir, ebv)).collect()
    }

    /// The expression reading the accumulator for `ir` if it is an accumulator form, registering
    /// the accumulator.
    fn accumulator(&mut self, ir: &Ir, ebv: bool) -> Option<Ir> {
        match ir {
            Ir::Call {
                function: FunctionRef::BuiltIn(built_in),
                args,
            } => self.call(*built_in, args),
            Ir::GeneralCompare { op, left, right } => self.compare(*op, left, right),
            Ir::ValueCompare { op, left, right } => self.value_compare(*op, left, right),
            Ir::Quantified {
                every,
                var,
                source,
                test,
            } => self.quantified(*every, var, source, test),
            Ir::Step { .. } | Ir::Path { .. } | Ir::Set { .. } | Ir::Filter { .. } if ebv => {
                self.node_slot(ir)
            }
            _ => None,
        }
    }

    /// The accumulator for an aggregate function of one argument.
    fn call(&mut self, built_in: BuiltIn, args: &[Ir]) -> Option<Ir> {
        let [arg] = args else {
            return None;
        };
        let (fold, negate) = match built_in {
            BuiltIn::Count => (FoldKind::Count, false),
            BuiltIn::Exists | BuiltIn::Boolean => (FoldKind::Exists, false),
            BuiltIn::Empty | BuiltIn::Not => (FoldKind::Exists, true),
            BuiltIn::Sum => (FoldKind::Sum, false),
            BuiltIn::Avg => (FoldKind::Avg, false),
            BuiltIn::Min => (FoldKind::Min, false),
            BuiltIn::Max => (FoldKind::Max, false),
            _ => return None,
        };
        let slot = if matches!(built_in, BuiltIn::Boolean | BuiltIn::Not) {
            self.node_slot(arg)?
        } else {
            self.aggregate(arg, fold)?
        };

        Some(if negate {
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Not),
                args: vec![slot],
            }
        } else {
            slot
        })
    }

    /// The accumulator folding the argument `arg` of an aggregate: a path, the distinct values
    /// of one or a `for` expression.
    fn aggregate(&mut self, arg: &Ir, fold: FoldKind) -> Option<Ir> {
        match arg {
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::DistinctValues),
                args,
            } if !matches!(fold, FoldKind::Exists) => {
                let [inner] = args.as_slice() else {
                    return None;
                };

                self.slot(inner, FoldKind::Distinct(Box::new(fold)))
            }
            Ir::For { var, source, body } if !matches!(fold, FoldKind::Exists) => {
                if !is_bound_body(body, var) {
                    return None;
                }
                let form = self.path_form(source)?;
                let program = if fold.needs_values() {
                    data(body)
                } else {
                    (**body).clone()
                };

                self.register(
                    form,
                    fold,
                    PerItem::For {
                        var: var.clone(),
                        program: Program::from_ir(program),
                    },
                )
            }
            _ => self.slot(arg, fold),
        }
    }

    /// The accumulator folding the path `path`.
    fn slot(&mut self, path: &Ir, fold: FoldKind) -> Option<Ir> {
        let form = self.path_form(path)?;

        self.register(form, fold, PerItem::Items)
    }

    /// The existence accumulator of the path `path` for a boolean value, which is only the
    /// existence of an item if the path yields nodes: the boolean value of atomic values is
    /// not that, or an error.
    fn node_slot(&mut self, path: &Ir) -> Option<Ir> {
        let form = self.path_form(path)?;
        let nodes = match &form.tail {
            None | Some(Ir::Step { .. }) => true,
            Some(Ir::Path { steps }) => steps.iter().all(|ir| matches!(ir, Ir::Step { .. })),
            Some(_) => false,
        };

        nodes.then(|| self.register(form, FoldKind::Exists, PerItem::Items))?
    }

    /// The accumulator for the general comparison of a path with literals.
    fn compare(&mut self, op: CompareOp, left: &Ir, right: &Ir) -> Option<Ir> {
        let (path, literals, literal_left) = match (literal_values(left), literal_values(right)) {
            (None, Some(literals)) => (left, literals, false),
            (Some(literals), None) if literals.len() == 1 => (right, literals, true),
            _ => return None,
        };
        let form = self.path_form(path)?;

        self.register(
            form,
            FoldKind::Any,
            PerItem::Compare {
                op,
                literals,
                literal_left,
            },
        )
    }

    /// A value comparison of a path with a literal: the path becomes a slot of at most one item,
    /// the comparison stays.
    fn value_compare(&mut self, op: CompareOp, left: &Ir, right: &Ir) -> Option<Ir> {
        let single = |ir: &Ir| literal_values(ir).is_some_and(|literals| literals.len() == 1);
        let (path, literal, literal_left) = match (single(left), single(right)) {
            (false, true) => (left, right, false),
            (true, false) => (right, left, true),
            _ => return None,
        };
        let slot = self.slot(path, FoldKind::Single)?;
        let (left, right) = if literal_left {
            (literal.clone(), slot)
        } else {
            (slot, literal.clone())
        };

        Some(Ir::ValueCompare {
            op,
            left: Box::new(left),
            right: Box::new(right),
        })
    }

    /// The accumulator for `some` or `every` over a path with a test on the variable only.
    fn quantified(&mut self, every: bool, var: &QName, source: &Ir, test: &Ir) -> Option<Ir> {
        if !is_bound_body(test, var) {
            return None;
        }
        let form = self.path_form(source)?;

        self.register(
            form,
            if every { FoldKind::All } else { FoldKind::Any },
            PerItem::Quantified {
                every,
                var: var.clone(),
                program: Program::from_ir(test.clone()),
            },
        )
    }

    /// `ir` with a let read at its start replaced by the steps of its value, if it has one.
    fn expand_let(&self, ir: &Ir) -> Option<Ir> {
        let (name, rest) = match ir {
            Ir::Var { name } => (name, [].as_slice()),
            Ir::Path { steps } => match steps.split_first()? {
                (Ir::Var { name }, rest) => (name, rest),
                _ => return None,
            },
            _ => return None,
        };
        let mut steps = match self.let_value(name)? {
            Ir::Path { steps } => steps.clone(),
            value @ Ir::Step { .. } => vec![value.clone()],
            _ => return None,
        };
        steps.extend_from_slice(rest);

        Some(Ir::Path { steps })
    }

    /// The value of the let `name` if it is read as a let at the rule context.
    fn let_value(&self, name: &QName) -> Option<&Ir> {
        match self.binding(name) {
            Some(Binding::Inlined(value)) => Some(value),
            _ => None,
        }
    }

    /// Whether `name` is the variable of a `for` or quantified expression around the expression
    /// being split.
    fn is_bound(&self, name: &QName) -> bool {
        matches!(self.binding(name), Some(Binding::Item))
    }

    fn binding(&self, name: &QName) -> Option<&Binding> {
        self.scope
            .iter()
            .rev()
            .find(|(bound, _)| bound == name)
            .map(|(_, binding)| binding)
    }

    /// Registers the accumulator for `form` and returns the expression that reads it.
    fn register(&mut self, form: Form, fold: FoldKind, per_item: PerItem) -> Option<Ir> {
        let atomize =
            matches!(per_item, PerItem::Items | PerItem::Compare { .. }) && fold.needs_values();
        let value = match (form.tail, atomize) {
            (tail, true) => Some(data(&tail.unwrap_or(Ir::ContextItem))),
            (tail, false) => tail,
        };
        let key = form.key.as_ref().map(|key| Key {
            path: Program::from_ir(data(&key.path)),
            key_type: key.key_type,
            value_comparison: key.value_comparison,
            key_first: key.key_first,
        });
        let accumulator = Accumulator {
            scope: form.scope,
            candidates: form.candidates,
            filter: form.filter,
            value: value.map(Program::from_ir),
            per_item,
            key,
            after: form.after,
            fold,
        };
        if accumulator
            .projections()
            .iter()
            .any(|needs| needs.anchor() != Anchor::Context)
        {
            return None;
        }
        self.accumulators.push(accumulator);
        let index = self.accumulators.len().saturating_sub(1);

        Some(match form.key {
            Some(key) => Ir::SlotLookup {
                index,
                key: Box::new(key.lookup),
            },
            None => Ir::Slot { index },
        })
    }

    /// The accumulator parts of a node-valued path or a union of such paths.
    fn path_form(&self, ir: &Ir) -> Option<Form> {
        let Ir::Set { head, tail } = ir else {
            return self.single_form(ir);
        };
        if !tail.iter().all(|(op, _)| matches!(op, SetOp::Union)) {
            return None;
        }
        let mut forms = once(&**head)
            .chain(tail.iter().map(|(_, operand)| operand))
            .map(|operand| self.single_form(operand));
        let mut union = forms.next()??;
        for form in forms {
            let form = form?;
            if form.scope != union.scope {
                return None;
            }
            union.candidates.extend(form.candidates);
        }
        let plain = union.filter.is_none() && union.tail.is_none() && union.key.is_none();

        plain.then_some(union)
    }

    /// Like [`path_form`](Self::path_form) for one path.
    fn single_form(&self, ir: &Ir) -> Option<Form> {
        let Ir::Filter { base, predicates } = ir else {
            return self.steps_form(ir);
        };
        let [predicate] = predicates.as_slice() else {
            return None;
        };
        let mut form = self.steps_form(base)?;
        if form.tail.is_some() || form.filter.is_some() || form.key.is_some() {
            return None;
        }
        self.attach(&mut form, predicate)?;

        Some(form)
    }

    /// Splits a path into its scope, the steps from the scope to the candidate elements and the
    /// steps after them. `None` unless the path is a forward path of child and descendant
    /// steps with name tests, optionally from the document or a number of ancestors of the
    /// context, and either a plain path ending in an element step and an optional attribute
    /// step and atomic step, or a path with one predicated step and any steps after it.
    fn steps_form(&self, ir: &Ir) -> Option<Form> {
        let expanded = self.expand_let(ir);
        let ir = expanded.as_ref().unwrap_or(ir);
        let mut steps = match ir {
            Ir::Path { steps } => steps.as_slice(),
            Ir::Step { .. } => from_ref(ir),
            _ => return None,
        };
        let scope = if let [Ir::Root, rest @ ..] = steps {
            steps = rest;

            Scope::Document
        } else {
            if let [Ir::ContextItem, rest @ ..] = steps {
                steps = rest;
            }
            let mut up = 0;
            while let [Ir::Step { step }, rest @ ..] = steps {
                if step.axis != Axis::Parent
                    || !matches!(step.test, NodeTest::AnyKind)
                    || !step.predicates.is_empty()
                {
                    break;
                }
                up += 1;
                steps = rest;
            }

            Scope::Context { up }
        };

        let mut candidates = Vec::new();
        let mut predicate = None;
        let mut cut = steps.len();
        for (position, ir) in steps.iter().enumerate() {
            let Ir::Step { step } = ir else {
                cut = position;
                break;
            };
            match (step.axis, &step.test) {
                (Axis::Child, test) if element_test(test).is_some() => {
                    candidates.push(NeedStep::Child(element_test(test)?));
                }
                (Axis::Descendant, test) if element_test(test).is_some() => {
                    candidates.push(NeedStep::Descendants);
                    candidates.push(NeedStep::Child(element_test(test)?));
                }
                (Axis::DescendantOrSelf, NodeTest::AnyKind) if step.predicates.is_empty() => {
                    candidates.push(NeedStep::Descendants);
                }
                _ => {
                    cut = position;
                    break;
                }
            }
            if let [one] = step.predicates.as_slice() {
                predicate = Some(one);
                cut = position + 1;
                break;
            }
            if !step.predicates.is_empty() {
                return None;
            }
        }
        if !matches!(candidates.last(), Some(NeedStep::Child(_))) {
            return None;
        }

        let tail = steps.get(cut..).unwrap_or_default();
        let descends = |ir: &Ir| matches!(ir, Ir::Step { step } if matches!(step.axis, Axis::Descendant | Axis::DescendantOrSelf));
        if predicate.is_some()
            && candidates.contains(&NeedStep::Descendants)
            && tail.iter().any(descends)
        {
            return None;
        }
        let mut form = Form {
            scope,
            candidates: vec![candidates],
            filter: None,
            tail: if tail.is_empty() {
                None
            } else {
                Some(tail_program(tail, predicate.is_some())?)
            },
            key: None,
            after: None,
        };
        if let Some(predicate) = predicate {
            self.attach(&mut form, predicate)?;
        }

        Some(form)
    }

    /// Makes `predicate` the filter or the key of the candidate of `form`. A conjunction with a
    /// key comparison is split around it: the conjuncts before it are the filter, those behind
    /// it are evaluated after the key like the evaluator does, from left to right.
    fn attach(&self, form: &mut Form, predicate: &Ir) -> Option<()> {
        if !predicate.is_boolean_valued() || predicate.uses_position() || predicate.calls_host() {
            return None;
        }
        let operands = match predicate {
            Ir::And { operands } => operands.as_slice(),
            single => from_ref(single),
        };
        let key = operands
            .iter()
            .enumerate()
            .find_map(|(position, operand)| Some((position, self.key_form(operand)?)));
        let (before, after) = match &key {
            Some((position, _)) => {
                let (before, rest) = operands.split_at(*position);

                (before, rest.get(1..).unwrap_or_default())
            }
            None => (operands, [].as_slice()),
        };
        if key
            .as_ref()
            .is_some_and(|(_, key)| key.value_comparison && !after.is_empty())
        {
            return None;
        }

        let mut nested = Splitter::default();
        let mut rest = |parts: &[Ir]| {
            (!parts.is_empty()).then(|| Program::from_ir(nested.rest(&conjunction(parts), true)))
        };
        let (before, after) = (rest(before), rest(after));
        let rests = || before.iter().chain(&after);
        if rests().any(|rest| {
            rest.ir().any(&|ir| matches!(ir, Ir::Var { .. }))
                || rest.ir().calls_global_reader()
                || rest.projection().anchor() != Anchor::Context
        }) || nested
            .accumulators
            .iter()
            .any(|accumulator| accumulator.scope != (Scope::Context { up: 0 }))
        {
            return None;
        }
        if before.is_some() || after.is_some() {
            let literal = || {
                Program::from_ir(Ir::Literal {
                    value: AtomicValue::Boolean(true),
                })
            };
            form.filter = Some(Box::new(Split {
                rest: before.unwrap_or_else(literal),
                accumulators: nested.accumulators,
            }));
        }
        form.after = after;
        form.key = key.map(|(_, key)| key);

        Some(())
    }

    /// The predicate as `K = E` or `K eq E` (either way round) with a path `K` below the
    /// candidate and an expression `E` that is one item known outside the stream.
    fn key_form(&self, predicate: &Ir) -> Option<KeyForm> {
        let (value_comparison, left, right) = match predicate {
            Ir::GeneralCompare {
                op: CompareOp::Eq,
                left,
                right,
            } => (false, left, right),
            Ir::ValueCompare {
                op: CompareOp::Eq,
                left,
                right,
            } => (true, left, right),
            _ => return None,
        };

        [(left, right, true), (right, left, false)]
            .into_iter()
            .find_map(|(key, lookup, key_first)| {
                let key_type = key_type(key)
                    .filter(|&key_type| !value_comparison || key_type == KeyType::Untyped)?;

                self.is_lookup(lookup).then(|| KeyForm {
                    path: (**key).clone(),
                    key_type,
                    lookup: (**lookup).clone(),
                    value_comparison,
                    key_first,
                })
            })
    }

    /// Whether `ir` is exactly one item that depends on bound variables only.
    fn is_lookup(&self, ir: &Ir) -> bool {
        !ir.uses_focus()
            && !ir.calls_host()
            && !ir.calls_global_reader()
            && ir.any(&|ir| matches!(ir, Ir::Var { .. }))
            && !ir.any(&|ir| matches!(ir, Ir::Var { name } if !self.is_bound(name)))
            && self.singleton(ir)
    }

    /// Whether `ir` is statically one item.
    fn singleton(&self, ir: &Ir) -> bool {
        match ir {
            Ir::Var { name } => self.is_bound(name),
            Ir::Literal { .. } => true,
            Ir::Cast { expr, .. } | Ir::Unary { expr, .. } => self.singleton(expr),
            Ir::Arithmetic { head, tail } => {
                self.singleton(head) && tail.iter().all(|(_, operand)| self.singleton(operand))
            }
            Ir::Call {
                function: FunctionRef::BuiltIn(function),
                args,
            } => match function {
                BuiltIn::Number
                | BuiltIn::String
                | BuiltIn::Concat
                | BuiltIn::StringLength
                | BuiltIn::NormalizeSpace
                | BuiltIn::UpperCase
                | BuiltIn::LowerCase
                | BuiltIn::Substring
                | BuiltIn::SubstringBefore
                | BuiltIn::SubstringAfter => !args.is_empty(),
                BuiltIn::Constructor(_)
                | BuiltIn::Abs
                | BuiltIn::Round
                | BuiltIn::Floor
                | BuiltIn::Ceiling => {
                    !args.is_empty() && args.iter().all(|arg| self.singleton(arg))
                }
                _ => false,
            },
            _ => false,
        }
    }
}

/// Whether `body` can run on the candidate: it neither reads a focus nor calls the host and
/// reads no variable but `var`.
fn is_bound_body(body: &Ir, var: &QName) -> bool {
    !body.uses_focus()
        && !body.calls_host()
        && !body.calls_global_reader()
        && !body.any(&|ir| matches!(ir, Ir::Var { name } if name != var))
}

/// Whether `ir` reads the variable `name`, bound or not.
fn reads_variable(ir: &Ir, name: &QName) -> bool {
    ir.any(&|ir| matches!(ir, Ir::Var { name: var } if var == name))
}

/// The non-empty steps after the candidate as one program, `None` if they cannot be evaluated on
/// the candidate. A plain path allows an attribute step and an atomic
/// step, a path with a predicate any steps without predicates; the last one must be all nodes
/// or all atomic values, and a descendant step is only safe if the candidates cannot nest.
fn tail_program(tail: &[Ir], predicated: bool) -> Option<Ir> {
    let (last, init) = tail.split_last()?;
    let is_attribute = |ir: &Ir| matches!(ir, Ir::Step { step } if step.axis == Axis::Attribute);
    let shape = if predicated {
        init.iter().all(is_step) && (is_step(last) || atomic_valued(last))
    } else {
        match tail {
            [one] => is_attribute(one) || atomic_valued(one),
            [first, second] => is_attribute(first) && atomic_valued(second),
            _ => false,
        }
    };
    let steps_only = |ir: &Ir| !matches!(ir, Ir::Step { .. }) || is_step(ir);
    let program = match tail {
        [one] => one.clone(),
        many => Ir::Path {
            steps: many.to_vec(),
        },
    };
    let usable = shape
        && tail.iter().all(steps_only)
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

/// Whether `ir` is a step without predicates.
fn is_step(ir: &Ir) -> bool {
    matches!(ir, Ir::Step { step } if step.predicates.is_empty())
}

/// The type of the keys `ir` evaluates to on a candidate, `None` if it is no key: a path of steps
/// without predicates gives the untyped values of its nodes, a cast or constructor of such a
/// path, or a path ending in one, gives values of its type.
fn key_type(ir: &Ir) -> Option<KeyType> {
    let operand = |ir: &Ir| match ir {
        Ir::ContextItem => true,
        Ir::Path { steps } => steps.iter().all(is_step),
        other => is_step(other),
    };

    match ir {
        Ir::Step { .. } => is_step(ir).then_some(KeyType::Untyped),
        Ir::Path { steps } => {
            let (last, init) = steps.split_last()?;

            init.iter().all(is_step).then(|| key_type(last))?
        }
        Ir::Cast { expr, target, .. } => operand(expr).then(|| KeyType::of(*target)),
        Ir::Call {
            function: FunctionRef::BuiltIn(BuiltIn::Constructor(target)),
            args,
        } => match args.as_slice() {
            [arg] if operand(arg) => Some(KeyType::of(*target)),
            _ => None,
        },
        _ => None,
    }
}

/// The conjunction of `parts`, which are not empty.
fn conjunction(parts: &[Ir]) -> Ir {
    match parts {
        [one] => one.clone(),
        many => Ir::And {
            operands: many.to_vec(),
        },
    }
}

/// Whether `ir` evaluates to atomic values only, whatever the input.
fn atomic_valued(ir: &Ir) -> bool {
    match ir {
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
            then, otherwise, ..
        } => atomic_valued(then) && atomic_valued(otherwise),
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
        | Ir::Filter { .. }
        | Ir::Sequence { .. }
        | Ir::For { .. }
        | Ir::Let { .. }
        | Ir::Set { .. }
        | Ir::Treat { .. } => false,
    }
}

/// `data(ir)`: the atomized items of `ir`.
fn data(ir: &Ir) -> Ir {
    Ir::Call {
        function: FunctionRef::BuiltIn(BuiltIn::Data),
        args: vec![ir.clone()],
    }
}

/// The values of a literal, a negated literal or a sequence of them.
fn literal_values(ir: &Ir) -> Option<Vec<AtomicValue>> {
    match ir {
        Ir::Literal { value } => Some(vec![value.clone()]),
        Ir::Empty => Some(Vec::new()),
        Ir::Unary { negate, expr } => match literal_values(expr)?.as_slice() {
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
                values.extend(literal_values(item)?);
            }

            Some(values)
        }
        _ => None,
    }
}

/// The name test of an element step, `None` for a test that is not about elements.
fn element_test(test: &NodeTest) -> Option<NameTest> {
    match test {
        NodeTest::Name(test) | NodeTest::Element(Some(test)) => Some(test.clone()),
        NodeTest::Element(None) => Some(NameTest {
            namespace: NamespaceTest::Any,
            local: None,
        }),
        NodeTest::AnyKind | NodeTest::Text | NodeTest::Document | NodeTest::Attribute(_) => None,
    }
}

/// Whether `ir` is a path of forward steps without predicates, a literal or a count of one: it
/// cannot raise an error.
fn cannot_fail(ir: &Ir) -> bool {
    let forward = |ir: &Ir| match ir {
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
    };
    let path = |ir: &Ir| match ir {
        Ir::Path { steps } => steps.iter().all(forward),
        other => forward(other),
    };

    match ir {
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
        } => matches!(args.as_slice(), [arg] if path(arg)),
        other => path(other),
    }
}

#[cfg(test)]
mod tests {
    use crate::program::{BuiltIn, FunctionRef, Ir};
    use crate::{Expr, FunctionLibrary, Program, StaticContext};

    use crate::test_support::function;

    use super::super::super::projection::render_steps;
    use super::super::{Accumulator, FoldKind, Scope};
    use super::{RuleSplit, Split};

    #[test]
    fn counts_and_existence_become_accumulators() {
        for (test, accumulators, rest) in [
            ("count(l) = 3", vec!["count(./l)"], "$0 = 3"),
            ("count(//l) = 4", vec!["count(//l)"], "$0 = 4"),
            ("exists(s/l/v)", vec!["exists(./s/l/v)"], "$0"),
            ("empty(l/e)", vec!["exists(./l/e)"], "not($0)"),
            ("not(l/d)", vec!["exists(./l/d)"], "not($0)"),
            (
                "l/c and not(//q)",
                vec!["exists(./l/c)", "exists(//q)"],
                "$0 and not($1)",
            ),
            ("count(../v) = 2", vec!["count(../v)"], "$0 = 2"),
            ("count(.//a) = 3", vec!["count(.//a)"], "$0 = 3"),
            ("count(l/@t) = 3", vec!["count(./l/@t)"], "$0 = 3"),
        ] {
            let expected: (Vec<String>, String) = (
                accumulators.into_iter().map(str::to_owned).collect(),
                rest.to_owned(),
            );
            assert_eq!(render(&split(test)), expected, "{test}");
        }
    }

    #[test]
    fn out_of_scope_forms_stay_in_the_rest() {
        for test in [
            "count(following::x) = 0",
            "count(l[1]/v) = 2",
            "count((l, s)) = 4",
            "string(.) = ''",
            "exists(@x)",
        ] {
            assert!(!streamed(&split(test)), "{test}");
        }
        assert_eq!(
            render(&split("count(l) = last()")),
            (vec!["count(./l)".to_owned()], "$0 = last()".to_owned())
        );
    }

    #[test]
    fn values_filters_keys_and_quantifiers_are_streamed() {
        for test in [
            "sum(l/@t) = 3",
            "max(l/v) > 2",
            "avg(l/v) = 2",
            "count(l[@t = 'x']) = 1",
            "sum(l[@t = 'x']/v) = 2",
            "some $x in l/v satisfies $x = 3",
            "every $x in l/v satisfies $x > 0",
            "l/v = 3",
            "count(.//a | i/a) = 3",
        ] {
            assert!(streamed(&split(test)), "{test}");
        }
    }

    #[test]
    fn values_that_cannot_run_on_the_candidate_stay_in_the_rest() {
        for test in [
            "sum(l[1]/v) = 2",
            "sum(l/v[2]) = 2",
            "sum(l[@t = last()]/v) = 2",
            "every $x in l/v satisfies $x > position()",
        ] {
            assert!(!streamed(&split(test)), "{test}");
        }
    }

    #[test]
    fn a_user_call_without_an_atomic_as_is_not_atomic_valued() {
        let ctx = library();

        // both functions atomize their argument, only `typed` declares an atomic result
        assert!(!streamed(&split_in(
            "let $v := u:untyped(count(l)) return $v = 1",
            &ctx
        )));
        assert!(streamed(&split_in(
            "let $v := u:typed(count(l)) return $v = 1",
            &ctx
        )));
        assert!(streamed(&split_in("u:untyped(count(l)) = 1", &ctx)));
    }

    #[test]
    fn a_let_and_a_for_variable_of_one_name_shadow_each_other() {
        for (test, expected) in [
            ("for $x in (1, 2) return count(l[@t = $x]) = 1", true),
            (
                "for $x in (1, 2) return (let $x := 3 return count(l[@t = $x]) = 1)",
                true,
            ),
            (
                "for $y in (1, 2) return (let $x := 3 return count(l[@t = $x]) = 1)",
                false,
            ),
            (
                "let $x := 3 return (for $x in (1, 2) return count(l[@t = $x]) = 1)",
                true,
            ),
        ] {
            assert_eq!(streamed(&split(test)), expected, "{test}");
        }
    }

    fn streamed(split: &Split) -> bool {
        !split.accumulators().is_empty()
    }

    fn split(test: &str) -> Split {
        split_in(test, &StaticContext::new())
    }

    fn split_in(test: &str, ctx: &StaticContext<'_>) -> Split {
        let program = Program::compile(&Expr::parse(test).unwrap(), ctx).unwrap();

        RuleSplit::new(&[], &[program]).tests()[0].clone()
    }

    /// `u:untyped($n)` and `u:typed($n)`, both `$n + 1`, the second declared `xs:integer`.
    fn library() -> StaticContext<'static> {
        let definition = |name: &str, result: Option<&str>| {
            function("urn:test:u", name, &["n"], result, "$n + 1")
        };
        let ctx = StaticContext::new().namespace("u", "urn:test:u");
        let definitions = vec![
            definition("untyped", None),
            definition("typed", Some("xs:integer")),
        ];
        let library = FunctionLibrary::compile(definitions, &ctx).unwrap();

        ctx.library(library)
    }

    /// The accumulators as `count(./a/b)` and the rest with slots as `$n`.
    fn render(split: &Split) -> (Vec<String>, String) {
        let accumulators = split.accumulators().iter().map(accumulator).collect();

        (accumulators, show(split.rest().ir()))
    }

    fn accumulator(accumulator: &Accumulator) -> String {
        let mut path = match accumulator.scope {
            Scope::Document => String::new(),
            Scope::Context { up: 0 } => ".".to_owned(),
            Scope::Context { up } => vec![".."; up].join("/"),
        };
        render_steps(&mut path, &accumulator.candidates[0]);
        if accumulator.value.is_some() {
            path.push_str("/@t");
        }
        let fold = match &accumulator.fold {
            FoldKind::Count => "count".to_owned(),
            FoldKind::Exists => "exists".to_owned(),
            other => format!("{other:?}").to_lowercase(),
        };

        format!("{fold}({path})")
    }

    fn show(ir: &Ir) -> String {
        match ir {
            Ir::Slot { index } => format!("${index}"),
            Ir::Literal { value } => format!("{value:?}")
                .trim_start_matches("Integer(")
                .trim_end_matches(')')
                .to_owned(),
            Ir::GeneralCompare { left, right, .. } => format!("{} = {}", show(left), show(right)),
            Ir::And { operands } => operands.iter().map(show).collect::<Vec<_>>().join(" and "),
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Not),
                args,
            } => format!("not({})", show(&args[0])),
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Last),
                ..
            } => "last()".to_owned(),
            other => format!("{other:?}"),
        }
    }
}
