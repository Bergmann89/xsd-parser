//! Static and dynamic contexts and the host function resolver.

use std::collections::{HashMap, HashSet};
use std::fmt::{Debug, Formatter, Result as FmtResult};

use crate::node::{QName, FN_NAMESPACE, XML_NAMESPACE, XS_NAMESPACE};
use crate::value::{EvalError, Sequence, SlotValue};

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
/// the node type `N` of the evaluated tree.
pub trait FunctionResolver<'a, N>: FunctionSignatures {
    /// Calls the function `name` with the evaluated `args`.
    ///
    /// # Errors
    ///
    /// Returns the error raised by the function.
    fn call(
        &'a self,
        name: &QName,
        args: &[Sequence<N>],
        ctx: &DynamicContext<'a, N>,
    ) -> Result<Sequence<N>, EvalError>;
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
    /// The variables an expression may refer to.
    variables: HashSet<QName>,
    /// The host functions an expression may call.
    functions: Option<&'a dyn FunctionSignatures>,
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
            variables: HashSet::new(),
            functions: None,
        }
    }

    /// Binds `prefix` to `uri`, replacing an existing binding.
    #[must_use]
    pub fn namespace(mut self, prefix: impl Into<String>, uri: impl Into<String>) -> Self {
        self.namespaces.insert(prefix.into(), uri.into());

        self
    }

    /// Declares the variable `name`.
    #[must_use]
    pub fn variable(mut self, name: QName) -> Self {
        self.variables.insert(name);

        self
    }

    /// Sets the host functions an expression may call, usually the [`FunctionResolver`] that
    /// is later handed to the [`DynamicContext`].
    #[must_use]
    pub fn resolver(mut self, functions: &'a dyn FunctionSignatures) -> Self {
        self.functions = Some(functions);

        self
    }

    /// Whether a host function `name` with `arity` arguments is declared.
    #[must_use]
    pub fn has_function(&self, name: &QName, arity: usize) -> bool {
        self.functions
            .is_some_and(|functions| functions.has_function(name, arity))
    }

    pub(crate) fn resolve_prefix(&self, prefix: &str) -> Option<&str> {
        self.namespaces.get(prefix).map(String::as_str)
    }

    pub(crate) fn is_declared(&self, name: &QName) -> bool {
        self.variables.contains(name)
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
pub struct DynamicContext<'a, N> {
    /// The context node.
    node: N,
    /// Values of the declared variables.
    variables: HashMap<QName, Sequence<N>>,
    /// Host function resolver for calls that are not built in.
    resolver: Option<&'a dyn FunctionResolver<'a, N>>,
    /// The results of the accumulators a streamed program reads.
    slots: Vec<SlotValue>,
}

impl<'a, N> DynamicContext<'a, N> {
    /// Creates a context whose context item is the node `node`.
    #[must_use]
    pub fn new(node: N) -> Self {
        Self {
            node,
            variables: HashMap::new(),
            resolver: None,
            slots: Vec::new(),
        }
    }

    /// Binds the variable `name` to `value`.
    #[must_use]
    pub fn variable(mut self, name: QName, value: Sequence<N>) -> Self {
        self.variables.insert(name, value);

        self
    }

    /// Sets the resolver for functions that are not built in.
    #[must_use]
    pub fn resolver(mut self, resolver: &'a dyn FunctionResolver<'a, N>) -> Self {
        self.resolver = Some(resolver);

        self
    }

    /// Sets the accumulator results the rest program of a streamed test reads: slot `n` is
    /// `slots[n]`.
    #[must_use]
    pub fn slots(mut self, slots: Vec<SlotValue>) -> Self {
        self.slots = slots;

        self
    }

    /// The context node.
    #[must_use]
    pub fn context_node(&self) -> N
    where
        N: Copy,
    {
        self.node
    }

    pub(crate) fn variable_value(&self, name: &QName) -> Option<&Sequence<N>> {
        self.variables.get(name)
    }

    pub(crate) fn slot(&self, index: usize) -> Option<&SlotValue> {
        self.slots.get(index)
    }

    pub(crate) fn function_resolver(&self) -> Option<&'a dyn FunctionResolver<'a, N>> {
        self.resolver
    }

    /// The same context with `node` as the context item.
    pub(crate) fn with_node(&self, node: N) -> Self
    where
        N: Clone,
    {
        Self {
            node,
            variables: self.variables.clone(),
            resolver: self.resolver,
            slots: self.slots.clone(),
        }
    }
}

impl<N> Debug for DynamicContext<'_, N>
where
    N: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("DynamicContext")
            .field("node", &self.node)
            .field("variables", &self.variables)
            .field("slots", &self.slots.len())
            .finish_non_exhaustive()
    }
}
