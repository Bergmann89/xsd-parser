//! The `quick_xml` module contains helper types for serializing and deserializing
//! generated code using the [`quick_xml`] crate.

pub mod reader;

mod any_root;
mod deserialize;
mod encoding_writer;
mod error;
mod serialize;
mod wildcard;

#[cfg(feature = "validator")]
pub mod validator;

pub use std::io::Write as XmlWrite;

pub use encoding_rs::Encoding;
pub use quick_xml::{
    events::{BytesCData, BytesDecl, BytesEnd, BytesPI, BytesStart, BytesText, Event},
    name::{LocalName, Namespace, QName, ResolveResult},
    Writer,
};

pub use crate::misc::RawByteStr;

use crate::xml::WhiteSpace;

pub use self::any_root::{AnyRoot, AnyRootDeserializer};
pub use self::deserialize::{
    ContentDeserializer, DeserializeBytes, DeserializeBytesFromStr, DeserializeDocumentSync,
    DeserializeHelper, DeserializeStrError, DeserializeSync, Deserializer, DeserializerArtifact,
    DeserializerEvent, DeserializerOutput, DeserializerResult, ElementHandlerOutput, RootNames,
    WithDeserializer, WithDeserializerFromBytes,
};
pub use self::encoding_writer::EncodingWriter;
pub use self::error::{Error, Kind as ErrorKind, UnionError};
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
    WhiteSpace::Replace.apply(s).into_owned()
}

/// Helper method to collapse whitespaces in a string value.
///
/// Collapses every run of XML whitespace (`' '`, `\t`, `\r` and `\n`) into
/// a single space and removes leading and trailing whitespace, as defined by
/// `xs:whiteSpace = collapse`. Other Unicode whitespace like `U+00A0` is kept.
#[must_use]
pub fn whitespace_collapse(s: &str) -> String {
    WhiteSpace::Collapse.apply(s).into_owned()
}
