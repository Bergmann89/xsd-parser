//! The `quick_xml` module contains helper types for serializing and deserializing
//! generated code using the [`quick_xml`] crate.

pub mod reader;

mod deserialize;
mod encoding_writer;
mod error;
mod serialize;

#[cfg(feature = "validator")]
pub mod validator;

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

pub use self::deserialize::{
    ContentDeserializer, DeserializeBytes, DeserializeBytesFromStr, DeserializeHelper,
    DeserializeStrError, DeserializeSync, Deserializer, DeserializerArtifact, DeserializerEvent,
    DeserializerOutput, DeserializerResult, ElementHandlerOutput, WithDeserializer,
    WithDeserializerFromBytes,
};
pub use self::encoding_writer::EncodingWriter;
pub use self::error::{Error, Kind as ErrorKind, UnionError};
pub use self::reader::{
    DecodingIoReader, ErrorReader, IoReader, SliceReader, XmlReader, XmlReaderSync,
};
pub use self::serialize::{
    BoxedSerializer, CollectNamespaces, ContentSerializer, DerefIter, ElementNamespace,
    IterSerializer, SerializeBytes, SerializeBytesToString, SerializeHelper, SerializeSync,
    Serializer, WithBoxedSerializer, WithSerializeToBytes, WithSerializer, XsiTypeSerializer,
};

#[cfg(feature = "async")]
pub use tokio::io::AsyncWrite as XmlWriteAsync;

#[cfg(feature = "async")]
pub use self::serialize::SerializeAsync;

#[cfg(feature = "async")]
pub use self::deserialize::DeserializeAsync;

#[cfg(feature = "async")]
pub use self::reader::XmlReaderAsync;

/// Helper method to replace whitespaces in a string value.
#[must_use]
pub fn whitespace_replace(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

/// Helper method to collapse whitespaces in a string value.
pub fn whitespace_collapse(s: &str) -> String {
    RX_WHITESPACE_COLLAPSE.replace_all(s, " ").trim().to_owned()
}

static RX_WHITESPACE_COLLAPSE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
