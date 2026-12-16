//! `xsd-parser-runtime` defines types that are used by the code that is generated
//! by [`xsd-parser`](https://docs.rs/xsd-parser).

pub mod misc;
pub mod traits;

#[cfg(feature = "xml")]
pub mod xml;

#[cfg(feature = "quick-xml")]
pub mod quick_xml;

pub use self::traits::{AsAny, WithNamespace};

#[cfg(feature = "validator")]
/// The document crate `xsd-parser-document`, whose types appear in the
/// [`validator`](quick_xml::validator) API, so users need no second dependency on the same
/// version.
pub use xsd_parser_document as document;

#[cfg(feature = "validator")]
/// The `XPath` crate `xsd-parser-xpath`, whose types appear in the
/// [`validator`](quick_xml::validator) API, so users need no second dependency on the same
/// version.
pub use xsd_parser_xpath as xpath;
