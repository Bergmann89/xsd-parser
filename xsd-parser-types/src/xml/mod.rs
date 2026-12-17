//! The [`xml`](self) module contains different types to store unstructured XML
//! data. This is useful to represents `xs:any` and `xs:anyAttribute` information
//! from the XML schema.
//!
//! The module also has the built-in types of XSD 1.1 as small comparable values.
//!
//! [`Integer`] and [`Decimal`] are exact numbers with fixed limits. A text that is valid by
//! the specification but beyond a limit gives [`DataTypeError::NotSupported`], never a wrong
//! value. Everything that can fail while calculating gives an [`OperationError`].

mod any_simple_type;
mod attributes;
mod base64;
mod date_time;
/// The exact number of `xs:decimal`.
pub mod decimal;
mod duration;
mod element;
mod error;
mod hex;
/// The exact number of `xs:integer`.
pub mod integer;
mod mixed;
mod namespace_scope;
mod namespaces;
mod nillable;
mod qname;
mod text;
mod value;

#[cfg(feature = "quick-xml")]
mod attribute_error;

pub use self::base64::{Base64Binary, Base64String};
pub use self::hex::{HexBinary, HexString};

pub use self::any_simple_type::{AnySimpleType, Decimal, Integer, Unsigned};
pub use self::attributes::{
    AnyAttributes, Attributes, Key as AttributeKey, Value as AttributeValue,
};
pub use self::date_time::{DateTime, DateTimeKind};
pub use self::duration::Duration;
pub use self::element::{AnyElement, AnyElements, Element, Elements};
pub use self::error::{DataTypeError, OperationError};
pub use self::mixed::Mixed;
pub use self::namespace_scope::NamespaceScope;
pub use self::namespaces::{
    Key as NamespaceKey, Namespaces, NamespacesShared, Value as NamespaceValue,
};
pub use self::nillable::Nillable;
pub use self::qname::QName;
pub use self::text::Text;
pub use self::value::Value;

#[cfg(feature = "quick-xml")]
pub use self::attribute_error::AttributeError;
