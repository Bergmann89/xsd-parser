//! Abstract interpretation of a compiled program that collects the nodes it needs.
//!
//! Every sub-expression evaluates to a [`Value`]: the paths of the document nodes it can yield.
//! Where a value is used decides what it needs: atomizing it needs the string value of its
//! nodes, testing its existence only the nodes themselves.

use std::collections::BTreeSet;

use crate::node::QName;
use crate::program::{Axis, BuiltIn, FunctionRef, Ir, NameTest, NodeTest, Program, Step};

use super::{Anchor, Content, Need, NeedStep, Projection, ProjectionClass, Start};

impl Program {
    /// Analyses which nodes the program reaches, relative to its context element.
    #[must_use]
    pub(crate) fn projection(&self) -> Projection {
        self.projection_with(&[])
    }

    /// Like [`projection`](Self::projection), with the variables `lets` bound to the values of the
    /// given programs, analysed in order, each seeing the ones before it.
    #[must_use]
    pub(crate) fn projection_with(&self, lets: &[(QName, Program)]) -> Projection {
        self.projection_in(lets, &Globals::default())
    }

    /// Like [`projection_with`](Self::projection_with), for a program that also reads the
    /// document variables `globals`: the nodes they yield feed its needs, and one that is
    /// decided at the document end holds its anchor there.
    #[must_use]
    pub(crate) fn projection_in(&self, lets: &[(QName, Program)], globals: &Globals) -> Projection {
        let mut analyser = Analyser::new(&globals.entries);
        let context = Value::from_path(Path::new(Start::Context { up: 0 }));
        for (name, value) in lets {
            let value = analyser.value(value.ir(), &context);
            analyser.bindings.push((name.clone(), value));
        }

        let result = analyser.value(self.ir(), &context);
        analyser.exists(&result);

        analyser.finish()
    }
}

/// The document variables in evaluation order, each as the later programs see it.
#[derive(Debug, Default)]
pub(crate) struct Globals {
    /// The variables in order, each reads only the ones before it.
    entries: Vec<Global>,
}

impl Globals {
    /// Appends the variable `name` with its value `program`, analysed at the document node.
    pub(crate) fn push(&mut self, name: QName, program: &Program) {
        let mut analyser = Analyser::new(&self.entries);
        let document = Value::from_path(Path::new(Start::Root));
        let value = analyser.value(program.ir(), &document);
        analyser.exists(&value);
        let document_end = analyser.finish().anchor() == Anchor::DocumentEnd;
        self.entries.push(Global {
            name,
            value,
            document_end,
        });
    }

    /// The position of the variable `name`.
    pub(crate) fn index_of(&self, name: &QName) -> Option<usize> {
        self.entries.iter().position(|global| global.name == *name)
    }

    /// The positions in the plan of the variables `names`; a name that is no variable of the plan
    /// is left out, it is bound by the host.
    pub(crate) fn positions(&self, names: &BTreeSet<QName>) -> Vec<usize> {
        let mut positions: Vec<usize> = names
            .iter()
            .filter_map(|name| self.index_of(name))
            .collect();
        positions.sort_unstable();

        positions
    }

    /// Whether the variable at `index` needs the instance, so it is decided at the document end.
    /// A variable that needs nothing is a constant.
    pub(crate) fn is_constant(&self, index: usize) -> bool {
        self.entries
            .get(index)
            .is_some_and(|global| !global.document_end)
    }
}

/// A document variable.
#[derive(Debug)]
struct Global {
    /// The name.
    name: QName,
    /// The nodes it can yield, from the document node.
    value: Value,
    /// Whether it is decided at the document end: it needs the instance or reads one that does.
    document_end: bool,
}

/// What an expression can yield: document nodes by path, and whether more is unknown.
#[derive(Debug, Clone, Default)]
struct Value {
    /// The nodes of the document the expression can yield.
    paths: Vec<Path>,
    /// Whether it can also yield document nodes the analysis cannot name.
    unknown: bool,
}

impl Value {
    fn from_path(path: Path) -> Self {
        Self {
            paths: vec![path],
            ..Self::default()
        }
    }

    fn unknown() -> Self {
        Self {
            unknown: true,
            ..Self::default()
        }
    }

    fn union(&mut self, other: Value) {
        self.paths.extend(other.paths);
        self.unknown |= other.unknown;
    }
}

/// A set of document nodes: the elements (or their attributes or text) at the end of a path.
#[derive(Debug, Clone)]
struct Path {
    /// Where the path starts: the document node or the context.
    start: Start,
    /// The steps from the start to the nodes.
    steps: Vec<PathStep>,
    /// What the nodes at the end are.
    kind: PathKind,
}

impl Path {
    fn new(start: Start) -> Self {
        Self {
            start,
            steps: Vec::new(),
            kind: PathKind::Element,
        }
    }

    fn with_step(&self, step: PathStep) -> Self {
        let mut path = self.clone();
        path.steps.push(step);

        path
    }

    fn with_kind(&self, kind: PathKind) -> Self {
        Self {
            kind,
            ..self.clone()
        }
    }

    /// Adds the child (or descendant) nodes of the path that pass `test` to `result`.
    fn down(&self, test: &NodeTest, descend: bool, result: &mut Value) {
        if self.kind != PathKind::Element {
            return;
        }

        let base = if descend {
            self.with_step(PathStep::Descendants)
        } else {
            self.clone()
        };

        match test {
            NodeTest::Text => result.paths.push(base.with_kind(PathKind::Text)),
            NodeTest::Name(name) | NodeTest::Element(Some(name)) if name.is_exact() => {
                result
                    .paths
                    .push(base.with_step(PathStep::Child(name.clone())));
            }

            NodeTest::Name(_)
            | NodeTest::Element(_)
            | NodeTest::AnyKind
            | NodeTest::Document
            | NodeTest::Attribute(_) => result.paths.push(base.with_step(PathStep::Any)),
        }
    }
}

/// A step of a [`Path`].
#[derive(Debug, Clone)]
enum PathStep {
    /// A child element with a name that matches the test.
    Child(NameTest),
    /// Any number of nested elements, `//`.
    Descendants,
    /// A step no name can describe: `*`, `node()`, `element()`.
    Any,
}

impl PathStep {
    fn need(&self) -> Option<NeedStep> {
        match self {
            Self::Child(test) => Some(NeedStep::Child(test.clone())),
            Self::Descendants => Some(NeedStep::Descendants),
            Self::Any => None,
        }
    }
}

/// What the nodes of a [`Path`] are: the elements `steps` leads to, or their attributes or text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PathKind {
    /// The elements at the end of the steps.
    Element,
    /// The attributes of those elements.
    Attribute,
    /// The text children of those elements.
    Text,
}

/// The state of the analysis of one program: the needs found so far.
struct Analyser<'g> {
    /// The document variables, behind the bindings.
    globals: &'g [Global],
    /// The variables in scope: the lets first, then the ones `for` and quantifiers bind.
    bindings: Vec<(QName, Value)>,
    /// The needs found so far.
    needs: Vec<Need>,
    /// The worst class of the needs found so far.
    class: ProjectionClass,
    /// Whether some need cannot be bounded, so the whole document is needed.
    document: bool,
    /// Whether a document variable that is decided at the document end is read.
    document_end: bool,
}

impl<'g> Analyser<'g> {
    fn new(globals: &'g [Global]) -> Self {
        Self {
            globals,
            bindings: Vec::new(),
            needs: Vec::new(),
            class: ProjectionClass::default(),
            document: false,
            document_end: false,
        }
    }

    fn finish(self) -> Projection {
        if self.document {
            let need = Need {
                start: Start::Root,
                steps: Vec::new(),
                content: Content::Subtree,
            };

            return Projection::new(vec![need], ProjectionClass::Document)
                .with_document_end(self.document_end);
        }

        Projection::new(self.needs, self.class).with_document_end(self.document_end)
    }

    /// The value `ir` produces when the context is `focus`: the paths it reaches. Records what the
    /// expression needs of the nodes on the way.
    fn value(&mut self, ir: &Ir, focus: &Value) -> Value {
        match ir {
            Ir::Literal { .. } | Ir::Empty | Ir::Slot { .. } => Value::default(),
            Ir::ContextItem => focus.clone(),
            Ir::Root => Value::from_path(Path::new(Start::Root)),
            Ir::Var { name } => self.variable(name),
            Ir::Step { step } => self.step(step, focus),
            Ir::Path { steps } | Ir::Map { steps } => {
                let mut current = focus.clone();
                for (index, step) in steps.iter().enumerate() {
                    if index > 0 && !matches!(step, Ir::Step { .. }) {
                        self.exists(&current);
                    }

                    current = self.value(step, &current);
                }

                current
            }
            Ir::Filter { base, predicates } => {
                let base = self.value(base, focus);
                self.predicates(predicates, &base);

                base
            }
            Ir::Sequence { items } => self.union(items, focus),
            Ir::Set { head, tail } => {
                let mut value = self.value(head, focus);
                for (_, operand) in tail {
                    value.union(self.value(operand, focus));
                }

                value
            }

            Ir::If {
                branches,
                otherwise,
            } => {
                let mut value = Value::default();
                for (condition, then) in branches {
                    self.existence(condition, focus);
                    value.union(self.value(then, focus));
                }

                value.union(self.value(otherwise, focus));

                value
            }
            Ir::For { var, source, body } => self.binding(var, source, body, focus),
            Ir::Let { var, value, body } => {
                let value = self.value(value, focus);
                self.bindings.push((var.clone(), value));
                let result = self.value(body, focus);
                self.bindings.pop();

                result
            }

            Ir::Quantified {
                var, source, test, ..
            } => {
                let value = self.binding(var, source, test, focus);
                self.exists(&value);

                Value::default()
            }
            Ir::Treat { expr, .. } => self.value(expr, focus),
            Ir::Convert { expr, type_ } if type_.is_atomic() => {
                self.atomized(expr, focus);

                Value::default()
            }
            Ir::Convert { expr, .. } => self.value(expr, focus),
            Ir::Call { function, args } => self.call(function, args, focus),
            Ir::SlotLookup { key, .. } => {
                self.atomized(key, focus);

                Value::default()
            }

            Ir::Range { .. }
            | Ir::Arithmetic { .. }
            | Ir::Unary { .. }
            | Ir::Cast { .. }
            | Ir::Castable { .. }
            | Ir::InstanceOf { .. }
            | Ir::GeneralCompare { .. }
            | Ir::ValueCompare { .. }
            | Ir::NodeCompare { .. }
            | Ir::And { .. }
            | Ir::Or { .. } => {
                self.operator(ir, focus);

                Value::default()
            }
        }
    }

    /// Operators with an atomic result: they use their operands.
    fn operator(&mut self, ir: &Ir, focus: &Value) {
        match ir {
            Ir::Range { from: a, to: b }
            | Ir::GeneralCompare {
                left: a, right: b, ..
            }
            | Ir::ValueCompare {
                left: a, right: b, ..
            } => {
                self.atomized(a, focus);
                self.atomized(b, focus);
            }

            Ir::NodeCompare {
                left: a, right: b, ..
            } => {
                self.existence(a, focus);
                self.existence(b, focus);
            }
            Ir::Arithmetic { head, tail } => {
                self.atomized(head, focus);
                for (_, operand) in tail {
                    self.atomized(operand, focus);
                }
            }
            Ir::Unary { expr, .. } | Ir::Cast { expr, .. } => self.atomized(expr, focus),
            Ir::Castable { expr, .. } | Ir::InstanceOf { expr, .. } => {
                self.existence(expr, focus);
            }
            Ir::And { operands } | Ir::Or { operands } => {
                for operand in operands {
                    self.existence(operand, focus);
                }
            }

            Ir::Literal { .. }
            | Ir::Empty
            | Ir::ContextItem
            | Ir::Root
            | Ir::Var { .. }
            | Ir::Step { .. }
            | Ir::Path { .. }
            | Ir::Map { .. }
            | Ir::Filter { .. }
            | Ir::Sequence { .. }
            | Ir::Set { .. }
            | Ir::If { .. }
            | Ir::For { .. }
            | Ir::Let { .. }
            | Ir::Quantified { .. }
            | Ir::Treat { .. }
            | Ir::Convert { .. }
            | Ir::Slot { .. }
            | Ir::SlotLookup { .. }
            | Ir::Call { .. } => {}
        }
    }

    fn union(&mut self, items: &[Ir], focus: &Value) -> Value {
        let mut value = Value::default();
        for item in items {
            value.union(self.value(item, focus));
        }

        value
    }

    fn variable(&mut self, name: &QName) -> Value {
        let bound = self.bindings.iter().rev().find(|(bound, _)| bound == name);
        if let Some((_, value)) = bound {
            return value.clone();
        }

        self.global(name)
    }

    /// The document variable `name`, `unknown` if there is none.
    fn global(&mut self, name: &QName) -> Value {
        let Some(global) = self
            .globals
            .iter()
            .rev()
            .find(|global| global.name == *name)
        else {
            return Value::unknown();
        };

        self.document_end |= global.document_end;

        global.value.clone()
    }

    /// `for` and quantified expressions: the body sees the variable bound to the source.
    fn binding(&mut self, var: &QName, source: &Ir, body: &Ir, focus: &Value) -> Value {
        let source = self.value(source, focus);
        self.exists(&source);
        self.bindings.push((var.clone(), source));
        let value = self.value(body, focus);
        self.bindings.pop();

        value
    }

    fn atomized(&mut self, ir: &Ir, focus: &Value) {
        let value = self.value(ir, focus);
        self.atomize(&value);
    }

    fn existence(&mut self, ir: &Ir, focus: &Value) {
        let value = self.value(ir, focus);
        self.exists(&value);
    }

    /// The string values of the nodes are needed.
    fn atomize(&mut self, value: &Value) {
        self.document |= value.unknown;
        for path in &value.paths {
            self.record(path, true);
        }
    }

    /// Only the nodes themselves are needed.
    fn exists(&mut self, value: &Value) {
        for path in &value.paths {
            self.record(path, false);
        }
    }

    fn record(&mut self, path: &Path, atomize: bool) {
        let steps: Vec<_> = path.steps.iter().map_while(PathStep::need).collect();
        let cut = steps.len() < path.steps.len();
        if cut {
            self.class = self.class.max(ProjectionClass::Subtree);
        }

        let content =
            if cut || path.kind == PathKind::Text || (atomize && path.kind == PathKind::Element) {
                Content::Subtree
            } else {
                Content::Element
            };
        let need = Need {
            start: path.start,
            steps,
            content,
        };

        if !self.needs.contains(&need) {
            self.needs.push(need);
        }
    }

    /// The predicates over the nodes `focus`. A predicate that can be a position or reads one
    /// counts on the siblings, so the nodes themselves are all needed, not only those that lead
    /// to a need.
    fn predicates(&mut self, predicates: &[Ir], focus: &Value) {
        if predicates
            .iter()
            .any(|predicate| !predicate.is_boolean_valued() || predicate.uses_position())
        {
            self.exists(focus);
        }

        for predicate in predicates {
            self.existence(predicate, focus);
        }
    }

    fn step(&mut self, step: &Step, focus: &Value) -> Value {
        let upward = matches!(step.axis, Axis::Ancestor | Axis::AncestorOrSelf);
        let mut result = Value {
            unknown: focus.unknown && upward,
            ..Value::default()
        };

        self.document |= focus.unknown && !upward;
        for path in &focus.paths {
            self.axis(step.axis, &step.test, path, &mut result);
        }

        self.predicates(&step.predicates, &result);

        result
    }

    /// Adds the paths the step `axis::test` reaches from `path` to `result`.
    fn axis(&mut self, axis: Axis, test: &NodeTest, path: &Path, result: &mut Value) {
        match axis {
            Axis::Child => path.down(test, false, result),
            Axis::Descendant => path.down(test, true, result),
            Axis::DescendantOrSelf => {
                if matches!(test, NodeTest::AnyKind) {
                    result.paths.push(if path.kind == PathKind::Element {
                        path.with_step(PathStep::Descendants)
                    } else {
                        path.clone()
                    });
                } else {
                    result.paths.push(path.clone());
                    path.down(test, true, result);
                }
            }
            Axis::Self_ => result.paths.push(path.clone()),
            Axis::Attribute => {
                if path.kind == PathKind::Element {
                    result.paths.push(path.with_kind(PathKind::Attribute));
                }
            }
            Axis::Parent => self.up(path, result),
            Axis::Ancestor | Axis::AncestorOrSelf => {
                self.record(path, false);
                result.unknown = true;
            }
            Axis::FollowingSibling | Axis::Following | Axis::PrecedingSibling | Axis::Preceding => {
                self.document = true;
            }
        }
    }

    /// Adds the parent of `path` to `result`.
    fn up(&mut self, path: &Path, result: &mut Value) {
        if path.kind != PathKind::Element {
            self.record(path, false);
            result.paths.push(path.with_kind(PathKind::Element));

            return;
        }

        let mut parent = path.clone();
        match parent.steps.pop() {
            Some(PathStep::Descendants) => self.document = true,
            Some(_) if matches!(parent.steps.last(), Some(PathStep::Descendants)) => {
                self.document = true;
            }
            Some(_) => {
                self.record(path, false);
                result.paths.push(parent);
            }
            None => {
                if let Start::Context { up } = parent.start {
                    parent.start = Start::Context {
                        up: up.saturating_add(1),
                    };

                    result.paths.push(parent);
                }
            }
        }
    }

    /// The value of a call. A host function needs the document if an argument holds nodes, a
    /// built-in and a regular expression function need what they read of their arguments, a
    /// library function is analysed by [`library_call`](Self::library_call).
    fn call(&mut self, function: &FunctionRef, args: &[Ir], focus: &Value) -> Value {
        match function {
            FunctionRef::Host(_) => {
                for arg in args {
                    let value = self.value(arg, focus);
                    self.document |= !value.paths.is_empty() || value.unknown;
                }

                Value::default()
            }
            FunctionRef::BuiltIn(function) => {
                self.built_in(*function, args, focus);

                Value::default()
            }
            FunctionRef::Regex(_) => {
                self.arguments(args, focus, true);

                Value::default()
            }
            FunctionRef::User(user) => {
                self.library_call(user.is_atomic(), user.globals(), args, focus)
            }
            FunctionRef::Local(_) => self.library_call(false, &BTreeSet::new(), args, focus),
        }
    }

    /// A call of a library function. One that atomizes every argument needs the string values of
    /// its nodes, like a built-in. Any other navigates from its arguments as it likes, so the
    /// document is needed if an argument holds nodes. A global variable the function reads is
    /// the same: its nodes may be navigated from.
    fn library_call(
        &mut self,
        atomic: bool,
        globals: &BTreeSet<QName>,
        args: &[Ir],
        focus: &Value,
    ) -> Value {
        for arg in args {
            let value = self.value(arg, focus);
            if atomic {
                self.atomize(&value);
            } else {
                self.document |= !value.paths.is_empty() || value.unknown;
            }
        }

        for name in globals {
            let value = self.global(name);
            self.document |= !value.paths.is_empty() || value.unknown;
        }

        Value::default()
    }

    fn built_in(&mut self, function: BuiltIn, args: &[Ir], focus: &Value) {
        match function {
            BuiltIn::True | BuiltIn::False | BuiltIn::Position | BuiltIn::Last => {}
            BuiltIn::Root => self.document = true,
            other => self.arguments(args, focus, other.atomizes_arguments()),
        }
    }

    /// Uses the arguments, or the context item for a function called without any.
    fn arguments(&mut self, args: &[Ir], focus: &Value, atomize: bool) {
        if args.is_empty() {
            self.used(focus, atomize);
        }

        for arg in args {
            let value = self.value(arg, focus);
            self.used(&value, atomize);
        }
    }

    fn used(&mut self, value: &Value, atomize: bool) {
        if atomize {
            self.atomize(value);
        } else {
            self.exists(value);
        }
    }
}
