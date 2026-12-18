//! Static and dynamic contexts and the host function resolver.

mod pass;

use std::collections::HashMap;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::sync::Arc;

use xsd_parser_types::xml::{DateTime, OperationError};

use crate::node::{QName, FN_NAMESPACE, XML_NAMESPACE, XS_NAMESPACE};
use crate::program::{library::FunctionLibrary, SlotValue};
use crate::value::{EvalError, Sequence};

pub(crate) use self::pass::Pass;

/// The host functions a [`StaticContext`] lets an expression call, by name and arity.
///
/// Every [`FunctionResolver`] is one, so the same resolver serves the compiler and the
/// evaluator. A type of its own, because the compiler does not know the node type a program
/// will run on.
pub trait FunctionSignatures {
    /// Whether the host provides the function `name` with `arity` arguments.
    fn has_function(&self, name: &QName, arity: usize) -> bool;
}

/// Host functions that extend the built-in functions, e.g. `document()` for code lists.
///
/// Built-in functions take precedence. The resolver owns every tree it returns nodes from (for
/// example cached code lists), so the returned nodes borrow from `self` for `'a`, and they have
/// the node type `TNode` of the evaluated tree.
pub trait FunctionResolver<'a, TNode>: FunctionSignatures {
    /// Calls the function `name` with the evaluated `args`.
    ///
    /// # Errors
    ///
    /// Returns the error raised by the function.
    fn call(
        &'a self,
        name: &QName,
        args: &[Sequence<TNode>],
        ctx: &DynamicContext<'a, TNode>,
    ) -> Result<Sequence<TNode>, EvalError>;
}

/// Everything the compiler needs to resolve names: namespace prefixes, declared variables and
/// the host functions.
///
/// The prefixes `xs`, `fn` and `xml` are predeclared. An unprefixed function name is in the
/// `fn` namespace. A variable must be declared here to compile; evaluating a declared variable
/// that the [`DynamicContext`] does not bind fails with `XPDY0002`. A host function compiles if
/// the [`FunctionSignatures`] of this context provide it; the [`FunctionResolver`] of the
/// dynamic context runs it.
#[derive(Clone)]
pub struct StaticContext<'a> {
    /// Namespace URI by prefix.
    namespaces: HashMap<String, String>,
    /// The variables an expression may refer to, each with whether its value is never a number.
    variables: HashMap<QName, bool>,
    /// The host functions an expression may call.
    functions: Option<&'a dyn FunctionSignatures>,
    /// The user functions an expression may call.
    library: Option<Arc<FunctionLibrary>>,
}

impl<'a> StaticContext<'a> {
    /// Creates a context with the `xs`, `fn` and `xml` prefixes bound.
    #[must_use]
    pub fn new() -> Self {
        let namespaces = [
            ("xs", XS_NAMESPACE),
            ("fn", FN_NAMESPACE),
            ("xml", XML_NAMESPACE),
        ]
        .into_iter()
        .map(|(prefix, uri)| (prefix.to_owned(), uri.to_owned()))
        .collect();

        Self {
            namespaces,
            variables: HashMap::new(),
            functions: None,
            library: None,
        }
    }

    /// Binds `prefix` to `uri`, replacing an existing binding.
    #[must_use]
    pub fn namespace<TPrefix, TUri>(mut self, prefix: TPrefix, uri: TUri) -> Self
    where
        TPrefix: Into<String>,
        TUri: Into<String>,
    {
        self.namespaces.insert(prefix.into(), uri.into());

        self
    }

    /// Declares the variable `name`, whose value may be anything: a bare `[$name]` predicate is
    /// positional. It replaces an earlier [`boolean_variable`](Self::boolean_variable) of the name.
    #[must_use]
    pub fn variable(mut self, name: QName) -> Self {
        self.variables.insert(name, false);

        self
    }

    /// Declares the variable `name` as one whose value is never a number, so a bare `[$name]`
    /// predicate is a filter and not a position.
    #[must_use]
    pub fn boolean_variable(mut self, name: QName) -> Self {
        self.variables.insert(name, true);

        self
    }

    /// Sets the host functions an expression may call, usually the [`FunctionResolver`] that
    /// is later handed to the [`DynamicContext`].
    #[must_use]
    pub fn resolver(mut self, functions: &'a dyn FunctionSignatures) -> Self {
        self.functions = Some(functions);

        self
    }

    /// Sets the user functions an expression may call, compiled by [`FunctionLibrary::compile`].
    /// Built-in functions win over them, and they win over host functions.
    #[must_use]
    pub fn library(mut self, library: Arc<FunctionLibrary>) -> Self {
        self.library = Some(library);

        self
    }

    /// Whether a host function `name` with `arity` arguments is declared.
    #[must_use]
    pub fn has_function(&self, name: &QName, arity: usize) -> bool {
        self.functions
            .is_some_and(|functions| functions.has_function(name, arity))
    }

    /// The library and the position of its function `name` with `arity` arguments.
    pub(crate) fn library_function(
        &self,
        name: &QName,
        arity: usize,
    ) -> Option<(Arc<FunctionLibrary>, usize)> {
        let library = self.library.as_ref()?;

        Some((Arc::clone(library), library.lookup(name, arity)?))
    }

    pub(crate) fn resolve_prefix(&self, prefix: &str) -> Option<&str> {
        self.namespaces.get(prefix).map(String::as_str)
    }

    pub(crate) fn is_declared(&self, name: &QName) -> bool {
        self.variables.contains_key(name)
    }

    pub(crate) fn is_boolean(&self, name: &QName) -> bool {
        self.variables.get(name).copied().unwrap_or(false)
    }
}

impl Default for StaticContext<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl Debug for StaticContext<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("StaticContext")
            .field("namespaces", &self.namespaces)
            .field("variables", &self.variables)
            .finish_non_exhaustive()
    }
}

/// The input of one evaluation: the context node, variable values and the host function
/// resolver. A declared variable without a value here is `XPDY0002`.
pub struct DynamicContext<'a, TNode> {
    /// The context node.
    node: TNode,
    /// Values of the declared variables. Shared, so a context for another node of the same
    /// evaluation copies no values.
    variables: Arc<HashMap<QName, Sequence<TNode>>>,
    /// Values of the global variables, looked up after the declared ones. Shared like `variables`.
    globals: Arc<HashMap<QName, Sequence<TNode>>>,
    /// Host function resolver for calls that are not built in.
    resolver: Option<&'a dyn FunctionResolver<'a, TNode>>,
    /// The results of the accumulators a streamed program reads. Shared like `variables`.
    slots: Arc<[SlotValue]>,
    /// The implicit time zone and the current time of the pass. Shared by every context of it.
    pass: Arc<Pass>,
}

impl<'a, TNode> DynamicContext<'a, TNode> {
    /// Creates a context whose context item is the node `node`.
    #[must_use]
    pub fn new(node: TNode) -> Self {
        Self {
            node,
            variables: Arc::default(),
            globals: Arc::default(),
            resolver: None,
            slots: Arc::default(),
            pass: Arc::default(),
        }
    }

    /// Binds the variable `name` to `value`.
    #[must_use]
    pub fn variable(mut self, name: QName, value: Sequence<TNode>) -> Self
    where
        TNode: Clone,
    {
        Arc::make_mut(&mut self.variables).insert(name, value);

        self
    }

    /// Binds the global variable `name` to `value`: visible in the expression unless a
    /// [`variable`](Self::variable) of the same name shadows it, and in the body of every library
    /// function the expression calls.
    #[must_use]
    pub fn global(mut self, name: QName, value: Sequence<TNode>) -> Self
    where
        TNode: Clone,
    {
        Arc::make_mut(&mut self.globals).insert(name, value);

        self
    }

    /// Sets the resolver for functions that are not built in.
    #[must_use]
    pub fn resolver(mut self, resolver: &'a dyn FunctionResolver<'a, TNode>) -> Self {
        self.resolver = Some(resolver);

        self
    }

    /// Sets the implicit time zone, the offset to UTC in minutes. It is UTC by default.
    ///
    /// # Errors
    ///
    /// Fails if the offset is beyond 14 hours.
    pub fn implicit_timezone(mut self, minutes: i16) -> Result<Self, OperationError> {
        Arc::make_mut(&mut self.pass).set_implicit_timezone(minutes)?;

        Ok(self)
    }

    /// Sets the date and time `current-dateTime` and its relatives return, for every context of
    /// the pass. Without it the system clock is read when an expression first asks for the
    /// time, and the value is kept for the whole pass. A value without a time zone is in the
    /// implicit one.
    ///
    /// # Errors
    ///
    /// Fails if `value` is no `xs:dateTime`.
    pub fn current_date_time(mut self, value: DateTime) -> Result<Self, OperationError> {
        Arc::make_mut(&mut self.pass).set_current_date_time(value)?;

        Ok(self)
    }

    /// The context node.
    #[must_use]
    pub fn context_node(&self) -> TNode
    where
        TNode: Copy,
    {
        self.node
    }

    pub(crate) fn variable_value(&self, name: &QName) -> Option<&Sequence<TNode>> {
        self.variables.get(name).or_else(|| self.global_value(name))
    }

    pub(crate) fn global_value(&self, name: &QName) -> Option<&Sequence<TNode>> {
        self.globals.get(name)
    }

    pub(crate) fn function_resolver(&self) -> Option<&'a dyn FunctionResolver<'a, TNode>> {
        self.resolver
    }

    /// Sets the accumulator results the rest program of a streamed test reads: slot `n` is
    /// `slots[n]`.
    #[must_use]
    pub(crate) fn slots(mut self, slots: Vec<SlotValue>) -> Self {
        self.slots = slots.into();

        self
    }

    pub(crate) fn slot(&self, index: usize) -> Option<&SlotValue> {
        self.slots.get(index)
    }

    /// Makes this context part of the pass `pass`.
    #[must_use]
    pub(crate) fn in_pass(mut self, pass: &Arc<Pass>) -> Self {
        self.pass = Arc::clone(pass);

        self
    }

    /// The time input of the pass this context belongs to.
    pub(crate) fn pass(&self) -> &Arc<Pass> {
        &self.pass
    }

    /// The same context with `node` as the context item.
    pub(crate) fn with_node(&self, node: TNode) -> Self {
        Self {
            node,
            variables: Arc::clone(&self.variables),
            globals: Arc::clone(&self.globals),
            resolver: self.resolver,
            slots: Arc::clone(&self.slots),
            pass: Arc::clone(&self.pass),
        }
    }
}

impl<TNode> Debug for DynamicContext<'_, TNode>
where
    TNode: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let mut debug = f.debug_struct("DynamicContext");
        debug
            .field("node", &self.node)
            .field("variables", &self.variables)
            .field("globals", &self.globals)
            .field("slots", &self.slots.len());

        debug.finish_non_exhaustive()
    }
}
