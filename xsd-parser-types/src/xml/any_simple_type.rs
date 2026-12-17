use std::borrow::Cow;
use std::hash::{Hash, Hasher};

use super::{NamespacesShared, QName, TypedValue};

/// Type that represents an `xs:anySimpleType` value.
///
/// A value with an `xsi:type` in the XSD namespace that names a built-in type is a
/// [`TypedValue`], which was checked against its type when it was read. Every other value is
/// kept as it was written.
///
/// A typed `xs:QName` or `xs:NOTATION` without namespace and prefix can not be written where
/// a default namespace is declared, because a reader would read the name in it. Writing it is
/// an error.
#[derive(Debug, Clone)]
pub enum AnySimpleType {
    /// A value of a built-in type.
    Typed(TypedValue),

    /// A value without a type, or with a type that is not a built-in type.
    Unknown {
        /// Type of the value stored in `content`, if it was specified in the XML.
        type_: Option<QName>,

        /// Actual content of the value, as a string.
        content: String,

        /// Namespaces that were in scope when the value was parsed, which may be
        /// needed to resolve the `type_` if it is present.
        namespaces: NamespacesShared<'static>,
    },
}

impl AnySimpleType {
    /// Converts the value to a string, which can be used for serialization.
    ///
    /// A typed value is written as [`TypedValue`] displays it, which is the text that `XPath`
    /// defines for a cast to a string, and the text of an unknown value is returned as it was
    /// read.
    #[must_use]
    pub fn to_str(&self) -> Cow<'_, str> {
        match self {
            Self::Typed(value) => Cow::Owned(value.to_string()),
            Self::Unknown { content, .. } => Cow::Borrowed(content),
        }
    }
}

impl From<TypedValue> for AnySimpleType {
    fn from(value: TypedValue) -> Self {
        Self::Typed(value)
    }
}

impl PartialEq for AnySimpleType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Typed(x), Self::Typed(y)) => x == y,
            (
                Self::Unknown {
                    type_: type_x,
                    content: content_x,
                    ..
                },
                Self::Unknown {
                    type_: type_y,
                    content: content_y,
                    ..
                },
            ) => type_x == type_y && content_x == content_y,
            (Self::Typed(_), Self::Unknown { .. }) | (Self::Unknown { .. }, Self::Typed(_)) => {
                false
            }
        }
    }
}

impl Eq for AnySimpleType {}

impl Hash for AnySimpleType {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Self::Typed(value) => {
                0u8.hash(state);
                value.hash(state);
            }
            Self::Unknown { type_, content, .. } => {
                1u8.hash(state);
                type_.hash(state);
                content.hash(state);
            }
        }
    }
}
