//! Lowers the syntax tree into the owned intermediate representation.
//!
//! The compiler resolves prefixes, variables and functions through a [`StaticContext`] and
//! rejects every construct outside the supported `XPath` 2.0 subset with a
//! [`CompileError::Unsupported`], so the evaluator never meets a construct it cannot run.

use crate::ast::{
    AdditiveExpr, AdditiveExprOp, AndExpr, AttribNameOrWildcard, AxisStep, AxisStepOp, CastExpr,
    CastableExpr, ComparisonExpr, ComparisonExprOp, EQName, ElementNameOrWildcard, Expr,
    ExprSingle, FunctionCall, InstanceOfExpr, IntersectExceptExpr, IntersectExceptExprOp, ItemType,
    KindTest, Literal, MultiplicativeExpr, MultiplicativeExprOp, NameTest as AstNameTest,
    NodeTest as AstNodeTest, NumericLiteral, OccurrenceIndicator, OrExpr, PathExpr, PostfixExpr,
    PrimaryExpr, Quantifier, RangeExpr, RelativePathExpr, RelativePathExprOp,
    SequenceType as AstSequenceType, SimpleMapExpr, SingleType, StepExpr, TreatExpr, UnaryExpr,
    UnaryExprOp, UnionExpr, Wildcard,
};
use crate::node::{QName, FN_NAMESPACE, XS_NAMESPACE};
use crate::value::{AtomicType, AtomicValue};

use super::ir::{
    ArithOp, Axis, BuiltIn, CompareOp, FunctionRef, Ir, ItemTest, NameTest, NamespaceTest,
    NodeCompareOp, NodeTest, Occurrence, SequenceType, SetOp, Step, UserRef,
};
use super::regex::{RegexCall, RegexFunction};
use super::{CompileError, StaticContext};

/// Deepest nesting of a compiled expression or function body, counted in the levels of the
/// intermediate representation the evaluator recurses through: every nested expression, every
/// binding of a `for`, `let`, `some` or `every` clause and every variable and body of a function
/// is a level, and so is an operator around its operands. A deeper program is an error instead
/// of a stack overflow, and the compiler stops at the first binding, variable or body below the
/// limit, however they are nested in each other. The operands of `or`, `,`, `+`, a path, a
/// predicate list and the `when` branches of a function are flat and cost no level beyond the
/// operator. Fixed, not configurable.
pub const MAX_PROGRAM_DEPTH: usize = 128;

/// Lowers a syntax tree into [`Ir`], resolving names against a static context.
pub(super) struct Compiler<'c> {
    /// Namespace prefixes, variables and host functions the expression may refer to.
    ctx: &'c StaticContext<'c>,
    /// Variables bound by the enclosing `for`, `let` and quantified expressions, innermost last.
    scope: Vec<QName>,
    /// The levels of bindings, function variables and function bodies around the expression being
    /// lowered, at most [`MAX_PROGRAM_DEPTH`].
    levels: usize,
    /// The name and arity of the functions of the library whose bodies are compiled, called as
    /// [`FunctionRef::Local`]. Empty outside of a function body.
    functions: &'c [(QName, usize)],
}

impl<'c> Compiler<'c> {
    pub(super) fn new(ctx: &'c StaticContext<'c>) -> Self {
        Self::for_body(ctx, &[])
    }

    /// A compiler for the bodies of the library functions `functions`, which they may call.
    pub(super) fn for_body(ctx: &'c StaticContext<'c>, functions: &'c [(QName, usize)]) -> Self {
        Self {
            ctx,
            scope: Vec::new(),
            levels: 0,
            functions,
        }
    }

    /// Runs `compile` with the variables `names` in scope.
    pub(super) fn scoped<TOutput, TCompile>(
        &mut self,
        names: &[QName],
        compile: TCompile,
    ) -> TOutput
    where
        TCompile: FnOnce(&mut Self) -> TOutput,
    {
        let outer = self.scope.len();
        self.scope.extend_from_slice(names);
        let result = compile(self);
        self.scope.truncate(outer);

        result
    }

    /// Runs `compile` one level deeper, or fails with [`CompileError::TooDeep`] before the
    /// recursion goes deeper than [`MAX_PROGRAM_DEPTH`], whatever is nested in what.
    pub(super) fn nested<TOutput, TError, TCompile>(
        &mut self,
        compile: TCompile,
    ) -> Result<TOutput, TError>
    where
        TError: From<CompileError>,
        TCompile: FnOnce(&mut Self) -> Result<TOutput, TError>,
    {
        if self.levels >= MAX_PROGRAM_DEPTH {
            return Err(CompileError::TooDeep.into());
        }

        self.levels += 1;
        let result = compile(self);
        self.levels -= 1;

        result
    }

    pub(super) fn expr(&mut self, expr: &Expr<'_>) -> Result<Ir, CompileError> {
        let mut items = Vec::new();
        for single in &expr.0 {
            items.push(self.single(single)?);
        }

        Ok(match items.len() {
            0 => Ir::Empty,
            1 => items.remove(0),
            _ => Ir::Sequence { items },
        })
    }

    pub(super) fn sequence_type(
        &self,
        type_: &AstSequenceType<'_>,
    ) -> Result<SequenceType, CompileError> {
        let AstSequenceType::Typed {
            item_type,
            occurrence,
        } = type_
        else {
            return Ok(SequenceType::Empty);
        };

        let occurrence = match occurrence {
            None => Occurrence::One,
            Some(OccurrenceIndicator::Optional) => Occurrence::Optional,
            Some(OccurrenceIndicator::ZeroOrMore) => Occurrence::ZeroOrMore,
            Some(OccurrenceIndicator::OneOrMore) => Occurrence::OneOrMore,
        };

        Ok(SequenceType::Items {
            test: self.item_test(item_type)?,
            occurrence,
        })
    }

    /// Lowers one `ExprSingle`: `if`, `for`, `let` and the quantified expressions are lowered here,
    /// the operator expressions through the level of their precedence.
    fn single(&mut self, expr: &ExprSingle<'_>) -> Result<Ir, CompileError> {
        match expr {
            ExprSingle::If(expr) => Ok(Ir::If {
                branches: vec![(self.expr(&expr.condition)?, self.single(&expr.then_)?)],
                otherwise: Box::new(self.single(&expr.else_)?),
            }),
            ExprSingle::Or(expr) => self.or_expr(expr),
            ExprSingle::For(expr) => {
                let bindings: Vec<_> = expr
                    .clause
                    .0
                    .iter()
                    .map(|binding| (&binding.var, &binding.in_expr))
                    .collect();

                self.bind(&bindings, &expr.return_expr, &|var, source, body| Ir::For {
                    var,
                    source,
                    body,
                })
            }
            ExprSingle::Let(expr) => {
                let bindings: Vec<_> = expr
                    .clause
                    .0
                    .iter()
                    .map(|binding| (&binding.var, &binding.value))
                    .collect();

                self.bind(&bindings, &expr.return_expr, &|var, value, body| Ir::Let {
                    var,
                    value,
                    body,
                })
            }
            ExprSingle::Quantified(expr) => {
                let every = matches!(expr.quantifier, Quantifier::Every);
                let bindings: Vec<_> = expr
                    .bindings
                    .iter()
                    .map(|binding| (&binding.var, &binding.in_expr))
                    .collect();

                self.bind(&bindings, &expr.satisfies, &|var, source, test| {
                    Ir::Quantified {
                        every,
                        var,
                        source,
                        test,
                    }
                })
            }
        }
    }

    /// Nests one `wrap` per binding, left to right. The variable of a binding is visible in the
    /// following bindings and in `body`, but not in its own source expression.
    fn bind(
        &mut self,
        bindings: &[Binding<'_, '_>],
        body: &ExprSingle<'_>,
        wrap: &dyn Fn(QName, Box<Ir>, Box<Ir>) -> Ir,
    ) -> Result<Ir, CompileError> {
        let Some((&(var, source), rest)) = bindings.split_first() else {
            return self.single(body);
        };

        self.nested(|this| {
            let source = this.single(source)?;
            let var = this.resolve(var, None)?;
            this.scope.push(var.clone());
            let body = this.bind(rest, body, wrap);
            this.scope.pop();

            Ok(wrap(var, Box::new(source), Box::new(body?)))
        })
    }

    fn or_expr(&mut self, expr: &OrExpr<'_>) -> Result<Ir, CompileError> {
        let items = self.all(&expr.0, Self::and_expr)?;

        Ok(Ir::join(items, |operands| Ir::Or { operands }))
    }

    fn and_expr(&mut self, expr: &AndExpr<'_>) -> Result<Ir, CompileError> {
        let items = self.all(&expr.0, Self::comparison)?;

        Ok(Ir::join(items, |operands| Ir::And { operands }))
    }

    fn comparison(&mut self, expr: &ComparisonExpr<'_>) -> Result<Ir, CompileError> {
        let head = self.string_concat(&expr.head.0)?;
        let [(op, right)] = expr.tail.as_slice() else {
            return if expr.tail.is_empty() {
                Ok(head)
            } else {
                Err(CompileError::unsupported("chained comparison"))
            };
        };

        let right = Box::new(self.string_concat(&right.0)?);
        let left = Box::new(head);

        Ok(match Comparison::from(*op) {
            Comparison::General(op) => Ir::GeneralCompare { op, left, right },
            Comparison::Value(op) => Ir::ValueCompare { op, left, right },
            Comparison::Node(op) => Ir::NodeCompare { op, left, right },
        })
    }

    /// `a || b || ..` is `fn:concat(a, b, ..)`: both atomize every operand, take at most one
    /// item of it and read the empty sequence as the empty string.
    fn string_concat(&mut self, parts: &[RangeExpr<'_>]) -> Result<Ir, CompileError> {
        match parts {
            [] => Ok(Ir::Empty),
            [part] => self.range(part),
            _ => Ok(Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Concat),
                args: self.all(parts, Self::range)?,
            }),
        }
    }

    fn range(&mut self, expr: &RangeExpr<'_>) -> Result<Ir, CompileError> {
        match expr {
            RangeExpr::Single(expr) => self.additive(expr),
            RangeExpr::Range(from, to) => Ok(Ir::Range {
                from: Box::new(self.additive(from)?),
                to: Box::new(self.additive(to)?),
            }),
        }
    }

    fn additive(&mut self, expr: &AdditiveExpr<'_>) -> Result<Ir, CompileError> {
        let head = self.multiplicative(&expr.head)?;
        let tail = self.all(&expr.tail, |this, (op, right)| {
            let op = match op {
                AdditiveExprOp::Add => ArithOp::Add,
                AdditiveExprOp::Sub => ArithOp::Sub,
            };

            Ok((op, this.multiplicative(right)?))
        })?;

        Ok(Ir::chain(head, tail, |head, tail| Ir::Arithmetic {
            head,
            tail,
        }))
    }

    fn multiplicative(&mut self, expr: &MultiplicativeExpr<'_>) -> Result<Ir, CompileError> {
        let head = self.union(&expr.head)?;
        let tail = self.all(&expr.tail, |this, (op, right)| {
            let op = match op {
                MultiplicativeExprOp::Mul => ArithOp::Mul,
                MultiplicativeExprOp::Div => ArithOp::Div,
                MultiplicativeExprOp::IDiv => ArithOp::IDiv,
                MultiplicativeExprOp::Mod => ArithOp::Mod,
            };

            Ok((op, this.union(right)?))
        })?;

        Ok(Ir::chain(head, tail, |head, tail| Ir::Arithmetic {
            head,
            tail,
        }))
    }

    fn union(&mut self, expr: &UnionExpr<'_>) -> Result<Ir, CompileError> {
        let mut items = self.all(&expr.0, Self::intersect_except)?.into_iter();
        let Some(head) = items.next() else {
            return Ok(Ir::Empty);
        };

        let tail = items.map(|item| (SetOp::Union, item)).collect();

        Ok(Ir::chain(head, tail, |head, tail| Ir::Set { head, tail }))
    }

    fn intersect_except(&mut self, expr: &IntersectExceptExpr<'_>) -> Result<Ir, CompileError> {
        let head = self.instance_of(&expr.head)?;
        let tail = self.all(&expr.tail, |this, (op, right)| {
            let op = match op {
                IntersectExceptExprOp::Intersect => SetOp::Intersect,
                IntersectExceptExprOp::Except => SetOp::Except,
            };

            Ok((op, this.instance_of(right)?))
        })?;

        Ok(Ir::chain(head, tail, |head, tail| Ir::Set { head, tail }))
    }

    fn instance_of(&mut self, expr: &InstanceOfExpr<'_>) -> Result<Ir, CompileError> {
        let inner = self.treat(&expr.expr)?;

        match &expr.type_ {
            Some(type_) => Ok(Ir::InstanceOf {
                expr: Box::new(inner),
                target: self.sequence_type(type_)?,
            }),
            None => Ok(inner),
        }
    }

    fn treat(&mut self, expr: &TreatExpr<'_>) -> Result<Ir, CompileError> {
        let inner = self.castable(&expr.expr)?;

        match &expr.type_ {
            Some(type_) => Ok(Ir::Treat {
                expr: Box::new(inner),
                target: self.sequence_type(type_)?,
            }),
            None => Ok(inner),
        }
    }

    fn castable(&mut self, expr: &CastableExpr<'_>) -> Result<Ir, CompileError> {
        let inner = self.cast(&expr.expr)?;

        match &expr.type_ {
            Some(type_) => {
                let (target, optional) = self.single_type(type_)?;

                Ok(Ir::Castable {
                    expr: Box::new(inner),
                    target,
                    optional,
                })
            }
            None => Ok(inner),
        }
    }

    fn cast(&mut self, expr: &CastExpr<'_>) -> Result<Ir, CompileError> {
        let inner = self.unary(&expr.expr)?;

        match &expr.type_ {
            Some(type_) => {
                let (target, optional) = self.single_type(type_)?;

                Ok(Ir::Cast {
                    expr: Box::new(inner),
                    target,
                    optional,
                })
            }
            None => Ok(inner),
        }
    }

    fn unary(&mut self, expr: &UnaryExpr<'_>) -> Result<Ir, CompileError> {
        let inner = self.simple_map(&expr.expr)?;
        if expr.operators.is_empty() {
            return Ok(inner);
        }

        let negations = expr
            .operators
            .iter()
            .filter(|op| matches!(op, UnaryExprOp::Neg))
            .count();

        Ok(Ir::Unary {
            negate: negations % 2 == 1,
            expr: Box::new(inner),
        })
    }

    fn simple_map(&mut self, expr: &SimpleMapExpr<'_>) -> Result<Ir, CompileError> {
        match expr.0.as_slice() {
            [] => Ok(Ir::Empty),
            [path] => self.path(path),
            paths => Ok(Ir::Map {
                steps: self.all(paths, Self::path)?,
            }),
        }
    }

    /// Lowers a path expression. An absolute path starts with `Ir::Root`, a leading `//` is
    /// expanded to a descendant-or-self step.
    fn path(&mut self, expr: &PathExpr<'_>) -> Result<Ir, CompileError> {
        match expr {
            PathExpr::Root(None) => Ok(Ir::Root),
            PathExpr::Root(Some(path)) => {
                let mut steps = vec![Ir::Root];
                self.relative(path, &mut steps)?;

                Ok(Ir::Path { steps })
            }
            PathExpr::Descendant(path) => {
                let mut steps = vec![Ir::Root, Ir::descendant_or_self_step()];
                self.relative(path, &mut steps)?;

                Ok(Ir::Path { steps })
            }
            PathExpr::Relative(path) => {
                let mut steps = Vec::new();
                self.relative(path, &mut steps)?;
                if steps.len() == 1 {
                    return Ok(steps.remove(0));
                }

                Ok(Ir::Path { steps })
            }
        }
    }

    /// Appends the steps of `expr` to `steps`.
    fn relative(
        &mut self,
        expr: &RelativePathExpr<'_>,
        steps: &mut Vec<Ir>,
    ) -> Result<(), CompileError> {
        steps.push(self.step(&expr.head)?);
        for (op, step) in &expr.tail {
            if matches!(op, RelativePathExprOp::Descendant) {
                steps.push(Ir::descendant_or_self_step());
            }

            steps.push(self.step(step)?);
        }

        Ok(())
    }

    fn step(&mut self, expr: &StepExpr<'_>) -> Result<Ir, CompileError> {
        match expr {
            StepExpr::Axis(step) => self.axis_step(step),
            StepExpr::Postfix(postfix) => self.postfix(postfix),
        }
    }

    /// Lowers an axis step with its node test and predicates. The namespace axis is unsupported.
    fn axis_step(&mut self, step: &AxisStep<'_>) -> Result<Ir, CompileError> {
        let axis = match step.op {
            AxisStepOp::Child => Axis::Child,
            AxisStepOp::Descendant => Axis::Descendant,
            AxisStepOp::Attribute => Axis::Attribute,
            AxisStepOp::Self_ => Axis::Self_,
            AxisStepOp::DescendantOrSelf => Axis::DescendantOrSelf,
            AxisStepOp::FollowingSibling => Axis::FollowingSibling,
            AxisStepOp::Following => Axis::Following,
            AxisStepOp::Namespace => return Err(CompileError::unsupported("namespace axis")),
            AxisStepOp::Parent => Axis::Parent,
            AxisStepOp::Ancestor => Axis::Ancestor,
            AxisStepOp::PrecedingSibling => Axis::PrecedingSibling,
            AxisStepOp::Preceding => Axis::Preceding,
            AxisStepOp::AncestorOrSelf => Axis::AncestorOrSelf,
        };

        let test = match &step.test {
            AstNodeTest::Kind(kind) => self.kind_test(kind)?,
            AstNodeTest::Name(name) => NodeTest::Name(self.name_test(name)?),
        };

        let predicates = self.all(&step.predicates.0, |this, predicate| {
            this.predicate(&predicate.0)
        })?;

        Ok(Ir::Step {
            step: Step {
                axis,
                test,
                predicates,
            },
        })
    }

    /// A predicate expression. A bare variable declared as boolean is wrapped in `boolean(..)`:
    /// the predicate is a filter then, whatever the variable holds, and not a position.
    fn predicate(&mut self, expr: &Expr<'_>) -> Result<Ir, CompileError> {
        let ir = self.expr(expr)?;

        Ok(match ir {
            Ir::Var { name } if self.ctx.is_boolean(&name) && !self.scope.contains(&name) => {
                Ir::Call {
                    function: FunctionRef::BuiltIn(BuiltIn::Boolean),
                    args: vec![Ir::Var { name }],
                }
            }
            other => other,
        })
    }

    fn postfix(&mut self, expr: &PostfixExpr<'_>) -> Result<Ir, CompileError> {
        let primary = self.primary(&expr.primary)?;
        let mut predicates = Vec::new();
        for predicate in &expr.predicates {
            predicates.push(self.predicate(&predicate.0)?);
        }

        if predicates.is_empty() {
            Ok(primary)
        } else {
            Ok(Ir::Filter {
                base: Box::new(primary),
                predicates,
            })
        }
    }

    fn primary(&mut self, expr: &PrimaryExpr<'_>) -> Result<Ir, CompileError> {
        match expr {
            PrimaryExpr::Literal(literal) => Self::literal(literal),
            PrimaryExpr::VarRef(var) => {
                let name = self.resolve(&var.0, None)?;
                if self.scope.contains(&name) || self.ctx.is_declared(&name) {
                    Ok(Ir::Var { name })
                } else {
                    Err(CompileError::UndeclaredVariable { name })
                }
            }
            PrimaryExpr::Parens(parens) => match &parens.0 {
                Some(expr) => self.expr(expr),
                None => Ok(Ir::Empty),
            },
            PrimaryExpr::FunctionCall(call) => self.function_call(call),
            PrimaryExpr::ContextItem => Ok(Ir::ContextItem),
        }
    }

    fn literal(literal: &Literal<'_>) -> Result<Ir, CompileError> {
        let value = match literal {
            Literal::String(text) => AtomicValue::String(text.value()),
            Literal::Numeric(NumericLiteral::Integer(value)) => AtomicValue::Integer(
                i64::try_from(value.0)
                    .map_err(|_| CompileError::unsupported("integer literal out of range"))?,
            ),
            Literal::Numeric(NumericLiteral::Decimal(value)) => AtomicValue::Decimal(value.0),
            Literal::Numeric(NumericLiteral::Double(value)) => AtomicValue::Double(value.0),
        };

        Ok(Ir::Literal { value })
    }

    /// Lowers a function call. The name is looked up in this order: built-in functions, the regular
    /// expression functions, the functions of the library being compiled, the user functions of the
    /// context and its host functions. A name none of them knows is an error.
    fn function_call(&mut self, call: &FunctionCall<'_>) -> Result<Ir, CompileError> {
        let mut args = Vec::new();
        let name = self.resolve(&call.name, Some(FN_NAMESPACE))?;
        for argument in &call.arguments.0 {
            args.push(self.single(argument)?);
        }

        let arity = args.len();
        if let Some(built_in) = BuiltIn::lookup(&name, arity) {
            return Ok(Ir::Call {
                function: FunctionRef::BuiltIn(built_in),
                args,
            });
        }

        if let Some(function) = RegexFunction::lookup(&name, arity) {
            return Ok(Ir::Call {
                function: FunctionRef::Regex(RegexCall::new(function, &args)?),
                args,
            });
        }

        if let Some(index) = self
            .functions
            .iter()
            .position(|(local, local_arity)| *local == name && *local_arity == arity)
        {
            return Ok(Ir::Call {
                function: FunctionRef::Local(index),
                args,
            });
        }

        if let Some((library, index)) = self.ctx.library_function(&name, arity) {
            return Ok(Ir::Call {
                function: FunctionRef::User(UserRef { library, index }),
                args,
            });
        }

        if self.ctx.has_function(&name, arity) {
            return Ok(Ir::Call {
                function: FunctionRef::Host(name),
                args,
            });
        }

        Err(CompileError::UnknownFunction { name, arity })
    }

    /// Lowers a kind test. Tests that name a type, or a schema element or attribute, are
    /// unsupported.
    fn kind_test(&self, test: &KindTest<'_>) -> Result<NodeTest, CompileError> {
        match test {
            KindTest::AnyKind => Ok(NodeTest::AnyKind),
            KindTest::Text => Ok(NodeTest::Text),
            KindTest::Document(document) => match document.0 {
                None => Ok(NodeTest::Document),
                Some(_) => Err(CompileError::unsupported("document-node with element test")),
            },
            KindTest::Element(element) => {
                if element.type_name.is_some() {
                    return Err(CompileError::unsupported("typed element or attribute test"));
                }

                let name = match &element.name {
                    Some(ElementNameOrWildcard::Name(name)) => Some(self.exact_name(name)?),
                    Some(ElementNameOrWildcard::Wildcard) | None => None,
                };

                Ok(NodeTest::Element(name))
            }
            KindTest::Attribute(attribute) => {
                if attribute.type_name.is_some() {
                    return Err(CompileError::unsupported("typed element or attribute test"));
                }

                let name = match &attribute.name {
                    Some(AttribNameOrWildcard::Name(name)) => Some(self.exact_name(name)?),
                    Some(AttribNameOrWildcard::Wildcard) | None => None,
                };

                Ok(NodeTest::Attribute(name))
            }
            KindTest::SchemaElement(_) => Err(CompileError::unsupported("schema-element test")),
            KindTest::SchemaAttribute(_) => Err(CompileError::unsupported("schema-attribute test")),
            KindTest::PI(_) => Err(CompileError::unsupported("processing-instruction test")),
            KindTest::NamespaceNode => Err(CompileError::unsupported("namespace-node test")),
            KindTest::Comment => Err(CompileError::unsupported("comment test")),
        }
    }

    /// Lowers a name test, resolving the prefix of a wildcard like `p:*` through the static context.
    fn name_test(&self, test: &AstNameTest<'_>) -> Result<NameTest, CompileError> {
        match test {
            AstNameTest::EQName(name) => self.exact_name(name),
            AstNameTest::Wildcard(Wildcard::Any) => Ok(NameTest {
                namespace: NamespaceTest::Any,
                local: None,
            }),
            AstNameTest::Wildcard(Wildcard::Suffix(prefix)) => {
                let prefix = text(&prefix.0);
                let uri = self
                    .ctx
                    .resolve_prefix(&prefix)
                    .ok_or(CompileError::UnknownPrefix { prefix })?;

                Ok(NameTest {
                    namespace: NamespaceTest::Uri(uri.to_owned()),
                    local: None,
                })
            }
            AstNameTest::Wildcard(Wildcard::Prefix(local)) => Ok(NameTest {
                namespace: NamespaceTest::Any,
                local: Some(text(&local.0)),
            }),
            AstNameTest::Wildcard(Wildcard::UriQualified(uri)) => Ok(NameTest {
                namespace: NamespaceTest::from(Some(text(&uri.0))),
                local: None,
            }),
        }
    }

    fn exact_name(&self, name: &EQName<'_>) -> Result<NameTest, CompileError> {
        let name = self.resolve(name, None)?;

        Ok(NameTest {
            namespace: NamespaceTest::from(name.namespace),
            local: Some(name.local),
        })
    }

    fn single_type(&self, type_: &SingleType<'_>) -> Result<(AtomicType, bool), CompileError> {
        let name = self.resolve(&type_.name, None)?;
        let target =
            AtomicType::from_qname(&name).ok_or(CompileError::unsupported("cast target type"))?;

        Ok((target, type_.optional))
    }

    fn item_test(&self, item_type: &ItemType<'_>) -> Result<ItemTest, CompileError> {
        match item_type {
            ItemType::AnyItem => Ok(ItemTest::AnyItem),
            ItemType::KindTest(kind) => Ok(ItemTest::Node(self.kind_test(kind)?)),
            ItemType::AtomicOrUnion(name) => {
                let name = self.resolve(name, None)?;
                if let Some(target) = AtomicType::from_qname(&name) {
                    Ok(ItemTest::Atomic(target))
                } else if name.namespace.as_deref() == Some(XS_NAMESPACE)
                    && name.local == "anyAtomicType"
                {
                    Ok(ItemTest::AnyAtomic)
                } else {
                    Err(CompileError::unsupported("sequence type"))
                }
            }
            ItemType::Parens(inner) => self.item_test(&inner.0),
        }
    }

    /// Resolves `name`; an unprefixed name gets `default_namespace`.
    fn resolve(
        &self,
        name: &EQName<'_>,
        default_namespace: Option<&str>,
    ) -> Result<QName, CompileError> {
        match name {
            EQName::QName(name) => {
                let namespace = match &name.prefix {
                    Some(prefix) => {
                        let prefix = text(&prefix.0);
                        let uri = self
                            .ctx
                            .resolve_prefix(&prefix)
                            .ok_or(CompileError::UnknownPrefix { prefix })?;

                        Some(uri.to_owned())
                    }
                    None => default_namespace.map(str::to_owned),
                };

                Ok(QName {
                    namespace,
                    local: text(&name.local.0),
                })
            }
            EQName::URIQualifiedName(name) => Ok(QName {
                namespace: Some(text(&name.namespace_uri.0)).filter(|uri| !uri.is_empty()),
                local: text(&name.local_name.0),
            }),
        }
    }

    fn all<TItem, TOutput, TCompile>(
        &mut self,
        items: &[TItem],
        mut compile: TCompile,
    ) -> Result<Vec<TOutput>, CompileError>
    where
        TCompile: FnMut(&mut Self, &TItem) -> Result<TOutput, CompileError>,
    {
        items.iter().map(|item| compile(self, item)).collect()
    }
}

impl Ir {
    /// Lowers `ast` without wrapping it in a [`Program`](super::Program).
    pub(crate) fn compile(ast: &Expr<'_>, ctx: &StaticContext<'_>) -> Result<Self, CompileError> {
        let ir = Compiler::new(ctx).expr(ast)?;
        if ir.depth() > MAX_PROGRAM_DEPTH {
            return Err(CompileError::TooDeep);
        }

        Ok(ir)
    }

    /// The operand list as one n-ary node; a single operand is returned as is.
    fn join(mut items: Vec<Ir>, make: fn(Vec<Ir>) -> Ir) -> Self {
        match items.len() {
            0 => Self::Empty,
            1 => items.remove(0),
            _ => make(items),
        }
    }

    /// `head` alone when there is no operator, otherwise the whole chain as one node.
    fn chain<TOp>(head: Ir, tail: Vec<(TOp, Ir)>, make: fn(Box<Ir>, Vec<(TOp, Ir)>) -> Ir) -> Self {
        if tail.is_empty() {
            head
        } else {
            make(Box::new(head), tail)
        }
    }

    fn descendant_or_self_step() -> Self {
        Self::Step {
            step: Step {
                axis: Axis::DescendantOrSelf,
                test: NodeTest::AnyKind,
                predicates: Vec::new(),
            },
        }
    }
}

/// A variable name with the expression it iterates over in a `for` or quantified clause.
type Binding<'e, 'a> = (&'e EQName<'a>, &'e ExprSingle<'a>);

/// The input is a `&str`, so the bytes are always valid UTF-8 and nothing is replaced.
fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The kind of comparison a [`ComparisonExprOp`] stands for, with its operator.
enum Comparison {
    /// `=`, `!=`, `<`, `<=`, `>` and `>=`.
    General(CompareOp),
    /// `eq`, `ne`, `lt`, `le`, `gt` and `ge`.
    Value(CompareOp),
    /// `is`, `<<` and `>>`.
    Node(NodeCompareOp),
}

impl From<ComparisonExprOp> for Comparison {
    fn from(op: ComparisonExprOp) -> Self {
        match op {
            ComparisonExprOp::Equal => Self::General(CompareOp::Eq),
            ComparisonExprOp::NotEqual => Self::General(CompareOp::Ne),
            ComparisonExprOp::LowerThan => Self::General(CompareOp::Lt),
            ComparisonExprOp::LowerEqual => Self::General(CompareOp::Le),
            ComparisonExprOp::GreaterThan => Self::General(CompareOp::Gt),
            ComparisonExprOp::GreaterEqual => Self::General(CompareOp::Ge),
            ComparisonExprOp::ValueEqual => Self::Value(CompareOp::Eq),
            ComparisonExprOp::ValueNotEqual => Self::Value(CompareOp::Ne),
            ComparisonExprOp::ValueLowerThan => Self::Value(CompareOp::Lt),
            ComparisonExprOp::ValueLowerEqual => Self::Value(CompareOp::Le),
            ComparisonExprOp::ValueGreaterThan => Self::Value(CompareOp::Gt),
            ComparisonExprOp::ValueGreaterEqual => Self::Value(CompareOp::Ge),
            ComparisonExprOp::Is => Self::Node(NodeCompareOp::Is),
            ComparisonExprOp::Precedes => Self::Node(NodeCompareOp::Precedes),
            ComparisonExprOp::Follows => Self::Node(NodeCompareOp::Follows),
        }
    }
}

impl From<Option<String>> for NamespaceTest {
    fn from(namespace: Option<String>) -> Self {
        match namespace {
            Some(uri) if !uri.is_empty() => Self::Uri(uri),
            Some(_) | None => Self::NoNamespace,
        }
    }
}
