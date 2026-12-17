use std::borrow::Cow;
use std::fmt::{Debug, Display, Formatter, Result as FmtResult};
use std::hash::{Hash, Hasher};

use crate::misc::{format_utf8_slice, Namespace};

/// Type that represents a a resolved [`QName`].
///
/// The namespace of this [`QName`] was resolved during deserialization.
#[derive(Clone)]
pub struct QName {
    raw: Cow<'static, [u8]>,
    index: Option<usize>,
    ns: Option<Namespace>,
}

impl QName {
    /// Create a new [`QName`] instance from the passed `raw` data, `index` and `ns`.
    ///
    /// Caution! This is a const function and can be used during compile time, but
    /// the `raw` data must be valid UTF-8 and the `index` must be correct, otherwise
    /// the `QName` is not valid.
    #[must_use]
    pub const fn new_const(
        raw: &'static [u8],
        index: Option<usize>,
        ns: Option<Namespace>,
    ) -> Self {
        Self {
            raw: Cow::Borrowed(raw),
            index,
            ns,
        }
    }

    /// Create a new [`QName`] instance from the passed `bytes`.
    #[must_use]
    pub fn from_bytes<X>(bytes: X) -> Self
    where
        X: Into<Cow<'static, [u8]>>,
    {
        let raw = bytes.into();
        let index = raw.iter().position(|x| *x == b':');

        Self {
            raw,
            index,
            ns: None,
        }
    }

    /// Get the raw bytes of the [`QName`].
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.raw
    }

    /// Set the namespace of the [`QName`] to `ns`.
    #[must_use]
    pub fn with_namespace(mut self, ns: Namespace) -> Self {
        self.ns = Some(ns);

        self
    }

    /// Get the namespace of the [`QName`].
    #[must_use]
    pub fn namespace(&self) -> Option<&Namespace> {
        self.ns.as_ref()
    }

    /// Take the namespace of the [`QName`], leaving `None` in its place.
    pub fn take_namespace(&mut self) -> Option<Namespace> {
        self.ns.take()
    }

    /// Get the prefix of the [`QName`].
    #[must_use]
    pub fn prefix(&self) -> Option<&[u8]> {
        let index = self.index?;

        Some(&self.raw[0..index])
    }

    /// Get the index of the [`QName`].
    #[must_use]
    pub fn index(&self) -> Option<usize> {
        self.index
    }

    /// Get the local name of the [`QName`].
    #[must_use]
    pub fn local_name(&self) -> &[u8] {
        let index = self.index.map(|index| index + 1).unwrap_or_default();

        &self.raw[index..]
    }
}

impl AsRef<[u8]> for QName {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

#[allow(clippy::missing_fields_in_debug)]
impl Debug for QName {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        struct Helper<'a>(&'a [u8]);

        impl Debug for Helper<'_> {
            fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
                write!(f, "b\"")?;
                format_utf8_slice(self.0, f)?;
                write!(f, "\"")?;

                Ok(())
            }
        }

        f.debug_struct("QName")
            .field("raw", &Helper(&self.raw))
            .field("ns", &self.ns)
            .finish()
    }
}

impl Display for QName {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(&String::from_utf8_lossy(&self.raw))
    }
}

impl Eq for QName {}

impl PartialEq for QName {
    fn eq(&self, other: &Self) -> bool {
        match (&self.ns, &other.ns) {
            (Some(ns1), Some(ns2)) => ns1 == ns2 && self.local_name() == other.local_name(),
            (None, None) => self.raw == other.raw,
            _ => false,
        }
    }
}

impl Hash for QName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        if let Some(ns) = &self.ns {
            ns.hash(state);
            self.local_name().hash(state);
        } else {
            self.raw.hash(state);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::hash::{DefaultHasher, Hash, Hasher};

    use crate::misc::Namespace;

    use super::QName;

    #[test]
    fn compares_namespace_and_local_name() {
        let ns = Namespace::new(&b"urn:x"[..]);
        let name = |raw: &'static [u8]| QName::from_bytes(raw);
        // left, right, equal
        let table = [
            (
                name(b"p:a").with_namespace(ns.clone()),
                name(b"q:a").with_namespace(ns.clone()),
                true,
            ),
            (
                name(b"a").with_namespace(ns.clone()),
                name(b"q:a").with_namespace(ns.clone()),
                true,
            ),
            (
                name(b"p:a").with_namespace(ns.clone()),
                name(b"p:b").with_namespace(ns.clone()),
                false,
            ),
            (
                name(b"a").with_namespace(ns.clone()),
                name(b"a").with_namespace(Namespace::new(&b"urn:y"[..])),
                false,
            ),
            (name(b"a").with_namespace(ns.clone()), name(b"a"), false),
            (name(b"a"), name(b"a").with_namespace(ns.clone()), false),
            (name(b"a"), name(b"a"), true),
            (name(b"p:a"), name(b"q:a"), false),
        ];

        for (left, right, equal) in table {
            assert_eq!(left == right, equal, "{left:?} == {right:?}");
            assert_eq!(right == left, equal, "{right:?} == {left:?}");
            if equal {
                assert_eq!(hash_of(&left), hash_of(&right), "{left:?} and {right:?}");
            }
        }
    }

    #[test]
    fn writes_the_text_of_the_name() {
        for text in ["a", "p:a", "\u{e4}:\u{f6}"] {
            assert_eq!(QName::from_bytes(text.as_bytes()).to_string(), text);
        }
    }

    fn hash_of(name: &QName) -> u64 {
        let mut hasher = DefaultHasher::new();
        name.hash(&mut hasher);

        hasher.finish()
    }
}
