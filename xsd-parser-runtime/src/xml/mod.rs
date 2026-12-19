//! The [`xml`](self) module contains different types to store unstructured XML
//! data. This is useful to represents `xs:any` and `xs:anyAttribute` information
//! from the XML schema.
//!
//! The types themselves are defined in `xsd-parser-types` and re-exported here, this module
//! adds the [`quick_xml`](crate::quick_xml) serializers and deserializers for them.

#[cfg(feature = "quick-xml")]
mod any_simple_type;

#[cfg(feature = "quick-xml")]
mod base64;

#[cfg(feature = "quick-xml")]
mod element;

#[cfg(feature = "quick-xml")]
mod hex;

#[cfg(feature = "quick-xml")]
mod mixed;

#[cfg(feature = "quick-xml")]
mod namespace_scope;

#[cfg(feature = "quick-xml")]
mod nillable;

#[cfg(feature = "quick-xml")]
mod qname;

#[cfg(feature = "quick-xml")]
mod text;

#[cfg(feature = "quick-xml")]
mod whitespace;

#[cfg(feature = "quick-xml")]
mod whitespace_string;

pub use xsd_parser_types::xml::*;

#[cfg(feature = "quick-xml")]
pub use self::any_simple_type::{AnySimpleTypeDeserializer, AnySimpleTypeSerializer};

#[cfg(feature = "quick-xml")]
pub use self::mixed::{MixedDeserializer, MixedSerializer};

#[cfg(feature = "quick-xml")]
pub use self::nillable::{NillableDeserializer, NillableSerializer};

#[cfg(feature = "quick-xml")]
pub use self::text::{TextDeserializer, TextSerializer};

#[cfg(feature = "quick-xml")]
pub(crate) use self::whitespace::trim_xml_whitespace;
