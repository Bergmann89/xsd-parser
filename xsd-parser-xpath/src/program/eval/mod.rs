//! Tree-walking evaluator for compiled programs.
//!
//! The evaluator is generic over the node type: everything it needs from a tree goes through
//! [`XNode`], and nodes of several trees can live in one sequence as long as their `Ord` keeps
//! the trees apart.

mod axis;
mod convert;
mod functions;
mod ops;
mod regex;
mod stream;
mod temporal;

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::mem::replace;
use std::sync::Arc;

use xsd_parser_types::xml::{BuiltInType, Integer};

use crate::node::{NodeKind, QName, XNode};
use crate::program::{
    context::DynamicContext,
    ir::{ArithOp, Axis, CompareOp, FunctionRef, Ir, NodeCompareOp, SequenceType, SetOp, Step},
    library::FunctionLibrary,
};
use crate::value::{AtomicType, AtomicValue, EvalError, Item, Number, Sequence};

use self::axis::NodeExt;

/// Largest number of items a `to` range may produce. A larger range fails with `XPDY0130`
/// before anything is allocated, so an expression cannot exhaust memory. Fixed, not
/// configurable.
pub const MAX_RANGE_ITEMS: usize = 10_000_000;

/// Deepest nesting of expressions that run inside each other, the program and the bodies of the
/// calls below it counted together: an expression that would exceed it fails with `FOER0000`
/// before the stack of the thread is exhausted. A level costs 4 to 6 KB of stack in a debug
/// build, so the limit stays within the 2 MiB of a spawned thread. A call takes a few levels,
/// whatever the number of variables in its body: a chain of `let`s costs one level. The compile
/// limit [`MAX_PROGRAM_DEPTH`](super::MAX_PROGRAM_DEPTH) applies to each body on its own. A
/// predicate that the streaming evaluation runs as a program of its own starts at level 0 again,
/// so a program close to the limit can fail in one mode and not in another.
pub const MAX_EVAL_DEPTH: usize = 256;

/// The context item with its position and the size of the sequence it came from.
#[derive(Debug)]
pub(crate) struct Focus<TNode> {
    /// The context item.
    pub(crate) item: Item<TNode>,
    /// The 1-based position of the context item.
    pub(crate) position: usize,
    /// The number of items in the sequence the context item came from.
    pub(crate) size: usize,
}

impl<'a, TNode> Focus<TNode>
where
    TNode: XNode<'a>,
{
    /// The root of the tree of the context node, which must be a document node.
    pub(super) fn document_root(&self) -> Result<TNode, EvalError> {
        let Item::Node(node) = &self.item else {
            return Err(EvalError::new(
                "XPTY0020",
                "the context item of `/` must be a node",
            ));
        };

        let top = node.top();
        if top.kind() != NodeKind::Document {
            return Err(EvalError::new(
                "XPDY0050",
                "the root of the context node is not a document node",
            ));
        }

        Ok(top)
    }
}

/// Walks an [`Ir`] against a dynamic context.
pub(super) struct Evaluator<'c, 'a, TNode> {
    /// Host functions and variables supplied for this evaluation.
    ctx: &'c DynamicContext<'a, TNode>,
    /// Variables bound by the enclosing `for`, `let` and quantified expressions, innermost last.
    /// A call frame starts with its parameters only.
    locals: Vec<(QName, Sequence<TNode>)>,
    /// The library of the running call frame, which the calls of a function body refer to.
    library: Option<Arc<FunctionLibrary>>,
    /// The number of `eval` calls that run inside each other.
    depth: usize,
}

impl<'c, 'a, TNode> Evaluator<'c, 'a, TNode>
where
    TNode: XNode<'a>,
{
    pub(super) fn new(ctx: &'c DynamicContext<'a, TNode>) -> Self {
        Self {
            ctx,
            locals: Vec::new(),
            library: None,
            depth: 0,
        }
    }

    /// Evaluates `ir` with the context `focus`. Every recursion runs through here, so this is
    /// where the nesting is counted against [`MAX_EVAL_DEPTH`].
    pub(super) fn eval(
        &mut self,
        ir: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        if self.depth >= MAX_EVAL_DEPTH {
            return Err(EvalError::new(
                "FOER0000",
                format!("evaluation depth exceeds the limit of {MAX_EVAL_DEPTH}"),
            ));
        }

        self.depth += 1;
        let result = self.dispatch(ir, focus);
        self.depth -= 1;

        result
    }

    /// Dispatches on the form of the expression. Every form with more than a call has its own
    /// method, so that the frame of this one, which every level of the nesting pays for, stays
    /// small.
    fn dispatch(&mut self, ir: &Ir, focus: &Focus<TNode>) -> Result<Sequence<TNode>, EvalError> {
        match ir {
            Ir::Literal { value } => Ok(Sequence::from(value.clone())),
            Ir::Empty => Ok(Sequence::new()),
            Ir::ContextItem => Ok(Sequence::from(vec![focus.item.clone()])),
            Ir::Root => focus.document_root().map(Sequence::from),
            Ir::Var { name } => self.variable(name),
            Ir::Step { step } => self.step(step, focus),
            Ir::Path { steps } => self.path(steps, focus),
            Ir::Map { steps } => self.map(steps, focus),
            Ir::Filter { base, predicates } => self.filter(base, predicates, focus),
            Ir::Sequence { items } => self.sequence(items, focus),
            Ir::Range { from, to } => self.range(from, to, focus),
            Ir::Arithmetic { head, tail } => self.arithmetic(head, tail, focus),
            Ir::Unary { negate, expr } => self.unary(*negate, expr, focus),
            Ir::GeneralCompare { op, left, right } => self.general_compare(*op, left, right, focus),
            Ir::ValueCompare { op, left, right } => self.value_compare(*op, left, right, focus),
            Ir::NodeCompare { op, left, right } => self.node_compare(*op, left, right, focus),
            Ir::And { operands } => self.junction(operands, false, focus),
            Ir::Or { operands } => self.junction(operands, true, focus),
            Ir::If {
                branches,
                otherwise,
            } => self.condition(branches, otherwise, focus),
            Ir::For { var, source, body } => self.for_each(var, source, body, focus),
            Ir::Let { var, value, body } => self.let_in(var, value, body, focus),
            Ir::Quantified {
                every,
                var,
                source,
                test,
            } => self.quantified(*every, var, source, test, focus),
            Ir::Set { head, tail } => self.set(head, tail, focus),
            Ir::Cast {
                expr,
                target,
                optional,
            } => self.cast(expr, *target, *optional, focus),
            Ir::Castable {
                expr,
                target,
                optional,
            } => self.castable(expr, *target, *optional, focus),
            Ir::InstanceOf { expr, target } => self.instance_of(expr, target, focus),
            Ir::Treat { expr, target } => self.treat(expr, target, focus),
            Ir::Convert { expr, type_ } => self.convert(expr, type_, focus),
            Ir::Call { function, args } => self.call(function, args, focus),
            Ir::Slot { index } => Self::slot(self.ctx, *index),
            Ir::SlotLookup { index, key } => self.slot_lookup(*index, key, focus),
        }
    }

    fn filter(
        &mut self,
        base: &Ir,
        predicates: &[Ir],
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let mut items = self.eval(base, focus)?.into_items();
        for predicate in predicates {
            items = self.predicate(items, predicate)?;
        }

        Ok(Sequence::from(items))
    }

    fn sequence(
        &mut self,
        parts: &[Ir],
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let mut items = Vec::new();
        for part in parts {
            items.extend(self.eval(part, focus)?.into_items());
        }

        Ok(Sequence::from(items))
    }

    fn general_compare(
        &mut self,
        op: CompareOp,
        left: &Ir,
        right: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let left = self.eval(left, focus)?.into_atomized();
        let right = self.eval(right, focus)?.into_atomized();

        op.general(&left, &right, self.ctx.pass())
            .map(Sequence::from)
    }

    fn condition(
        &mut self,
        branches: &[(Ir, Ir)],
        otherwise: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let mut branch = otherwise;
        for (condition, then) in branches {
            if self.effective_boolean(condition, focus)? {
                branch = then;
                break;
            }
        }

        self.eval(branch, focus)
    }

    fn for_each(
        &mut self,
        var: &QName,
        source: &Ir,
        body: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let mut items = Vec::new();
        for item in self.eval(source, focus)?.into_items() {
            items.extend(self.bound(var, item, body, focus)?.into_items());
        }

        Ok(Sequence::from(items))
    }

    fn castable(
        &mut self,
        expr: &Ir,
        target: AtomicType,
        optional: bool,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let result = match self.eval(expr, focus)?.single_atomic() {
            Ok(Some(value)) => value.cast(target).is_ok(),
            Ok(None) => optional,
            Err(_) => false,
        };

        Ok(Sequence::from(result))
    }

    fn instance_of(
        &mut self,
        expr: &Ir,
        target: &SequenceType,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let value = self.eval(expr, focus)?;

        Ok(Sequence::from(target.matches(&value)))
    }

    fn treat(
        &mut self,
        expr: &Ir,
        target: &SequenceType,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let value = self.eval(expr, focus)?;
        if target.matches(&value) {
            Ok(value)
        } else {
            Err(EvalError::new(
                "XPDY0050",
                "the value does not match the type of `treat as`",
            ))
        }
    }

    fn convert(
        &mut self,
        expr: &Ir,
        type_: &SequenceType,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        type_.convert(self.eval(expr, focus)?)
    }

    /// `or` (`stop_on` true) or `and` (`stop_on` false): stops at the first operand whose
    /// effective boolean value is `stop_on`.
    fn junction(
        &mut self,
        operands: &[Ir],
        stop_on: bool,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        for operand in operands {
            if self.effective_boolean(operand, focus)? == stop_on {
                return Ok(Sequence::from(stop_on));
            }
        }

        Ok(Sequence::from(!stop_on))
    }

    fn unary(
        &mut self,
        negate: bool,
        expr: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let Some(value) = self.atomic(expr, focus)? else {
            return Ok(Sequence::new());
        };

        let result = if negate { value.negate() } else { value.plus() };

        result.map(Sequence::from)
    }

    fn quantified(
        &mut self,
        every: bool,
        var: &QName,
        source: &Ir,
        test: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        for item in self.eval(source, focus)?.into_items() {
            let result = self.bound(var, item, test, focus)?;
            if result.effective_boolean_value()? != every {
                return Ok(Sequence::from(!every));
            }
        }

        Ok(Sequence::from(every))
    }

    fn cast(
        &mut self,
        expr: &Ir,
        target: AtomicType,
        optional: bool,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        match self.atomic(expr, focus)? {
            Some(value) => value.cast(target).map(Sequence::from),
            None if optional => Ok(Sequence::new()),
            None => Err(EvalError::new(
                "XPTY0004",
                "the operand of `cast as` must not be empty",
            )),
        }
    }

    /// The value of a variable: the locals first, then the variables of the dynamic context. A
    /// call frame sees the global variables only.
    fn variable(&self, name: &QName) -> Result<Sequence<TNode>, EvalError> {
        let outer = if self.library.is_none() {
            self.ctx.variable_value(name)
        } else {
            self.ctx.global_value(name)
        };

        self.locals
            .iter()
            .rev()
            .find(|(local, _)| local == name)
            .map(|(_, value)| value)
            .or(outer)
            .cloned()
            .ok_or_else(|| EvalError::new("XPDY0002", format!("no value for variable ${name}")))
    }

    /// Evaluates `body` with `var` bound to `item`.
    fn bound(
        &mut self,
        var: &QName,
        item: Item<TNode>,
        body: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        self.with_local(var, Sequence::from(vec![item]), body, focus)
    }

    /// Evaluates `body` with `var` bound to the whole value of `value`. A chain of `let`s is bound
    /// in a loop and its last body runs on the level of the first `let`, so no variable of the
    /// chain costs a level. The last body goes through `eval` and gets the level back, so the
    /// frames of the recursion stay as small as for any other form.
    fn let_in<'i>(
        &mut self,
        mut var: &'i QName,
        mut value: &'i Ir,
        mut body: &'i Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let outer = self.locals.len();
        let result = loop {
            match self.eval(value, focus) {
                Ok(bound) => self.locals.push((var.clone(), bound)),
                Err(error) => break Err(error),
            }

            match body {
                Ir::Let {
                    var: next_var,
                    value: next_value,
                    body: next_body,
                } => (var, value, body) = (next_var, next_value.as_ref(), next_body.as_ref()),
                last => {
                    self.depth -= 1;
                    let result = self.eval(last, focus);
                    self.depth += 1;

                    break result;
                }
            }
        };
        self.locals.truncate(outer);

        result
    }

    /// Evaluates `body` with `var` bound to `value`.
    fn with_local(
        &mut self,
        var: &QName,
        value: Sequence<TNode>,
        body: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        self.locals.push((var.clone(), value));
        let result = self.eval(body, focus);
        self.locals.pop();

        result
    }

    fn atomic(&mut self, ir: &Ir, focus: &Focus<TNode>) -> Result<Option<AtomicValue>, EvalError> {
        self.eval(ir, focus)?.single_atomic()
    }

    fn effective_boolean(&mut self, ir: &Ir, focus: &Focus<TNode>) -> Result<bool, EvalError> {
        self.eval(ir, focus)?.effective_boolean_value()
    }

    /// Evaluates an axis step on the context node, which has to be a node: the nodes on the axis that
    /// pass the node test and the predicates, in document order.
    fn step(&mut self, step: &Step, focus: &Focus<TNode>) -> Result<Sequence<TNode>, EvalError> {
        let Item::Node(node) = &focus.item else {
            return Err(EvalError::new(
                "XPTY0020",
                "the context item of an axis step must be a node",
            ));
        };

        let principal = if step.axis == Axis::Attribute {
            NodeKind::Attribute
        } else {
            NodeKind::Element
        };

        let mut items = step.axis_items(principal, *node);
        for predicate in &step.predicates {
            items = self.predicate(items, predicate)?;
        }

        let mut nodes: Vec<TNode> = items
            .into_iter()
            .filter_map(|item| match item {
                Item::Node(node) => Some(node),
                Item::Atomic(_) => None,
            })
            .collect();
        nodes.sort();

        Ok(Sequence::from(nodes))
    }

    fn path(&mut self, steps: &[Ir], focus: &Focus<TNode>) -> Result<Sequence<TNode>, EvalError> {
        let Some((first, rest)) = steps.split_first() else {
            return Ok(Sequence::new());
        };

        let mut current = self.eval(first, focus)?;
        for step in rest {
            current = self.path_step(current, step)?;
        }

        Ok(current)
    }

    /// Evaluates `step` once per node of `left`.
    fn path_step(
        &mut self,
        left: Sequence<TNode>,
        step: &Ir,
    ) -> Result<Sequence<TNode>, EvalError> {
        if left
            .items()
            .iter()
            .any(|item| matches!(item, Item::Atomic(_)))
        {
            return Err(EvalError::new(
                "XPTY0019",
                "every step of a path except the last must return nodes",
            ));
        }

        let items = self.map_step(left, step)?.into_items();

        if items.iter().all(|item| matches!(item, Item::Atomic(_))) {
            return Ok(Sequence::from(items));
        }

        if items.iter().any(|item| matches!(item, Item::Atomic(_))) {
            return Err(EvalError::new(
                "XPTY0018",
                "the last step of a path must not mix nodes and atomic values",
            ));
        }

        let mut nodes: Vec<TNode> = Sequence::from(items).nodes().collect();
        nodes.sort();
        nodes.dedup();

        Ok(Sequence::from(nodes))
    }

    fn map(&mut self, steps: &[Ir], focus: &Focus<TNode>) -> Result<Sequence<TNode>, EvalError> {
        let Some((first, rest)) = steps.split_first() else {
            return Ok(Sequence::new());
        };

        let mut current = self.eval(first, focus)?;
        for step in rest {
            current = self.map_step(current, step)?;
        }

        Ok(current)
    }

    /// Evaluates `step` once per item of `left`, the item being the context item, and
    /// concatenates the results.
    fn map_step(&mut self, left: Sequence<TNode>, step: &Ir) -> Result<Sequence<TNode>, EvalError> {
        let items = left.into_items();
        let size = items.len();
        let mut result = Vec::new();
        for (index, item) in items.into_iter().enumerate() {
            let inner = Focus {
                item,
                position: index + 1,
                size,
            };

            result.extend(self.eval(step, &inner)?.into_items());
        }

        Ok(Sequence::from(result))
    }

    /// Applies one predicate to `items`. A numeric result selects the item at that position, any
    /// other result its effective boolean value.
    fn predicate(
        &mut self,
        items: Vec<Item<TNode>>,
        predicate: &Ir,
    ) -> Result<Vec<Item<TNode>>, EvalError> {
        if let Some(kept) = self.attribute_equals(&items, predicate)? {
            return Ok(kept);
        }

        let size = items.len();
        let mut kept = Vec::new();
        for (index, item) in items.into_iter().enumerate() {
            let position = index + 1;
            let inner = Focus {
                item: item.clone(),
                position,
                size,
            };

            let result = self.eval(predicate, &inner)?;
            let keep = match result.items() {
                [Item::Atomic(value)] if value.is_numeric() => {
                    i64::try_from(position).is_ok_and(|position| {
                        value.numeric_cmp(&AtomicValue::from(position)) == Some(Ordering::Equal)
                    })
                }
                _ => result.effective_boolean_value()?,
            };

            if keep {
                kept.push(item);
            }
        }

        Ok(kept)
    }

    /// Filters `items` by `@name = X` without building a sequence per item, or returns `None`
    /// when the predicate has another shape or the generic loop has to run to give the same
    /// errors. For strings and untyped values the general comparison is byte equality of the
    /// strings, which is what the filter checks.
    fn attribute_equals(
        &mut self,
        items: &[Item<TNode>],
        predicate: &Ir,
    ) -> Result<Option<Vec<Item<TNode>>>, EvalError> {
        let Ir::GeneralCompare {
            op: CompareOp::Eq,
            left,
            right,
        } = predicate
        else {
            return Ok(None);
        };

        let (Ir::Step { step }, Ir::Var { .. } | Ir::Literal { .. }) = (&**left, &**right) else {
            return Ok(None);
        };

        if step.axis != Axis::Attribute || !step.predicates.is_empty() {
            return Ok(None);
        }

        let Some(first) = items.first() else {
            return Ok(None);
        };

        if items.iter().any(|item| matches!(item, Item::Atomic(_))) {
            return Ok(None);
        }

        let focus = Focus {
            item: first.clone(),
            position: 1,
            size: items.len(),
        };

        let values = self.eval(right, &focus)?.into_atomized();
        if !values.iter().all(|value| value.text().is_some()) {
            return Ok(None);
        }

        let kept = items
            .iter()
            .filter(|item| match item {
                Item::Node(node) => node.attributes().any(|attribute| {
                    step.test.matches(NodeKind::Attribute, attribute)
                        && values
                            .iter()
                            .filter_map(AtomicValue::text)
                            .any(|value| value == attribute.value())
                }),
                Item::Atomic(_) => false,
            })
            .cloned()
            .collect();

        Ok(Some(kept))
    }

    fn range(
        &mut self,
        from: &Ir,
        to: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let (Some(from), Some(to)) = (self.integer(from, focus)?, self.integer(to, focus)?) else {
            return Ok(Sequence::new());
        };

        if from > to {
            return Ok(Sequence::new());
        }

        let one = Integer::from(1);
        let count = &(&to - &from) + &one;
        let Some(count) = count
            .to_i64()
            .and_then(|count| usize::try_from(count).ok())
            .filter(|&count| count <= MAX_RANGE_ITEMS)
        else {
            return Err(EvalError::new(
                "XPDY0130",
                format!("a range of {count} items exceeds the limit of {MAX_RANGE_ITEMS}"),
            ));
        };

        let mut next = from;

        Ok((0..count)
            .map(|_| {
                let item = AtomicValue::from(next.clone());
                next = &next + &one;

                Item::Atomic(item)
            })
            .collect())
    }

    fn integer(&mut self, ir: &Ir, focus: &Focus<TNode>) -> Result<Option<Integer>, EvalError> {
        let value = match self.atomic(ir, focus)? {
            None => return Ok(None),
            Some(value @ AtomicValue::Untyped(_)) => {
                value.cast(AtomicType::BuiltIn(BuiltInType::Integer))?
            }
            Some(value) => value,
        };

        match value.number() {
            Some(Number::Integer(value)) => Ok(Some(value.clone())),
            Some(Number::Decimal(_) | Number::Float(_) | Number::Double(_)) | None => Err(
                EvalError::new("XPTY0004", "the operands of `to` must be integers"),
            ),
        }
    }

    fn arithmetic(
        &mut self,
        head: &Ir,
        tail: &[(ArithOp, Ir)],
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let mut accumulated = self.atomic(head, focus)?;
        for (op, operand) in tail {
            let right = self.atomic(operand, focus)?;
            accumulated = match (accumulated, right) {
                (Some(left), Some(right)) => Some(op.apply(&left, &right, self.ctx.pass())?),
                _ => None,
            };
        }

        Ok(accumulated.map(Sequence::from).unwrap_or_default())
    }

    fn value_compare(
        &mut self,
        op: CompareOp,
        left: &Ir,
        right: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let (Some(left), Some(right)) = (self.atomic(left, focus)?, self.atomic(right, focus)?)
        else {
            return Ok(Sequence::new());
        };

        op.value(&left, &right, self.ctx.pass()).map(Sequence::from)
    }

    fn node_compare(
        &mut self,
        op: NodeCompareOp,
        left: &Ir,
        right: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let (Some(left), Some(right)) = (self.node(left, focus)?, self.node(right, focus)?) else {
            return Ok(Sequence::new());
        };

        Ok(Sequence::from(match op {
            NodeCompareOp::Is => left == right,
            NodeCompareOp::Precedes => left < right,
            NodeCompareOp::Follows => left > right,
        }))
    }

    fn node(&mut self, ir: &Ir, focus: &Focus<TNode>) -> Result<Option<TNode>, EvalError> {
        match self.eval(ir, focus)?.items() {
            [] => Ok(None),
            [Item::Node(node)] => Ok(Some(*node)),
            _ => Err(EvalError::new(
                "XPTY0004",
                "a node comparison needs a single node on each side",
            )),
        }
    }

    /// Evaluates a chain of `union`, `intersect` and `except`. The operands have to be nodes, the
    /// result is in document order without duplicates.
    fn set(
        &mut self,
        head: &Ir,
        tail: &[(SetOp, Ir)],
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let mut nodes = self.node_set(head, focus)?;
        for (op, operand) in tail {
            let right = self.node_set(operand, focus)?;
            nodes = match op {
                SetOp::Union => nodes.into_iter().chain(right).collect(),
                SetOp::Intersect => {
                    let right: BTreeSet<_> = right.into_iter().collect();

                    nodes
                        .into_iter()
                        .filter(|node| right.contains(node))
                        .collect()
                }
                SetOp::Except => {
                    let right: BTreeSet<_> = right.into_iter().collect();

                    nodes
                        .into_iter()
                        .filter(|node| !right.contains(node))
                        .collect()
                }
            };

            nodes.sort();
            nodes.dedup();
        }

        Ok(Sequence::from(nodes))
    }

    fn node_set(&mut self, ir: &Ir, focus: &Focus<TNode>) -> Result<Vec<TNode>, EvalError> {
        self.eval(ir, focus)?
            .into_items()
            .into_iter()
            .map(|item| match item {
                Item::Node(node) => Ok(node),
                Item::Atomic(_) => Err(EvalError::new(
                    "XPTY0004",
                    "the operands of a set operator must be nodes",
                )),
            })
            .collect()
    }

    /// Evaluates the arguments of a call, then calls the built-in, user or host function.
    fn call(
        &mut self,
        function: &FunctionRef,
        args: &[Ir],
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let mut values = Vec::with_capacity(args.len());
        for arg in args {
            values.push(self.eval(arg, focus)?);
        }

        match function {
            FunctionRef::BuiltIn(function) => function.call(&values, focus, self.ctx.pass()),
            FunctionRef::Host(name) => {
                let resolver = self.ctx.function_resolver().ok_or_else(|| {
                    EvalError::new("XPST0017", format!("no function resolver for {name}"))
                })?;

                resolver.call(name, &values, self.ctx)
            }
            FunctionRef::Regex(call) => call.call(&values),
            FunctionRef::User(user) => self.frame(&user.library, user.index, values, focus),
            FunctionRef::Local(index) => {
                let library = self.library.clone().ok_or_else(|| {
                    EvalError::new("XPST0017", "a function body call outside of a call frame")
                })?;

                self.frame(&library, *index, values, focus)
            }
        }
    }

    /// Runs the function `index` of `library` in a frame of its own: the arguments, converted to
    /// the parameter types, are its only variables.
    fn frame(
        &mut self,
        library: &Arc<FunctionLibrary>,
        index: usize,
        values: Vec<Sequence<TNode>>,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let function = library.function(index).ok_or_else(|| {
            EvalError::new("XPST0017", format!("no function {index} in the library"))
        })?;

        let mut locals = Vec::with_capacity(values.len());
        for (param, value) in function.params.iter().zip(values) {
            let value = match &param.type_ {
                Some(type_) => type_.convert(value)?,
                None => value,
            };

            locals.push((param.name.clone(), value));
        }

        let caller = replace(&mut self.locals, locals);
        let caller_library = self.library.replace(Arc::clone(library));
        let result = self.eval(&function.body, focus);
        self.library = caller_library;
        self.locals = caller;

        result
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use roxmltree::Document;

    use crate::node::{QName, XNode};
    use crate::program::ir::{Axis, CompareOp, Ir, NameTest, NamespaceTest, NodeTest, Step};
    use crate::value::{AtomicValue, Item, Sequence};
    use crate::{DynamicContext, EvalError, RoxNode};

    use super::Evaluator;

    #[test]
    fn attribute_equals_takes_the_fast_path_for_its_shape_only() -> Result<(), Box<dyn Error>> {
        let doc = Document::parse(r#"<r><e v="x"/><e v="y"/></r>"#)?;
        let root = RoxNode::root(&doc);
        let ctx = DynamicContext::new(root).variable(
            QName::local("v"),
            Sequence::from(AtomicValue::from("x".to_owned())),
        );
        let items: Vec<_> = root
            .children()
            .flat_map(XNode::children)
            .map(Item::Node)
            .collect();
        let var = Ir::Var {
            name: QName::local("v"),
        };
        let path = Ir::Path {
            steps: vec![Ir::ContextItem, attribute()],
        };
        let atomic = [Item::Atomic(AtomicValue::from(1))];
        let ne = compare(CompareOp::Ne, attribute(), string());

        assert_eq!(taken(&ctx, &items, &equals(string()))?, Some(1));
        assert_eq!(taken(&ctx, &items, &equals(var))?, Some(1));
        assert_eq!(
            taken(&ctx, &items, &equals(literal(AtomicValue::from(1))))?,
            None
        );
        assert_eq!(taken(&ctx, &items, &ne)?, None);
        assert_eq!(
            taken(&ctx, &items, &compare(CompareOp::Eq, path, string()))?,
            None
        );
        assert_eq!(taken(&ctx, &atomic, &equals(string()))?, None);

        Ok(())
    }

    fn string() -> Ir {
        literal(AtomicValue::from("x".to_owned()))
    }

    fn equals(right: Ir) -> Ir {
        compare(CompareOp::Eq, attribute(), right)
    }

    fn attribute() -> Ir {
        Ir::Step {
            step: Step {
                axis: Axis::Attribute,
                test: NodeTest::Name(NameTest {
                    namespace: NamespaceTest::NoNamespace,
                    local: Some("v".into()),
                }),
                predicates: vec![],
            },
        }
    }

    fn literal(value: AtomicValue) -> Ir {
        Ir::Literal { value }
    }

    fn compare(op: CompareOp, left: Ir, right: Ir) -> Ir {
        Ir::GeneralCompare {
            op,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    /// The number of items `attribute_equals` keeps, `None` when it declines.
    fn taken<'a, 'i: 'a>(
        ctx: &DynamicContext<'a, RoxNode<'a, 'i>>,
        items: &[Item<RoxNode<'a, 'i>>],
        predicate: &Ir,
    ) -> Result<Option<usize>, EvalError> {
        let kept = Evaluator::new(ctx).attribute_equals(items, predicate)?;

        Ok(kept.map(|kept| kept.len()))
    }
}
