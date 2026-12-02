//! The error of the builders.

use thiserror::Error;

#[cfg(feature = "quick-xml")]
use quick_xml::Error as XmlError;

/// Error returned by [`DocumentBuilder`](crate::DocumentBuilder),
/// [`ProjectedBuilder`](crate::ProjectedBuilder) and `Document::from_reader`.
#[derive(Debug, Error)]
pub enum BuildError {
    /// An element or attribute uses a prefix that is not declared.
    #[error("unknown namespace prefix `{0}`")]
    UnknownPrefix(String),

    /// An end tag without a matching start tag.
    #[error("end tag without a matching start tag")]
    UnexpectedEnd,

    /// The input ended while this many elements were still open.
    #[error("{0} element(s) not closed")]
    UnclosedElements(usize),

    /// The input contains no root element.
    #[error("document has no root element")]
    MissingRoot,

    /// The input contains more than one root element.
    #[error("document has more than one root element")]
    MultipleRoots,

    /// Non-whitespace text outside the root element.
    #[error("text outside of the root element")]
    TextOutsideRoot,

    /// The document has more nodes than a node id can address.
    #[error("document has too many nodes")]
    TooManyNodes,

    /// A reference to an entity that is not predefined.
    #[error("unknown entity `{0}`")]
    UnknownEntity(String),

    /// The XML is malformed.
    #[cfg(feature = "quick-xml")]
    #[error("malformed XML: {0}")]
    Xml(#[from] XmlError),
}
