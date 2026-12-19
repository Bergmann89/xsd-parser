//! The [`xml`](self) module contains different types to store unstructured XML
//! data. This is useful to represents `xs:any` and `xs:anyAttribute` information
//! from the XML schema.
//!
//! The module also has the built-in types of XSD 1.1 as small comparable values.
//!
//! [`BuiltInType`] lists the types with their base type, item type and white space, and
//! [`TypedValue::parse`] reads the text of a value: it checks the form and the range and
//! returns a [`TypedValue`], which is a [`SimpleValue`] together with its type. The values are
//! made of [`Integer`] and [`Decimal`], which read a text exactly and have fixed limits,
//! [`DateTime`] (with its [`DateTimeKind`]), which holds the eight date and time types, and
//! [`Duration`].
//!
//! A text that is valid by the specification but beyond a limit gives
//! [`DataTypeError::NotSupported`], never a wrong value. A list has no limit of its own, the
//! number of its items is only limited by its text. Everything that can fail while
//! calculating gives an [`OperationError`].
//!
//! ```
//! use xsd_parser_types::xml::{BuiltInType, DataTypeError, TypedValue};
//!
//! let integer = TypedValue::parse(BuiltInType::Integer, "1", |_| None)?;
//! let decimal = TypedValue::parse(BuiltInType::Decimal, " 1.0 ", |_| None)?;
//!
//! assert_eq!(integer, decimal);
//! assert_eq!(decimal.to_string(), "1");
//! assert_eq!(
//!     TypedValue::parse(BuiltInType::Byte, "200", |_| None),
//!     Err(DataTypeError::Invalid)
//! );
//! # Ok::<(), DataTypeError>(())
//! ```

mod any_simple_type;
mod attributes;
mod base64;
mod built_in;
mod date_time;
mod decimal;
mod duration;
mod element;
mod error;
mod hex;
mod integer;
mod mixed;
mod namespace_scope;
mod namespaces;
mod nillable;
mod normalized_string;
mod qname;
mod simple_value;
mod text;
mod token;
mod value;
mod whitespace;

#[cfg(feature = "quick-xml")]
mod attribute_error;

pub use self::base64::{Base64Binary, Base64String};
pub use self::hex::{HexBinary, HexString};

pub use self::any_simple_type::AnySimpleType;
pub use self::attributes::{
    AnyAttributes, Attributes, Key as AttributeKey, Value as AttributeValue,
};
pub use self::built_in::{BuiltInType, WhiteSpace};
pub use self::date_time::{DateTime, DateTimeKind};
pub use self::decimal::Decimal;
pub use self::duration::Duration;
pub use self::element::{AnyElement, AnyElements, Element, Elements};
pub use self::error::{DataTypeError, OperationError};
pub use self::integer::Integer;
pub use self::mixed::Mixed;
pub use self::namespace_scope::NamespaceScope;
pub use self::namespaces::{
    Key as NamespaceKey, Namespaces, NamespacesShared, Value as NamespaceValue,
};
pub use self::nillable::Nillable;
pub use self::normalized_string::NormalizedString;
pub use self::qname::QName;
pub use self::simple_value::{SimpleValue, TypedValue};
pub use self::text::Text;
pub use self::token::Token;
pub use self::value::Value;

#[cfg(feature = "quick-xml")]
pub use self::attribute_error::AttributeError;
