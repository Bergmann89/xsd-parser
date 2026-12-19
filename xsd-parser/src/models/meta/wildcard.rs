//! Contains the [`WildcardConstraint`] type information and all related types.

use std::collections::BTreeSet;

use xsd_parser_runtime::{misc::Namespace, xml::QName};

/// Names that are accepted by a `xs:any` or a `xs:anyAttribute`.
///
/// This is the resolved form of the `namespace`, `notNamespace` and `notQName`
/// attributes: special values like `##other` are replaced by the target
/// namespace of the schema that contains the wildcard.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct WildcardConstraint {
    /// Namespaces the name may be in.
    pub namespaces: NamespaceConstraint,

    /// Names that are not accepted, as pairs of namespace and local name.
    pub not_names: BTreeSet<(Option<Namespace>, String)>,

    /// Whether the names of all global elements (or attributes) are not
    /// accepted (`##defined`).
    pub not_defined: bool,

    /// Whether the names of the elements next to the wildcard are not
    /// accepted (`##definedSibling`).
    pub not_defined_sibling: bool,
}

impl WildcardConstraint {
    /// Create a constraint that only checks the passed `namespaces`.
    #[must_use]
    pub fn new(namespaces: NamespaceConstraint) -> Self {
        Self {
            namespaces,
            not_names: BTreeSet::new(),
            not_defined: false,
            not_defined_sibling: false,
        }
    }

    /// Create a constraint that accepts every name.
    #[must_use]
    pub fn any() -> Self {
        Self::new(NamespaceConstraint::Any)
    }

    /// Returns `true` if every name is accepted.
    #[must_use]
    pub fn is_unconstrained(&self) -> bool {
        *self == Self::any()
    }

    /// Do not accept the passed `name`.
    pub fn exclude_name(&mut self, name: &QName) {
        let local = String::from_utf8_lossy(name.local_name()).into_owned();

        self.not_names.insert((name.namespace().cloned(), local));
    }

    /// Replaces `##defined` and `##definedSibling` by the passed `names`.
    pub(crate) fn resolve_defined(&self, names: BTreeSet<(Option<Namespace>, String)>) -> Self {
        let mut constraint = Self::new(self.namespaces.clone());
        constraint.not_names.clone_from(&self.not_names);
        constraint.not_names.extend(names);
        constraint
            .not_names
            .retain(|(ns, _)| self.namespaces.accepts(ns.as_ref()));

        constraint
    }

    /// Create a constraint that accepts the names that are accepted by both.
    #[must_use]
    pub fn intersection(&self, other: &Self) -> Self {
        Self {
            namespaces: self.namespaces.intersection(&other.namespaces),
            not_names: &self.not_names | &other.not_names,
            not_defined: self.not_defined || other.not_defined,
            not_defined_sibling: self.not_defined_sibling || other.not_defined_sibling,
        }
    }

    /// Create a constraint that accepts the names that are accepted by at
    /// least one of both.
    #[must_use]
    pub fn union(&self, other: &Self) -> Self {
        let not_names = self
            .not_names
            .iter()
            .filter(|x| !other.accepts(x))
            .chain(other.not_names.iter().filter(|x| !self.accepts(x)))
            .cloned()
            .collect();

        Self {
            namespaces: self.namespaces.union(&other.namespaces),
            not_names,
            not_defined: self.not_defined && other.not_defined,
            not_defined_sibling: self.not_defined_sibling && other.not_defined_sibling,
        }
    }

    fn accepts(&self, name: &(Option<Namespace>, String)) -> bool {
        self.namespaces.accepts(name.0.as_ref()) && !self.not_names.contains(name)
    }
}

/// Namespaces that are accepted by a [`WildcardConstraint`].
///
/// `None` stands for names that are not in any namespace.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum NamespaceConstraint {
    /// Every namespace is accepted.
    Any,

    /// Only the listed namespaces are accepted.
    OneOf(BTreeSet<Option<Namespace>>),

    /// All namespaces except the listed ones are accepted.
    Not(BTreeSet<Option<Namespace>>),
}

impl NamespaceConstraint {
    fn accepts(&self, ns: Option<&Namespace>) -> bool {
        match self {
            Self::Any => true,
            Self::OneOf(x) => x.iter().any(|x| x.as_ref() == ns),
            Self::Not(x) => x.iter().all(|x| x.as_ref() != ns),
        }
    }

    fn intersection(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Any, x) | (x, Self::Any) => x.clone(),
            (Self::OneOf(a), Self::OneOf(b)) => Self::OneOf(a & b),
            (Self::Not(a), Self::Not(b)) => Self::Not(a | b),
            (Self::OneOf(a), Self::Not(b)) | (Self::Not(b), Self::OneOf(a)) => Self::OneOf(a - b),
        }
    }

    fn union(&self, other: &Self) -> Self {
        let not = match (self, other) {
            (Self::Any, _) | (_, Self::Any) => return Self::Any,
            (Self::OneOf(a), Self::OneOf(b)) => return Self::OneOf(a | b),
            (Self::Not(a), Self::Not(b)) => a & b,
            (Self::OneOf(a), Self::Not(b)) | (Self::Not(b), Self::OneOf(a)) => b - a,
        };

        if not.is_empty() {
            Self::Any
        } else {
            Self::Not(not)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NamespaceConstraint::{Any, Not, OneOf};
    use super::*;

    #[test]
    fn intersection_of_namespaces() {
        let cases = [
            (Any, Not(ns(["t"])), Not(ns(["t"]))),
            (
                OneOf(ns(["a", "b"])),
                OneOf(ns(["b", "c"])),
                OneOf(ns(["b"])),
            ),
            (Not(ns(["", "a"])), Not(ns(["b"])), Not(ns(["", "a", "b"]))),
            (OneOf(ns(["", "a"])), Not(ns(["", "t"])), OneOf(ns(["a"]))),
        ];

        for (a, b, expected) in cases {
            assert_eq!(a.intersection(&b), expected);
            assert_eq!(b.intersection(&a), expected);
        }
    }

    #[test]
    fn union_of_namespaces() {
        let cases = [
            (Any, OneOf(ns(["a"])), Any),
            (OneOf(ns(["a"])), OneOf(ns(["b"])), OneOf(ns(["a", "b"]))),
            (Not(ns(["", "a"])), Not(ns(["", "b"])), Not(ns([""]))),
            (Not(ns(["a"])), Not(ns(["b"])), Any),
            (OneOf(ns([""])), Not(ns(["", "t"])), Not(ns(["t"]))),
            (OneOf(ns(["", "t"])), Not(ns(["", "t"])), Any),
        ];

        for (a, b, expected) in cases {
            assert_eq!(a.union(&b), expected);
            assert_eq!(b.union(&a), expected);
        }
    }

    #[test]
    fn excluded_names() {
        let mut a = WildcardConstraint::new(OneOf(ns(["a", "b"])));
        a.not_names = names([("a", "x"), ("b", "y")]);
        a.not_defined = true;
        let mut b = WildcardConstraint::new(OneOf(ns(["b"])));
        b.not_names = names([("b", "z")]);

        let intersection = a.intersection(&b);
        assert_eq!(
            intersection.not_names,
            names([("a", "x"), ("b", "y"), ("b", "z")])
        );
        assert!(intersection.not_defined);

        // `b:y` is accepted by `b`, `b:z` is accepted by `a`.
        let union = a.union(&b);
        assert_eq!(union.not_names, names([("a", "x")]));
        assert!(!union.not_defined);
    }

    fn ns<const N: usize>(values: [&'static str; N]) -> BTreeSet<Option<Namespace>> {
        values.into_iter().map(namespace).collect()
    }

    fn names<const N: usize>(
        values: [(&'static str, &str); N],
    ) -> BTreeSet<(Option<Namespace>, String)> {
        values
            .into_iter()
            .map(|(ns, name)| (namespace(ns), name.to_owned()))
            .collect()
    }

    fn namespace(value: &'static str) -> Option<Namespace> {
        (!value.is_empty()).then(|| Namespace::new(value.as_bytes()))
    }
}
