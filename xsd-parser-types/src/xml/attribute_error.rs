use quick_xml::{encoding::EncodingError, escape::EscapeError};
use thiserror::Error;

use crate::misc::RawByteStr;

/// Error that is raised when an attribute is added to [`Attributes`](super::Attributes)
/// or when an attribute value is decoded or unescaped.
#[derive(Debug, Error)]
pub enum AttributeError {
    /// Duplicate attribute.
    ///
    /// The attribute was expected only once.
    #[error("Duplicated attribute: name={0}")]
    Duplicate(RawByteStr),

    /// Encoding Error
    #[error("Encoding Error: message={0}")]
    Encoding(
        #[from]
        #[source]
        EncodingError,
    ),

    /// Escape Error
    #[error("Escape Error: message={0}")]
    Escape(
        #[from]
        #[source]
        EscapeError,
    ),
}
