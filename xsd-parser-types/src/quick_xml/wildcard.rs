/// Names that a wildcard (`xs:any` or `xs:anyAttribute`) accepts.
///
/// The generated code creates the instances of this type from the `namespace`,
/// `notNamespace` and `notQName` attributes of the wildcard.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Wildcard {
    /// Namespaces the name may be in.
    pub namespaces: WildcardNamespaces,

    /// Names that are not accepted, as pairs of namespace and local name.
    pub not_names: &'static [(Option<&'static [u8]>, &'static [u8])],
}

impl Wildcard {
    /// Returns `true` if the local name `name` in the namespace `ns` is accepted.
    ///
    /// `ns` is `None` if the name is not in any namespace.
    #[must_use]
    pub fn matches(&self, ns: Option<&[u8]>, name: &[u8]) -> bool {
        let matches_namespace = match self.namespaces {
            WildcardNamespaces::Any => true,
            WildcardNamespaces::OneOf(x) => x.contains(&ns),
            WildcardNamespaces::Not(x) => !x.contains(&ns),
        };

        matches_namespace && !self.not_names.contains(&(ns, name))
    }
}

/// Namespaces that are accepted by a [`Wildcard`].
///
/// `None` stands for names that are not in any namespace.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum WildcardNamespaces {
    /// Every namespace is accepted.
    Any,

    /// Only the listed namespaces are accepted.
    OneOf(&'static [Option<&'static [u8]>]),

    /// All namespaces except the listed ones are accepted.
    Not(&'static [Option<&'static [u8]>]),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_accepts_everything_but_excluded_names() {
        let wildcard = Wildcard {
            namespaces: WildcardNamespaces::Any,
            not_names: &[(None, b"a"), (Some(b"urn:o"), b"b")],
        };

        assert!(wildcard.matches(None, b"b"));
        assert!(wildcard.matches(Some(b"urn:o"), b"a"));
        assert!(!wildcard.matches(None, b"a"));
        assert!(!wildcard.matches(Some(b"urn:o"), b"b"));
    }

    #[test]
    fn one_of_accepts_only_listed_namespaces() {
        let wildcard = Wildcard {
            namespaces: WildcardNamespaces::OneOf(&[None, Some(b"urn:o")]),
            not_names: &[],
        };

        assert!(wildcard.matches(None, b"a"));
        assert!(wildcard.matches(Some(b"urn:o"), b"a"));
        assert!(!wildcard.matches(Some(b"urn:x"), b"a"));
    }

    #[test]
    fn not_rejects_listed_namespaces() {
        let wildcard = Wildcard {
            namespaces: WildcardNamespaces::Not(&[None, Some(b"urn:t")]),
            not_names: &[],
        };

        assert!(wildcard.matches(Some(b"urn:o"), b"a"));
        assert!(!wildcard.matches(Some(b"urn:t"), b"a"));
        assert!(!wildcard.matches(None, b"a"));
    }
}
