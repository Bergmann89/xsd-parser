//! The [`xml`](self) module contains different types to store unstructured XML
//! data. This is useful to represents `xs:any` and `xs:anyAttribute` information
//! from the XML schema.

mod any_simple_type;
mod attributes;
mod base64;
mod element;
mod hex;
mod mixed;
mod namespace_scope;
mod namespaces;
mod nillable;
mod normalized_string;
mod qname;
mod text;
mod token;
mod value;
mod whitespace;

pub use self::base64::{Base64Binary, Base64String};
pub use self::hex::{HexBinary, HexString};

pub use self::any_simple_type::{AnySimpleType, Decimal, Integer, Unsigned};
pub use self::attributes::{
    AnyAttributes, Attributes, Key as AttributeKey, Value as AttributeValue,
};
pub use self::element::{AnyElement, AnyElements, Element, Elements};
pub use self::mixed::Mixed;
#[cfg(feature = "quick-xml")]
pub use self::mixed::{MixedDeserializer, MixedSerializer};
pub use self::namespace_scope::NamespaceScope;
pub use self::namespaces::{
    Key as NamespaceKey, Namespaces, NamespacesShared, Value as NamespaceValue,
};
pub use self::nillable::Nillable;
#[cfg(feature = "quick-xml")]
pub use self::nillable::{NillableDeserializer, NillableSerializer};
pub use self::normalized_string::NormalizedString;
pub use self::qname::QName;
pub use self::text::Text;
#[cfg(feature = "quick-xml")]
pub use self::text::{TextDeserializer, TextSerializer};
pub use self::token::Token;
pub use self::value::Value;

#[cfg(feature = "quick-xml")]
pub(crate) use self::whitespace::{
    collapse_xml_whitespace, replace_xml_whitespace, trim_xml_whitespace, trim_xml_whitespace_bytes,
};

#[cfg(feature = "quick-xml")]
pub use self::any_simple_type::{AnySimpleTypeDeserializer, AnySimpleTypeSerializer};
