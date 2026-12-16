use std::borrow::Cow;
use std::fmt::{Debug, Formatter, Result as FmtResult};

#[cfg(feature = "quick-xml")]
use std::str::{from_utf8, Utf8Error};

#[cfg(feature = "quick-xml")]
use quick_xml::name::QName;

use crate::misc::format_utf8_slice;

use super::{Attributes, NamespacesShared, Value};

#[cfg(feature = "quick-xml")]
use super::{AttributeError, AttributeValue};

/// Represents a unstructured XML element.
#[derive(Default, Clone, Eq, PartialEq)]
pub struct Element<'a> {
    /// Name of the element.
    pub name: Cow<'a, [u8]>,

    /// Child values of this element.
    pub values: Vec<Value<'a>>,

    /// Attributes of this element.
    ///
    /// The deserializer stores `xmlns` declarations in
    /// [`namespaces`](Self::namespaces) instead, except `xmlns=""`.
    pub attributes: Attributes<'a>,

    /// List of valid namespaces for this element.
    pub namespaces: NamespacesShared<'a>,
}

/// Represents a list of unstructured XML elements.
pub type Elements<'a> = Vec<Element<'a>>;

/// Helper type for an element with static lifetime
pub type AnyElement = Element<'static>;

/// Helper type for elements with static lifetime
pub type AnyElements = Elements<'static>;

impl<'a> Element<'a> {
    /// Create a new [`Element`] instance.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return the name of the element as [`QName`].
    ///
    /// # Errors
    ///
    /// Returns an error if the name is not valid UTF-8.
    #[cfg(feature = "quick-xml")]
    pub fn qname(&self) -> Result<QName<'_>, Utf8Error> {
        Ok(QName(from_utf8(&self.name)?))
    }

    /// Set the name of the element.
    #[must_use]
    pub fn name<N>(mut self, name: N) -> Self
    where
        N: Into<Cow<'a, [u8]>>,
    {
        self.name = name.into();

        self
    }

    /// Add an attribute to the element.
    #[must_use]
    pub fn attribute<K, V>(mut self, name: K, value: V) -> Self
    where
        K: Into<Cow<'a, [u8]>>,
        V: Into<Cow<'a, [u8]>>,
    {
        self.attributes.insert(name, value);

        self
    }

    /// Add a child value to the element.
    #[must_use]
    pub fn child(mut self, value: Value<'a>) -> Self {
        self.values.push(value);

        self
    }

    /// Add a namespace to the namespace context of this element.
    ///
    /// This will not add a namespace attribute to the element itself. It only
    /// tells the serializer that this namespace must be valid in the context of
    /// this element. If the namespace is not already declared in a parent element,
    /// a suitable `xmlns` attribute will be added automatically.
    ///
    /// If you want to add a namespace declaration attribute to the element in
    /// any case, use the [`Element::attribute`] method instead.
    #[must_use]
    pub fn namespace<P, N>(mut self, prefix: P, namespace: N) -> Self
    where
        P: Into<Cow<'a, [u8]>>,
        N: Into<Cow<'a, [u8]>>,
    {
        let mut namespaces = self.namespaces.into_owned();
        namespaces.insert(prefix.into().into(), namespace.into().into());

        self.namespaces = namespaces.into_shared();

        self
    }
}

#[cfg(feature = "quick-xml")]
impl Element<'_> {
    /// Return the concatenated text and CDATA content of this element.
    ///
    /// Comments and child elements are skipped, line endings are normalized
    /// like XML 1.0 requires.
    #[must_use]
    pub fn text(&self) -> String {
        self.values
            .iter()
            .map(|value| match value {
                Value::Text(x) => x.xml10_content().into_owned(),
                Value::CData(x) => x.xml10_content().into_owned(),
                Value::Element(_) | Value::Comment(_) => String::new(),
            })
            .collect()
    }

    /// Return the child elements of this element in document order.
    ///
    /// Text, CDATA and comments are skipped.
    #[must_use]
    pub fn child_elements(&self) -> Vec<&Self> {
        self.values
            .iter()
            .filter_map(|value| match value {
                Value::Element(x) => Some(x),
                Value::Text(_) | Value::CData(_) | Value::Comment(_) => None,
            })
            .collect()
    }

    /// Return the unescaped value of the attribute `name`, or `None` if the
    /// element has no such attribute.
    ///
    /// # Errors
    ///
    /// Returns an error if the value could not be unescaped.
    pub fn attribute_value(&self, name: &str) -> Result<Option<Cow<'_, str>>, AttributeError> {
        self.attributes
            .get(name.as_bytes())
            .map(AttributeValue::unescape)
            .transpose()
    }

    /// Return the namespace the `prefix` is bound to in the context of this
    /// element, or `None` if it is not bound. The default namespace has the
    /// empty prefix.
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace is not valid UTF-8.
    pub fn resolve_prefix(&self, prefix: &str) -> Result<Option<&str>, Utf8Error> {
        self.namespaces
            .get(prefix.as_bytes())
            .map(|namespace| from_utf8(&namespace.0))
            .transpose()
    }
}

impl Debug for Element<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        struct Name<'a>(&'a [u8]);

        impl Debug for Name<'_> {
            fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
                write!(f, "\"")?;
                format_utf8_slice(self.0, f)?;
                write!(f, "\"")?;

                Ok(())
            }
        }

        f.debug_struct("Element")
            .field("name", &Name(&self.name))
            .field("values", &self.values)
            .field("attributes", &self.attributes)
            .field("namespaces", &self.namespaces)
            .finish()
    }
}

#[cfg(all(test, feature = "quick-xml"))]
mod tests {
    use super::Element;

    #[test]
    fn qname_invalid_utf8_fails() {
        let el = Element::new().name(b"\xFF".as_ref());

        assert!(el.qname().is_err());
    }

    #[test]
    fn resolve_prefix_rejects_invalid_utf8() {
        let el = Element::new().namespace(b"p".as_ref(), b"\xFF".as_ref());

        assert!(el.resolve_prefix("p").is_err());
    }
}
