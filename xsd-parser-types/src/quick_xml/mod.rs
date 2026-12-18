//! The `quick_xml` module contains helper types for serializing and deserializing
//! generated code using the [`quick_xml`] crate.

pub mod reader;

mod any_root;
mod deserialize;
mod encoding_writer;
mod error;
mod serialize;
mod wildcard;

use std::sync::LazyLock;

pub use std::io::Write as XmlWrite;

pub use encoding_rs::Encoding;
pub use quick_xml::{
    events::{BytesCData, BytesDecl, BytesEnd, BytesPI, BytesStart, BytesText, Event},
    name::{LocalName, Namespace, QName, ResolveResult},
    Writer,
};
use regex::Regex;

pub use crate::misc::RawByteStr;

use crate::xml::{
    collapse_xml_whitespace, replace_xml_whitespace, Base64Binary, Base64String, HexBinary,
    HexString, NormalizedString, Token,
};

pub use self::any_root::{AnyRoot, AnyRootDeserializer};
pub use self::deserialize::{
    ContentDeserializer, DeserializeBytes, DeserializeBytesFromStr, DeserializeDocumentSync,
    DeserializeHelper, DeserializeStrError, DeserializeSync, Deserializer, DeserializerArtifact,
    DeserializerEvent, DeserializerOutput, DeserializerResult, ElementHandlerOutput, RootNames,
    WithDeserializer, WithDeserializerFromBytes,
};
pub use self::encoding_writer::EncodingWriter;
pub use self::error::{Error, Kind as ErrorKind, UnionError, ValidateError};
pub use self::reader::{
    DecodingIoReader, ErrorReader, IoReader, MaxDepthReader, SliceReader, XmlReader, XmlReaderSync,
};
pub use self::serialize::{
    BoxedSerializer, CollectNamespaces, ContentSerializer, DerefIter, ElementNamespace,
    IterSerializer, SerializeBytes, SerializeBytesToString, SerializeHelper, SerializeSync,
    Serializer, WithBoxedSerializer, WithSerializeToBytes, WithSerializer, XsiTypeSerializer,
};
pub use self::wildcard::{Wildcard, WildcardNamespaces};

#[cfg(feature = "async")]
pub use tokio::io::AsyncWrite as XmlWriteAsync;

#[cfg(feature = "async")]
pub use self::serialize::SerializeAsync;

#[cfg(feature = "async")]
pub use self::deserialize::{DeserializeAsync, DeserializeDocumentAsync};

#[cfg(feature = "async")]
pub use self::reader::XmlReaderAsync;

/// Helper method to replace whitespaces in a string value.
///
/// Replaces tab (`\t`), line feed (`\n`) and carriage return (`\r`) with a
/// space, as defined by `xs:whiteSpace = replace`.
#[must_use]
pub fn whitespace_replace(s: &str) -> String {
    replace_xml_whitespace(s).into_owned()
}

/// Helper method to collapse whitespaces in a string value.
///
/// Collapses every run of XML whitespace (`' '`, `\t`, `\r` and `\n`) into
/// a single space and removes leading and trailing whitespace, as defined by
/// `xs:whiteSpace = collapse`. Other Unicode whitespace like `U+00A0` is kept.
#[must_use]
pub fn whitespace_collapse(s: &str) -> String {
    collapse_xml_whitespace(s).into_owned()
}

/// Helper method the get the total number of digits for a decimal string value.
///
/// # Errors
///
/// Returns [`ValidateError::InvalidDecimalValue`] if the passed string is
/// not a valid decimal value, or [`ValidateError::TotalDigits`] if it exceeds
/// the `expected` amount or total digits.
pub fn total_digits(s: &str, expected: usize) -> Result<(), ValidateError> {
    let m = RX_DECIMAL
        .captures(s)
        .ok_or(ValidateError::InvalidDecimalValue)?;

    let actual = match (m.get(1), m.get(2)) {
        (None, _) => unreachable!("Capture group 1 should be always present"),
        (Some(a), None) => a.len(),
        (Some(a), Some(b)) => a.len() + b.len(),
    };

    if actual <= expected {
        Ok(())
    } else {
        Err(ValidateError::TotalDigits(expected))
    }
}

/// Helper method the get the number of fraction digits for a decimal string value.
///
/// # Errors
///
/// Returns [`ValidateError::InvalidDecimalValue`] if the passed string is
/// not a valid decimal value, or [`ValidateError::FractionDigits`] if it exceeds
/// the `expected` amount or fraction digits.
pub fn fraction_digits(s: &str, expected: usize) -> Result<(), ValidateError> {
    let m = RX_DECIMAL
        .captures(s)
        .ok_or(ValidateError::InvalidDecimalValue)?;

    let actual = m.get(2).map(|s| s.len()).unwrap_or_default();

    if actual <= expected {
        Ok(())
    } else {
        Err(ValidateError::FractionDigits(expected))
    }
}

/// Length of a value in the unit the XSD length facets count: characters for
/// strings, octets for binary data and items for lists.
///
/// The generated code checks the facets with [`min_length`] and [`max_length`],
/// so custom types that are restricted by `xs:length`, `xs:minLength` or
/// `xs:maxLength` have to implement it.
///
/// # Example
///
/// ```rust
/// use xsd_parser_types::quick_xml::{max_length, FacetLength, ValidateError};
///
/// /// Binary data stored as hex text, two characters per octet.
/// struct MyHex(String);
///
/// impl FacetLength for MyHex {
///     fn facet_length(&self) -> usize {
///         self.0.len() / 2
///     }
/// }
///
/// # fn main() -> Result<(), ValidateError> {
/// assert_eq!("m²".facet_length(), 2);
/// max_length(&MyHex("a1f3".into()), 2)?;
/// # Ok(())
/// # }
/// ```
pub trait FacetLength {
    /// Returns the length of the value.
    fn facet_length(&self) -> usize;
}

/// Helper method to check the `xs:minLength` facet of a value.
///
/// # Errors
///
/// Returns [`ValidateError::MinLength`] if the value is shorter than `min`.
pub fn min_length<T: FacetLength + ?Sized>(value: &T, min: usize) -> Result<(), ValidateError> {
    if value.facet_length() < min {
        Err(ValidateError::MinLength(min))
    } else {
        Ok(())
    }
}

/// Helper method to check the `xs:maxLength` facet of a value.
///
/// # Errors
///
/// Returns [`ValidateError::MaxLength`] if the value is longer than `max`.
pub fn max_length<T: FacetLength + ?Sized>(value: &T, max: usize) -> Result<(), ValidateError> {
    if value.facet_length() > max {
        Err(ValidateError::MaxLength(max))
    } else {
        Ok(())
    }
}

impl FacetLength for str {
    fn facet_length(&self) -> usize {
        self.chars().count()
    }
}

impl FacetLength for String {
    fn facet_length(&self) -> usize {
        self.as_str().facet_length()
    }
}

impl FacetLength for Token {
    fn facet_length(&self) -> usize {
        self.as_str().facet_length()
    }
}

impl FacetLength for NormalizedString {
    fn facet_length(&self) -> usize {
        self.as_str().facet_length()
    }
}

impl FacetLength for HexString {
    fn facet_length(&self) -> usize {
        self.len()
    }
}

impl FacetLength for Base64String {
    fn facet_length(&self) -> usize {
        self.len()
    }
}

impl FacetLength for HexBinary {
    fn facet_length(&self) -> usize {
        self.0.len()
    }
}

impl FacetLength for Base64Binary {
    fn facet_length(&self) -> usize {
        self.0.len()
    }
}

impl<T> FacetLength for Vec<T> {
    fn facet_length(&self) -> usize {
        self.len()
    }
}

static RX_DECIMAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^-?([0-9]+)(?:\.([0-9]*))?$").unwrap());
