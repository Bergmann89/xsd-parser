//! Static and dynamic contexts and the host function resolver.

use std::collections::{HashMap, HashSet};
use std::fmt::{Debug, Formatter, Result as FmtResult};

use crate::tree::{Document, NodeId, QName, FN_NAMESPACE, XML_NAMESPACE, XS_NAMESPACE};
use crate::value::{EvalError, Sequence};

/// Host functions that extend the built-in functions, e.g. `document()` for code lists.
///
/// Built-in functions take precedence over the resolver.
pub trait FunctionResolver {
    /// Whether the resolver provides the function `name` with `arity` arguments.
    fn has_function(&self, name: &QName, arity: usize) -> bool;

    /// Calls the function. The resolver owns every document it returns nodes from (for example
    /// cached code lists), so the returned nodes borrow from `self`.
    ///
    /// # Errors
    ///
    /// Returns the error raised by the function.
    fn call<'a>(
        &'a self,
        name: &QName,
        args: &[Sequence<'a>],
        ctx: &DynamicContext<'a>,
    ) -> Result<Sequence<'a>, EvalError>;
}

/// Everything the compiler needs to resolve names: namespace prefixes, declared variables and
/// the optional host function resolver.
///
/// The prefixes `xs`, `fn` and `xml` are predeclared. An unprefixed function name is in the
/// `fn` namespace. A variable must be declared here to compile; evaluating a declared variable
/// that the [`DynamicContext`] does not bind fails with `XPDY0002`.
#[derive(Clone)]
pub struct StaticContext<'a> {
    /// Namespace URI by prefix.
    namespaces: HashMap<String, String>,
    /// The variables an expression may refer to.
    variables: HashSet<QName>,
    /// Host function resolver for calls that are not built in.
    resolver: Option<&'a dyn FunctionResolver>,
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
            resolver: None,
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

    /// Sets the resolver for functions that are not built in.
    #[must_use]
    pub fn resolver(mut self, resolver: &'a dyn FunctionResolver) -> Self {
        self.resolver = Some(resolver);

        self
    }

    pub(crate) fn resolve_prefix(&self, prefix: &str) -> Option<&str> {
        self.namespaces.get(prefix).map(String::as_str)
    }

    pub(crate) fn is_declared(&self, name: &QName) -> bool {
        self.variables.contains(name)
    }

    pub(crate) fn function_resolver(&self) -> Option<&'a dyn FunctionResolver> {
        self.resolver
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

/// The input of one evaluation: the context document and node, variable values and the host
/// function resolver. A declared variable without a value here is `XPDY0002`.
pub struct DynamicContext<'a> {
    /// The document the context node belongs to.
    document: &'a Document,
    /// The context node.
    node: NodeId,
    /// Values of the declared variables.
    variables: HashMap<QName, Sequence<'a>>,
    /// Host function resolver for calls that are not built in.
    resolver: Option<&'a dyn FunctionResolver>,
}

impl<'a> DynamicContext<'a> {
    /// Creates a context whose context item is the node `node` of `document`.
    #[must_use]
    pub fn new(document: &'a Document, node: NodeId) -> Self {
        Self {
            document,
            node,
            variables: HashMap::new(),
            resolver: None,
        }
    }

    /// Binds the variable `name` to `value`.
    #[must_use]
    pub fn variable(mut self, name: QName, value: Sequence<'a>) -> Self {
        self.variables.insert(name, value);

        self
    }

    /// Sets the resolver for functions that are not built in.
    #[must_use]
    pub fn resolver(mut self, resolver: &'a dyn FunctionResolver) -> Self {
        self.resolver = Some(resolver);

        self
    }

    /// The context document.
    #[must_use]
    pub fn document(&self) -> &'a Document {
        self.document
    }

    /// The context node.
    #[must_use]
    pub fn context_node(&self) -> NodeId {
        self.node
    }

    pub(crate) fn variable_value(&self, name: &QName) -> Option<&Sequence<'a>> {
        self.variables.get(name)
    }

    pub(crate) fn function_resolver(&self) -> Option<&'a dyn FunctionResolver> {
        self.resolver
    }
}

impl Debug for DynamicContext<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("DynamicContext")
            .field("node", &self.node)
            .field("variables", &self.variables)
            .finish_non_exhaustive()
    }
}
