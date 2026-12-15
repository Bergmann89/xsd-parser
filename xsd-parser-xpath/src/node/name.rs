//! Expanded names and the well-known namespaces.

use std::fmt::{Display, Formatter, Result as FmtResult};

/// Namespace of the `XPath` functions (`fn:`).
pub const FN_NAMESPACE: &str = "http://www.w3.org/2005/xpath-functions";

/// Namespace of the XML Schema types (`xs:`).
pub const XS_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema";

/// Namespace bound to the predeclared `xml` prefix.
pub const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";

/// Expanded name: an optional namespace URI and a local name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct QName {
    /// Namespace URI, `None` for names in no namespace.
    pub namespace: Option<String>,

    /// Local part of the name.
    pub local: String,
}

impl QName {
    /// Creates a name in the namespace `namespace`.
    pub fn new<N, L>(namespace: N, local: L) -> Self
    where
        N: Into<String>,
        L: Into<String>,
    {
        Self {
            namespace: Some(namespace.into()),
            local: local.into(),
        }
    }

    /// Creates a name in no namespace.
    pub fn local<L>(local: L) -> Self
    where
        L: Into<String>,
    {
        Self {
            namespace: None,
            local: local.into(),
        }
    }
}

impl Display for QName {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match &self.namespace {
            Some(namespace) => write!(f, "Q{{{namespace}}}{}", self.local),
            None => f.write_str(&self.local),
        }
    }
}
