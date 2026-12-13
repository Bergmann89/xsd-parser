//! Tree-walking evaluator for compiled programs.
//!
//! The evaluator is generic over the node type: everything it needs from a tree goes through
//! [`XNode`], and nodes of several trees can live in one sequence as long as their `Ord` keeps
//! the trees apart.

mod axis;
mod functions;
mod ops;
mod regex;

#[cfg(feature = "stream")]
mod stream;

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::node::{NodeKind, QName, XNode};
use crate::program::context::DynamicContext;
use crate::program::ir::{ArithOp, Axis, CompareOp, FunctionRef, Ir, NodeCompareOp, SetOp, Step};
use crate::value::{AtomicType, AtomicValue, EvalError, Item, Sequence};

use self::axis::NodeExt;
use self::ops::text;

#[cfg(feature = "stream")]
pub(crate) use self::functions::{extreme_of, is_nan, numeric_value, same_value};

/// Largest number of items a `to` range may produce. A larger range fails with `XPDY0130`
/// before anything is allocated, so an expression cannot exhaust memory. Fixed, not
/// configurable.
pub const MAX_RANGE_ITEMS: usize = 10_000_000;

/// The context item with its position and the size of the sequence it came from.
#[derive(Debug)]
pub(crate) struct Focus<N> {
    /// The context item.
    pub(crate) item: Item<N>,
    /// The 1-based position of the context item.
    pub(crate) position: usize,
    /// The number of items in the sequence the context item came from.
    pub(crate) size: usize,
}

impl<'a, N> Focus<N>
where
    N: XNode<'a>,
{
    /// The root of the tree of the context node, which must be a document node.
    pub(super) fn document_root(&self) -> Result<N, EvalError> {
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
pub(super) struct Evaluator<'c, 'a, N> {
    /// Host functions and variables supplied for this evaluation.
    ctx: &'c DynamicContext<'a, N>,
    /// Variables bound by the enclosing `for` and quantified expressions, innermost last.
    locals: Vec<(QName, Sequence<N>)>,
}

impl<'c, 'a, N> Evaluator<'c, 'a, N>
where
    N: XNode<'a>,
{
    pub(super) fn new(ctx: &'c DynamicContext<'a, N>) -> Self {
        Self {
            ctx,
            locals: Vec::new(),
        }
    }

    pub(super) fn eval(&mut self, ir: &Ir, focus: &Focus<N>) -> Result<Sequence<N>, EvalError> {
        match ir {
            Ir::Literal { value } => Ok(Sequence::from(value.clone())),
            Ir::Empty => Ok(Sequence::new()),
            Ir::ContextItem => Ok(Sequence::from(vec![focus.item.clone()])),
            Ir::Root => focus.document_root().map(Sequence::from),
            Ir::Var { name } => self.variable(name),
            Ir::Step { step } => self.step(step, focus),
            Ir::Path { steps } => self.path(steps, focus),
            Ir::Filter { base, predicates } => {
                let mut items = self.eval(base, focus)?.into_items();
                for predicate in predicates {
                    items = self.predicate(items, predicate)?;
                }

                Ok(Sequence::from(items))
            }
            Ir::Sequence { items: parts } => {
                let mut items = Vec::new();
                for part in parts {
                    items.extend(self.eval(part, focus)?.into_items());
                }

                Ok(Sequence::from(items))
            }
            Ir::Range { from, to } => self.range(from, to, focus),
            Ir::Arithmetic { head, tail } => self.arithmetic(head, tail, focus),
            Ir::Unary { negate, expr } => self.unary(*negate, expr, focus),
            Ir::GeneralCompare { op, left, right } => {
                let left = self.eval(left, focus)?.into_atomized();
                let right = self.eval(right, focus)?.into_atomized();

                op.general(&left, &right).map(Sequence::from)
            }
            Ir::ValueCompare { op, left, right } => self.value_compare(*op, left, right, focus),
            Ir::NodeCompare { op, left, right } => self.node_compare(*op, left, right, focus),
            Ir::And { operands } => self.junction(operands, false, focus),
            Ir::Or { operands } => self.junction(operands, true, focus),
            Ir::If {
                condition,
                then,
                otherwise,
            } => {
                let branch = if self.ebv(condition, focus)? {
                    then
                } else {
                    otherwise
                };

                self.eval(branch, focus)
            }
            Ir::For { var, source, body } => {
                let mut items = Vec::new();
                for item in self.eval(source, focus)?.into_items() {
                    items.extend(self.bound(var, item, body, focus)?.into_items());
                }

                Ok(Sequence::from(items))
            }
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
            } => {
                let result = match self.eval(expr, focus)?.single_atomic() {
                    Ok(Some(value)) => value.cast(*target).is_ok(),
                    Ok(None) => *optional,
                    Err(_) => false,
                };

                Ok(Sequence::from(result))
            }
            Ir::InstanceOf { expr, target } => {
                let value = self.eval(expr, focus)?;

                Ok(Sequence::from(target.matches(&value)))
            }
            Ir::Treat { expr, target } => {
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
            Ir::Call { function, args } => self.call(function, args, focus),
            #[cfg(feature = "stream")]
            Ir::Slot { index } => Self::slot(self.ctx, *index),
            #[cfg(feature = "stream")]
            Ir::SlotLookup { index, key } => self.slot_lookup(*index, key, focus),
        }
    }

    /// `or` (`stop_on` true) or `and` (`stop_on` false): stops at the first operand whose
    /// effective boolean value is `stop_on`.
    fn junction(
        &mut self,
        operands: &[Ir],
        stop_on: bool,
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        for operand in operands {
            if self.ebv(operand, focus)? == stop_on {
                return Ok(Sequence::from(stop_on));
            }
        }

        Ok(Sequence::from(!stop_on))
    }

    fn unary(
        &mut self,
        negate: bool,
        expr: &Ir,
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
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
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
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
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        match self.atomic(expr, focus)? {
            Some(value) => value.cast(target).map(Sequence::from),
            None if optional => Ok(Sequence::new()),
            None => Err(EvalError::new(
                "XPTY0004",
                "the operand of `cast as` must not be empty",
            )),
        }
    }

    fn variable(&self, name: &QName) -> Result<Sequence<N>, EvalError> {
        self.locals
            .iter()
            .rev()
            .find(|(local, _)| local == name)
            .map(|(_, value)| value)
            .or_else(|| self.ctx.variable_value(name))
            .cloned()
            .ok_or_else(|| EvalError::new("XPDY0002", format!("no value for variable ${name}")))
    }

    /// Evaluates `body` with `var` bound to `item`.
    fn bound(
        &mut self,
        var: &QName,
        item: Item<N>,
        body: &Ir,
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        self.with_local(var, Sequence::from(vec![item]), body, focus)
    }

    /// Evaluates `body` with `var` bound to the whole value of `value`.
    fn let_in(
        &mut self,
        var: &QName,
        value: &Ir,
        body: &Ir,
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        let value = self.eval(value, focus)?;

        self.with_local(var, value, body, focus)
    }

    /// Evaluates `body` with `var` bound to `value`.
    fn with_local(
        &mut self,
        var: &QName,
        value: Sequence<N>,
        body: &Ir,
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        self.locals.push((var.clone(), value));
        let result = self.eval(body, focus);
        self.locals.pop();

        result
    }

    fn atomic(&mut self, ir: &Ir, focus: &Focus<N>) -> Result<Option<AtomicValue>, EvalError> {
        self.eval(ir, focus)?.single_atomic()
    }

    fn ebv(&mut self, ir: &Ir, focus: &Focus<N>) -> Result<bool, EvalError> {
        self.eval(ir, focus)?.effective_boolean_value()
    }

    fn step(&mut self, step: &Step, focus: &Focus<N>) -> Result<Sequence<N>, EvalError> {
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
        let mut items = axis_items(step, principal, *node);
        for predicate in &step.predicates {
            items = self.predicate(items, predicate)?;
        }
        let mut nodes: Vec<N> = items
            .into_iter()
            .filter_map(|item| match item {
                Item::Node(node) => Some(node),
                Item::Atomic(_) => None,
            })
            .collect();
        nodes.sort();

        Ok(Sequence::from(nodes))
    }

    fn path(&mut self, steps: &[Ir], focus: &Focus<N>) -> Result<Sequence<N>, EvalError> {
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
    fn path_step(&mut self, left: Sequence<N>, step: &Ir) -> Result<Sequence<N>, EvalError> {
        let mut nodes = Vec::new();
        for item in left.into_items() {
            match item {
                Item::Node(node) => nodes.push(node),
                Item::Atomic(_) => {
                    return Err(EvalError::new(
                        "XPTY0019",
                        "every step of a path except the last must return nodes",
                    ))
                }
            }
        }

        let size = nodes.len();
        let mut items = Vec::new();
        for (index, node) in nodes.into_iter().enumerate() {
            let inner = Focus {
                item: Item::Node(node),
                position: index + 1,
                size,
            };
            items.extend(self.eval(step, &inner)?.into_items());
        }

        if items.iter().all(|item| matches!(item, Item::Atomic(_))) {
            return Ok(Sequence::from(items));
        }
        if items.iter().any(|item| matches!(item, Item::Atomic(_))) {
            return Err(EvalError::new(
                "XPTY0018",
                "the last step of a path must not mix nodes and atomic values",
            ));
        }
        let mut nodes: Vec<N> = Sequence::from(items).nodes().collect();
        nodes.sort();
        nodes.dedup();

        Ok(Sequence::from(nodes))
    }

    fn predicate(
        &mut self,
        items: Vec<Item<N>>,
        predicate: &Ir,
    ) -> Result<Vec<Item<N>>, EvalError> {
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
                        value.numeric_cmp(&AtomicValue::Integer(position)) == Some(Ordering::Equal)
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
        items: &[Item<N>],
        predicate: &Ir,
    ) -> Result<Option<Vec<Item<N>>>, EvalError> {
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
        if !values.iter().all(|value| text(value).is_some()) {
            return Ok(None);
        }
        let kept = items
            .iter()
            .filter(|item| match item {
                Item::Node(node) => node.attributes().any(|attribute| {
                    step.test.matches(NodeKind::Attribute, attribute)
                        && values
                            .iter()
                            .filter_map(text)
                            .any(|value| value == attribute.value())
                }),
                Item::Atomic(_) => false,
            })
            .cloned()
            .collect();

        Ok(Some(kept))
    }

    fn range(&mut self, from: &Ir, to: &Ir, focus: &Focus<N>) -> Result<Sequence<N>, EvalError> {
        let (Some(from), Some(to)) = (self.integer(from, focus)?, self.integer(to, focus)?) else {
            return Ok(Sequence::new());
        };
        if from > to {
            return Ok(Sequence::new());
        }
        let count = i128::from(to) - i128::from(from) + 1;
        if usize::try_from(count).map_or(true, |count| count > MAX_RANGE_ITEMS) {
            return Err(EvalError::new(
                "XPDY0130",
                format!("a range of {count} items exceeds the limit of {MAX_RANGE_ITEMS}"),
            ));
        }

        Ok((from..=to)
            .map(|value| Item::Atomic(AtomicValue::Integer(value)))
            .collect())
    }

    fn integer(&mut self, ir: &Ir, focus: &Focus<N>) -> Result<Option<i64>, EvalError> {
        let value = match self.atomic(ir, focus)? {
            None => return Ok(None),
            Some(value @ AtomicValue::UntypedAtomic(_)) => value.cast(AtomicType::Integer)?,
            Some(value) => value,
        };

        match value {
            AtomicValue::Integer(value) => Ok(Some(value)),
            _ => Err(EvalError::new(
                "XPTY0004",
                "the operands of `to` must be integers",
            )),
        }
    }

    fn arithmetic(
        &mut self,
        head: &Ir,
        tail: &[(ArithOp, Ir)],
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        let mut acc = self.atomic(head, focus)?;
        for (op, operand) in tail {
            let right = self.atomic(operand, focus)?;
            acc = match (acc, right) {
                (Some(left), Some(right)) => Some(op.apply(&left, &right)?),
                _ => None,
            };
        }

        Ok(acc.map(Sequence::from).unwrap_or_default())
    }

    fn value_compare(
        &mut self,
        op: CompareOp,
        left: &Ir,
        right: &Ir,
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        let (Some(left), Some(right)) = (self.atomic(left, focus)?, self.atomic(right, focus)?)
        else {
            return Ok(Sequence::new());
        };

        op.value(&left, &right).map(Sequence::from)
    }

    fn node_compare(
        &mut self,
        op: NodeCompareOp,
        left: &Ir,
        right: &Ir,
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        let (Some(left), Some(right)) = (self.node(left, focus)?, self.node(right, focus)?) else {
            return Ok(Sequence::new());
        };

        Ok(Sequence::from(match op {
            NodeCompareOp::Is => left == right,
            NodeCompareOp::Precedes => left < right,
            NodeCompareOp::Follows => left > right,
        }))
    }

    fn node(&mut self, ir: &Ir, focus: &Focus<N>) -> Result<Option<N>, EvalError> {
        match self.eval(ir, focus)?.items() {
            [] => Ok(None),
            [Item::Node(node)] => Ok(Some(*node)),
            _ => Err(EvalError::new(
                "XPTY0004",
                "a node comparison needs a single node on each side",
            )),
        }
    }

    fn set(
        &mut self,
        head: &Ir,
        tail: &[(SetOp, Ir)],
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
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

    fn node_set(&mut self, ir: &Ir, focus: &Focus<N>) -> Result<Vec<N>, EvalError> {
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

    fn call(
        &mut self,
        function: &FunctionRef,
        args: &[Ir],
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        let mut values = Vec::with_capacity(args.len());
        for arg in args {
            values.push(self.eval(arg, focus)?);
        }

        match function {
            FunctionRef::BuiltIn(function) => function.call(&values, focus),
            FunctionRef::Host(name) => {
                let resolver = self.ctx.function_resolver().ok_or_else(|| {
                    EvalError::new("XPST0017", format!("no function resolver for {name}"))
                })?;

                resolver.call(name, &values, self.ctx)
            }
            FunctionRef::Regex(call) => call.call(&values),
        }
    }
}

/// The nodes on the axis of `node` that pass the test of `step`, in axis order. Child and attribute
/// nodes are tested while they are iterated.
fn axis_items<'a, N>(step: &Step, principal: NodeKind, node: N) -> Vec<Item<N>>
where
    N: XNode<'a>,
{
    let test = |node: &N| step.test.matches(principal, *node);
    match step.axis {
        Axis::Child => node.children().filter(test).map(Item::Node).collect(),
        Axis::Attribute => node.attributes().filter(test).map(Item::Node).collect(),
        axis => axis
            .nodes(node)
            .into_iter()
            .filter(test)
            .map(Item::Node)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::node::{QName, XNode};
    use crate::program::ir::{Axis, CompareOp, Ir, NameTest, NamespaceTest, NodeTest, Step};
    use crate::value::{AtomicValue, Item, Sequence};
    use crate::{DynamicContext, RoxNode};

    use super::Evaluator;

    #[test]
    fn attribute_equals_takes_the_fast_path_for_its_shape_only() {
        let doc = roxmltree::Document::parse(r#"<r><e v="x"/><e v="y"/></r>"#).unwrap();
        let root = RoxNode::root(&doc);
        let ctx = DynamicContext::new(root).variable(
            QName::local("v"),
            Sequence::from(AtomicValue::String("x".into())),
        );
        let items: Vec<_> = root
            .children()
            .flat_map(XNode::children)
            .map(Item::Node)
            .collect();
        let var = Ir::Var {
            name: QName::local("v"),
        };
        let string = || literal(AtomicValue::String("x".into()));
        let path = Ir::Path {
            steps: vec![Ir::ContextItem, attribute()],
        };
        let atomic = [Item::Atomic(AtomicValue::Integer(1))];
        let eq = |right| compare(CompareOp::Eq, attribute(), right);

        assert_eq!(taken(&ctx, &items, &eq(string())), Some(1));
        assert_eq!(taken(&ctx, &items, &eq(var)), Some(1));
        assert_eq!(
            taken(&ctx, &items, &eq(literal(AtomicValue::Integer(1)))),
            None
        );
        let ne = compare(CompareOp::Ne, attribute(), string());
        assert_eq!(taken(&ctx, &items, &ne), None);
        assert_eq!(
            taken(&ctx, &items, &compare(CompareOp::Eq, path, string())),
            None
        );
        assert_eq!(taken(&ctx, &atomic, &eq(string())), None);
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
    ) -> Option<usize> {
        let kept = Evaluator::new(ctx)
            .attribute_equals(items, predicate)
            .unwrap();

        kept.map(|kept| kept.len())
    }
}
