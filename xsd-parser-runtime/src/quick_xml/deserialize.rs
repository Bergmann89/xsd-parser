use std::borrow::Cow;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::mem::take;
use std::num::{
    NonZeroI128, NonZeroI16, NonZeroI32, NonZeroI64, NonZeroI8, NonZeroIsize, NonZeroU128,
    NonZeroU16, NonZeroU32, NonZeroU64, NonZeroU8, NonZeroUsize,
};
use std::slice::from_ref;
use std::str::{from_utf8, FromStr};

use quick_xml::{
    errors::Error as QuickXmlError,
    escape::unescape,
    events::{attributes::AttrError, attributes::Attribute, BytesStart, Event},
    name::{
        LocalName, Namespace, NamespaceError, NamespaceResolver, PrefixDeclaration, QName,
        ResolveResult,
    },
};
use thiserror::Error;

use crate::misc::Namespace as XmlNamespace;
use crate::xml::{trim_xml_whitespace, NamespacesShared, QName as ResolvedQName};

use super::{Error, ErrorKind, RawByteStr, Wildcard, XmlReader, XmlReaderSync};

/// Trait that defines the [`Deserializer`] for a type.
pub trait WithDeserializer: Sized {
    /// The deserializer to use for this type.
    type Deserializer: for<'de> Deserializer<'de, Self>;

    /// Names of the root elements the type can be read from.
    ///
    /// Any other root element is rejected, see [`AnyRoot`](super::AnyRoot) to
    /// avoid this. The name is not checked if the list is empty.
    const ROOT_NAMES: RootNames = &[];

    /// Initializes a new deserializer for the given `event` using the given `helper`.
    ///
    /// This is a shortcut for `Self::Deserializer::init()`.
    ///
    /// # Errors
    ///
    /// Forwards the errors from `Self::Deserializer::init()`;
    fn init<'de>(
        helper: &mut DeserializeHelper,
        event: Event<'de>,
    ) -> DeserializerResult<'de, Self> {
        Self::Deserializer::init(helper, event)
    }

    /// Initializes a new deserializer for the given `event`, the parent
    /// expects an element with the passed name.
    ///
    /// This is a shortcut for `Self::Deserializer::init_with_name()`.
    ///
    /// # Errors
    ///
    /// Forwards the errors from `Self::Deserializer::init_with_name()`;
    fn init_with_name<'de>(
        helper: &mut DeserializeHelper,
        event: Event<'de>,
        ns: Option<&[u8]>,
        name: &[u8],
    ) -> DeserializerResult<'de, Self> {
        Self::Deserializer::init_with_name(helper, event, ns, name)
    }

    /// Create a new default deserializer.
    ///
    /// If a type does not represent a element (for example a group type), it
    /// does not need to extract attribute information from an element, which
    /// means, that it's  deserializer may be constructed with default values.
    ///
    /// This is a shortcut for `Self::Deserializer::default()`.
    #[must_use]
    fn default_deserializer() -> Self::Deserializer
    where
        Self::Deserializer: Default,
    {
        Self::Deserializer::default()
    }

    /// Create a new default value by creating and default deserializer and
    /// finish it right after.
    ///
    /// # Errors
    ///
    /// Forwards errors from [`Deserializer::finish`].
    fn default_value(helper: &mut DeserializeHelper) -> Result<Self, Error>
    where
        Self::Deserializer: Default,
    {
        Self::default_deserializer().finish(helper)
    }
}

/// Names of root elements, as pairs of namespace and local name.
pub type RootNames = &'static [(Option<&'static [u8]>, &'static [u8])];

/// Trait that defines a deserializer that can be used to construct a type from a
/// XML [`Event`]s.
pub trait Deserializer<'de, T>: Debug + Sized
where
    T: WithDeserializer<Deserializer = Self>,
{
    /// Initializes a new deserializer from the passed `helper` and the initial `event`.
    ///
    /// # Errors
    ///
    /// Returns an [`struct@Error`] if the initialization of the deserializer failed.
    fn init(helper: &mut DeserializeHelper, event: Event<'de>) -> DeserializerResult<'de, T>;

    /// Initializes a new deserializer like [`init`](Self::init), but the
    /// parent tells the name of the element it expects.
    ///
    /// `ns` and `name` are the expected element name in the form of
    /// [`DeserializeHelper::check_start_tag_name`] (`ns = None` compares the
    /// local name only). Only the deserializers of dynamic types use the name
    /// to decide if they take the element, wrapper deserializers forward it
    /// to the deserializer they wrap, all others ignore it.
    ///
    /// # Errors
    ///
    /// Returns an [`struct@Error`] if the initialization of the deserializer failed.
    fn init_with_name(
        helper: &mut DeserializeHelper,
        event: Event<'de>,
        ns: Option<&[u8]>,
        name: &[u8],
    ) -> DeserializerResult<'de, T> {
        let _ = (ns, name);

        Self::init(helper, event)
    }

    /// Processes the next XML [`Event`].
    ///
    /// # Errors
    ///
    /// Returns an [`struct@Error`] if processing the event failed.
    fn next(self, helper: &mut DeserializeHelper, event: Event<'de>) -> DeserializerResult<'de, T>;

    /// Force the deserializer to finish.
    ///
    /// # Errors
    ///
    /// Returns an [`struct@Error`] if the deserializer could not finish.
    fn finish(self, helper: &mut DeserializeHelper) -> Result<T, Error>;

    /// Returns `true` if the passed start or empty tag is part of the content
    /// model of `T`, `false` if it is unknown. The default treats every tag as known.
    #[must_use]
    fn is_known_start_tag(helper: &DeserializeHelper, bytes: &BytesStart<'_>) -> bool {
        let _ = (helper, bytes);

        true
    }
}

/// Result type returned by the [`Deserializer`] trait.
pub type DeserializerResult<'a, T> = Result<DeserializerOutput<'a, T>, Error>;

/// Controls the flow of the deserializer
#[derive(Debug)]
pub enum ElementHandlerOutput<'a> {
    /// Continue with the deserialization
    Continue {
        /// Event to continue the deserialization process with.
        event: Event<'a>,

        /// Wether if any element is allowed for the current deserializer.
        allow_any: bool,
    },

    /// Break the deserialization
    Break {
        /// Instructions how to deal with a maybe unhandled event
        /// returned by the child deserializer .
        event: DeserializerEvent<'a>,

        /// Wether if any element is allowed for the current deserializer.
        allow_any: bool,
    },
}

impl<'a> ElementHandlerOutput<'a> {
    /// Create a [`Continue`](Self::Continue) instance.
    #[must_use]
    pub fn continue_(event: Event<'a>, allow_any: bool) -> Self {
        Self::Continue { event, allow_any }
    }

    /// Create a [`Break`](Self::Break) instance.
    #[must_use]
    pub fn break_(event: DeserializerEvent<'a>, allow_any: bool) -> Self {
        Self::Break { event, allow_any }
    }

    /// Create a [`Break`](Self::Break) instance that will return the passed
    /// `event` to the parent deserializers for further processing.
    #[must_use]
    pub fn return_to_parent(event: Event<'a>, allow_any: bool) -> Self {
        Self::break_(DeserializerEvent::Continue(event), allow_any)
    }

    /// Create a [`Break`](Self::Break) instance that will return the passed
    /// `event` to root of the deserialization process.
    #[must_use]
    pub fn return_to_root(event: DeserializerEvent<'a>, allow_any: bool) -> Self {
        Self::break_(event.into_break(), allow_any)
    }

    /// Create a [`Continue`](Self::Continue) instance if the passed `event` is
    /// a `Continue(Start)`, `Continue(Empty)`, or `Continue(End)`,
    /// a [`Break`](Self::Break) instance otherwise.
    #[must_use]
    pub fn from_event(event: DeserializerEvent<'a>, allow_any: bool) -> Self {
        match event {
            DeserializerEvent::Continue(
                event @ (Event::Start(_) | Event::Empty(_) | Event::End(_)),
            ) => Self::continue_(event, allow_any),
            event => Self::break_(event, allow_any),
        }
    }

    /// Create a [`Continue`](Self::Continue) instance if the passed `event` is
    /// a `Continue(End)`, a [`Break`](Self::Break) instance otherwise.
    #[must_use]
    pub fn from_event_end(event: DeserializerEvent<'a>, allow_any: bool) -> Self {
        match event {
            DeserializerEvent::Continue(event @ Event::End(_)) => Self::continue_(event, allow_any),
            DeserializerEvent::Continue(event) => Self::return_to_parent(event, allow_any),
            event => Self::break_(event, allow_any),
        }
    }

    /// Returns `true` if this is a [`Continue`](ElementHandlerOutput::Continue)
    /// that contains a [`Start`](Event::Start) or [`Empty`](Event::Empty) event,
    /// `false` otherwise.
    #[inline]
    #[must_use]
    pub fn is_continue_start_or_empty(&self) -> bool {
        matches!(
            self,
            Self::Continue {
                event: Event::Start(_) | Event::Empty(_),
                ..
            }
        )
    }
}

/// Type that is used to bundle the output of a [`Deserializer`] operation.
#[derive(Debug)]
pub struct DeserializerOutput<'a, T>
where
    T: WithDeserializer,
{
    /// Artifact produced by the deserializer.
    pub artifact: DeserializerArtifact<T>,

    /// Contains the processed event if it was not consumed by the deserializer.
    pub event: DeserializerEvent<'a>,

    /// Whether the deserializer allows other XML elements in the current state or not.
    /// If this is set to `true` and the `event` is not consumed, the event should
    /// be skipped. For [`Event::Start`] this would mean to skip the whole element
    /// until the corresponding [`Event::End`] is received.
    pub allow_any: bool,
}

/// Artifact that is returned by a [`Deserializer`].
///
/// This contains either the deserialized data or the deserializer itself.
#[derive(Debug)]
pub enum DeserializerArtifact<T>
where
    T: WithDeserializer,
{
    /// Is returned if the deserialization process is finished and not data was produced.
    None,

    /// Contains the actual type constructed by the deserializer, once the deserializer has
    /// finished it's construction.
    Data(T),

    /// Contains the deserializer after an operation on the deserializer has been executed.
    /// This will be returned if the deserialization of the type is not finished yet.
    Deserializer(T::Deserializer),
}

impl<T> DeserializerArtifact<T>
where
    T: WithDeserializer,
{
    /// Check if this is a [`DeserializerArtifact::None`].
    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    /// Create a new [`DeserializerArtifact`] instance from the passed `data`.
    ///
    /// If `data` is `Some` a [`DeserializerArtifact::Data`] is created. If it
    /// is a `None` a [`DeserializerArtifact::None`] is crated.
    pub fn from_data(data: Option<T>) -> Self {
        if let Some(data) = data {
            Self::Data(data)
        } else {
            Self::None
        }
    }

    /// Create a new [`DeserializerArtifact`] instance from the passed `deserializer`.
    ///
    /// If `data` is `Some` a [`DeserializerArtifact::Deserializer`] is created.
    /// If it is a `None` a [`DeserializerArtifact::None`] is crated.
    pub fn from_deserializer(deserializer: Option<T::Deserializer>) -> Self {
        if let Some(deserializer) = deserializer {
            Self::Deserializer(deserializer)
        } else {
            Self::None
        }
    }

    /// Split the deserializer artifact into two options.
    /// One for the data and one for the deserializer.
    #[inline]
    pub fn into_parts(self) -> (Option<T>, Option<T::Deserializer>) {
        match self {
            Self::None => (None, None),
            Self::Data(data) => (Some(data), None),
            Self::Deserializer(deserializer) => (None, Some(deserializer)),
        }
    }

    /// Maps the data or the deserializer to new types using the passed mappers.
    #[inline]
    pub fn map<F, G, X>(self, data_mapper: F, deserializer_mapper: G) -> DeserializerArtifact<X>
    where
        X: WithDeserializer,
        F: FnOnce(T) -> X,
        G: FnOnce(T::Deserializer) -> X::Deserializer,
    {
        match self {
            Self::None => DeserializerArtifact::None,
            Self::Data(data) => DeserializerArtifact::Data(data_mapper(data)),
            Self::Deserializer(deserializer) => {
                DeserializerArtifact::Deserializer(deserializer_mapper(deserializer))
            }
        }
    }
}

/// Indicates what to do with a event returned by a deserializer
#[derive(Debug)]
pub enum DeserializerEvent<'a> {
    /// The event was consumed by the deserializer, nothing to handle here.
    None,

    /// The event is handled and should be returned to the deserialization root
    /// for additional evaluation.
    Break(Event<'a>),

    /// The event was not consumed by the deserializer and may be processed again
    /// by any of it's parents.
    Continue(Event<'a>),
}

impl<'a> DeserializerEvent<'a> {
    /// Extract the event as `Option`.
    #[inline]
    #[must_use]
    pub fn into_event(self) -> Option<Event<'a>> {
        match self {
            Self::None => None,
            Self::Break(event) | Self::Continue(event) => Some(event),
        }
    }

    /// Return [`None`](DeserializerEvent::None) if the contained event is
    /// [`Text`](Event::Text) or [`CData`](Event::CData).
    #[must_use]
    pub fn drop_text(self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Break(Event::Text(_) | Event::CData(_)) => Self::None,
            Self::Continue(Event::Text(_) | Event::CData(_)) => Self::None,
            x => x,
        }
    }

    /// Converts a [`Continue`](DeserializerEvent::Continue) into a
    /// [`Break`](DeserializerEvent::Break).
    #[must_use]
    pub fn into_break(self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Break(event) => Self::Break(event),
            Self::Continue(event) => Self::Break(event),
        }
    }
}

/// Trait that could be implemented by types to support deserialization from XML
/// using the [`quick_xml`] crate.
///
/// Deserialization stops as soon as the root value is produced, leaving any
/// subsequent events in the reader for streaming or fragmented reads. To
/// validate a complete XML document up to [`Event::Eof`] and reject unexpected
/// trailing content, use [`DeserializeDocumentSync`] instead.
pub trait DeserializeSync<'de, R>: Sized
where
    R: XmlReaderSync<'de>,
{
    /// Error that is returned by the `deserialize` method.
    type Error;

    /// Deserialize the type from the passed `reader`.
    ///
    /// # Errors
    ///
    /// Will return a suitable error if the operation failed.
    fn deserialize(reader: &mut R) -> Result<Self, Self::Error>;
}

impl<'de, R, X> DeserializeSync<'de, R> for X
where
    R: XmlReaderSync<'de>,
    X: WithDeserializer,
{
    type Error = Error;

    fn deserialize(reader: &mut R) -> Result<Self, Self::Error> {
        DeserializeImpl::new(reader)
            .deserialize_sync()
            .map_err(|error| reader.extend_error(error))
    }
}

/// Trait that can be implemented by types to support whole-document
/// deserialization from XML using the [`quick_xml`] crate.
///
/// Unlike [`DeserializeSync`], which returns as soon as the root value is
/// produced, this trait drains any remaining events up to [`Event::Eof`] and
/// rejects trailing content other than XML whitespace, comments, and processing
/// instructions.
pub trait DeserializeDocumentSync<'de, R>: Sized
where
    R: XmlReaderSync<'de>,
{
    /// Error that is returned by the
    /// [`deserialize_document`](DeserializeDocumentSync::deserialize_document) method.
    type Error;

    /// Deserializes a complete XML document from the passed `reader`.
    ///
    /// After the root element finishes, any remaining events up to
    /// [`Event::Eof`] are validated to allow only XML whitespace, comments, and
    /// processing instructions.
    ///
    /// # Errors
    ///
    /// Will return a suitable error if the operation failed or if unexpected
    /// trailing content follows the root element.
    fn deserialize_document(reader: &mut R) -> Result<Self, Self::Error>;
}

impl<'de, R, X> DeserializeDocumentSync<'de, R> for X
where
    R: XmlReaderSync<'de>,
    X: WithDeserializer,
{
    type Error = Error;

    fn deserialize_document(reader: &mut R) -> Result<Self, Self::Error> {
        DeserializeImpl::new(reader)
            .deserialize_document_sync()
            .map_err(|error| reader.extend_error(error))
    }
}

/// Trait that could be implemented by types to support asynchronous
/// deserialization from XML using the [`quick_xml`] crate.
///
/// Deserialization stops as soon as the root value is produced, leaving any
/// subsequent events in the reader for streaming or fragmented reads. To
/// validate a complete XML document up to [`Event::Eof`] and reject unexpected
/// trailing content, use [`DeserializeDocumentAsync`] instead.
#[cfg(feature = "async")]
pub trait DeserializeAsync<'de, R>: Sized
where
    R: super::XmlReaderAsync<'de>,
{
    /// Future that is returned by the
    /// [`deserialize_async`](DeserializeAsync::deserialize_async) method.
    type Future<'x>: std::future::Future<Output = Result<Self, Self::Error>>
    where
        R: 'x,
        'de: 'x;

    /// Error that is returned by the future generated by the
    /// [`deserialize_async`](DeserializeAsync::deserialize_async) method.
    type Error;

    /// Asynchronously deserializes the type from the passed `reader`.
    fn deserialize_async<'x>(reader: &'x mut R) -> Self::Future<'x>
    where
        'de: 'x;
}

#[cfg(feature = "async")]
impl<'de, R, X> DeserializeAsync<'de, R> for X
where
    R: super::XmlReaderAsync<'de>,
    X: WithDeserializer,
{
    type Future<'x>
        = std::pin::Pin<Box<dyn std::future::Future<Output = Result<Self, Self::Error>> + 'x>>
    where
        R: 'x,
        'de: 'x;

    type Error = Error;

    fn deserialize_async<'x>(reader: &'x mut R) -> Self::Future<'x>
    where
        'de: 'x,
    {
        Box::pin(async move {
            DeserializeImpl::new(reader)
                .deserialize_async()
                .await
                .map_err(|error| reader.extend_error(error))
        })
    }
}

/// Trait that can be implemented by types to support asynchronous
/// whole-document deserialization from XML using the [`quick_xml`] crate.
///
/// Unlike [`DeserializeAsync`], which returns as soon as the root value is
/// produced, this trait drains any remaining events up to [`Event::Eof`] and
/// rejects trailing content other than XML whitespace, comments, and processing
/// instructions.
#[cfg(feature = "async")]
pub trait DeserializeDocumentAsync<'de, R>: Sized
where
    R: super::XmlReaderAsync<'de>,
{
    /// Future that is returned by the
    /// [`deserialize_document_async`](DeserializeDocumentAsync::deserialize_document_async)
    /// method.
    type Future<'x>: std::future::Future<Output = Result<Self, Self::Error>>
    where
        R: 'x,
        'de: 'x;

    /// Error that is returned by the future generated by the
    /// [`deserialize_document_async`](DeserializeDocumentAsync::deserialize_document_async)
    /// method.
    type Error;

    /// Asynchronously deserializes a complete XML document from the passed
    /// `reader`.
    ///
    /// After the root element finishes, any remaining events up to
    /// [`Event::Eof`] are validated to allow only XML whitespace, comments, and
    /// processing instructions.
    fn deserialize_document_async<'x>(reader: &'x mut R) -> Self::Future<'x>
    where
        'de: 'x;
}

#[cfg(feature = "async")]
impl<'de, R, X> DeserializeDocumentAsync<'de, R> for X
where
    R: super::XmlReaderAsync<'de>,
    X: WithDeserializer,
{
    type Future<'x>
        = std::pin::Pin<Box<dyn std::future::Future<Output = Result<Self, Self::Error>> + 'x>>
    where
        R: 'x,
        'de: 'x;

    type Error = Error;

    fn deserialize_document_async<'x>(reader: &'x mut R) -> Self::Future<'x>
    where
        'de: 'x,
    {
        Box::pin(async move {
            DeserializeImpl::new(reader)
                .deserialize_document_async()
                .await
                .map_err(|error| reader.extend_error(error))
        })
    }
}

/// Trait that could be implemented by types to support deserialization from
/// XML byte streams using the [`quick_xml`] crate.
///
/// This is usually implemented for simple types like numbers, strings or enums.
pub trait DeserializeBytes: Sized {
    /// Try to deserialize the type from bytes.
    ///
    /// This is used to deserialize the type from attributes or raw element
    /// content.
    ///
    /// # Errors
    ///
    /// Returns a suitable [`struct@Error`] if the deserialization was not successful.
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error>;

    /// Optimized version of [`deserialize_bytes`](Self::deserialize_bytes) that
    /// takes a string instead of a bytes slice.
    ///
    /// This is useful if previous checks on the string already did the UTF-8 conversion.
    ///
    /// # Errors
    ///
    /// Returns a suitable [`struct@Error`] if the deserialization was not successful.
    fn deserialize_str(helper: &mut DeserializeHelper, s: &str) -> Result<Self, Error> {
        Self::deserialize_bytes(helper, s.as_bytes())
    }
}

/// Error that is raised by the [`DeserializeBytes`] trait if the type implements
/// [`FromStr`], but the conversion from the string has failed.
#[derive(Debug, Error)]
#[error("Unable to deserialize value from string (value = {value}, error = {error})")]
pub struct DeserializeStrError<E> {
    /// Value that could not be parsed.
    pub value: String,

    /// Error forwarded from [`FromStr`].
    pub error: E,
}

impl DeserializeBytes for bool {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;

        Self::deserialize_str(helper, s)
    }

    fn deserialize_str(helper: &mut DeserializeHelper, s: &str) -> Result<Self, Error> {
        let _helper = helper;

        match trim_xml_whitespace(s) {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            _ => Err(ErrorKind::UnknownOrInvalidValue(s.as_bytes().to_owned().into()).into()),
        }
    }
}

impl WithDeserializerFromBytes for bool {}

/// Marker trait used to automatically implement [`DeserializeBytes`] for any
/// type that implements [`FromStr`]. Leading and trailing XML whitespace is
/// trimmed before [`deserialize_from_str`](Self::deserialize_from_str) is
/// called.
pub trait DeserializeBytesFromStr: FromStr {
    /// Parses a value from its XML string representation.
    ///
    /// By default this delegates directly to [`FromStr::from_str`].
    ///
    /// # Errors
    ///
    /// Returns a suitable [`struct@Error`] if parsing fails.
    fn deserialize_from_str(s: &str) -> Result<Self, Error>
    where
        Self::Err: std::error::Error + Send + Sync + 'static,
    {
        Self::from_str(s).map_err(|error| {
            Error::custom(DeserializeStrError {
                value: s.into(),
                error,
            })
        })
    }
}

impl<X> DeserializeBytes for X
where
    X: DeserializeBytesFromStr,
    X::Err: std::error::Error + Send + Sync + 'static,
{
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;

        Self::deserialize_str(helper, s)
    }

    fn deserialize_str(helper: &mut DeserializeHelper, s: &str) -> Result<Self, Error> {
        let _helper = helper;
        let trimmed = trim_xml_whitespace(s);

        X::deserialize_from_str(trimmed)
    }
}

impl DeserializeBytes for String {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;

        Self::deserialize_str(helper, s)
    }

    fn deserialize_str(helper: &mut DeserializeHelper, s: &str) -> Result<Self, Error> {
        let _helper = helper;

        Ok(s.to_owned())
    }
}

impl WithDeserializerFromBytes for String {}

impl DeserializeBytesFromStr for u8 {}
impl DeserializeBytesFromStr for u16 {}
impl DeserializeBytesFromStr for u32 {}
impl DeserializeBytesFromStr for u64 {}
impl DeserializeBytesFromStr for u128 {}
impl DeserializeBytesFromStr for usize {}

impl DeserializeBytesFromStr for i8 {}
impl DeserializeBytesFromStr for i16 {}
impl DeserializeBytesFromStr for i32 {}
impl DeserializeBytesFromStr for i64 {}
impl DeserializeBytesFromStr for i128 {}
impl DeserializeBytesFromStr for isize {}

macro_rules! impl_deserialize_float {
    ($ty:ty) => {
        impl DeserializeBytesFromStr for $ty {
            fn deserialize_from_str(s: &str) -> Result<Self, Error> {
                match s {
                    "INF" | "+INF" => Ok(Self::INFINITY),
                    "-INF" => Ok(Self::NEG_INFINITY),
                    "NaN" => Ok(Self::NAN),
                    _ => {
                        let unsigned = s.strip_prefix(['+', '-']).unwrap_or(s);
                        if !unsigned.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
                            return Err(ErrorKind::UnknownOrInvalidValue(
                                s.as_bytes().to_owned().into(),
                            )
                            .into());
                        }

                        Self::from_str(s).map_err(|error| {
                            Error::custom(DeserializeStrError {
                                value: s.into(),
                                error,
                            })
                        })
                    }
                }
            }
        }
    };
}

impl_deserialize_float!(f32);
impl_deserialize_float!(f64);

impl DeserializeBytesFromStr for NonZeroU8 {}
impl DeserializeBytesFromStr for NonZeroU16 {}
impl DeserializeBytesFromStr for NonZeroU32 {}
impl DeserializeBytesFromStr for NonZeroU64 {}
impl DeserializeBytesFromStr for NonZeroU128 {}
impl DeserializeBytesFromStr for NonZeroUsize {}

impl DeserializeBytesFromStr for NonZeroI8 {}
impl DeserializeBytesFromStr for NonZeroI16 {}
impl DeserializeBytesFromStr for NonZeroI32 {}
impl DeserializeBytesFromStr for NonZeroI64 {}
impl DeserializeBytesFromStr for NonZeroI128 {}
impl DeserializeBytesFromStr for NonZeroIsize {}

#[cfg(feature = "num")]
impl DeserializeBytesFromStr for num::BigInt {}

#[cfg(feature = "num")]
impl DeserializeBytesFromStr for num::BigUint {}

/// Marker trait used to automatically implement [`WithDeserializer`] for any
/// type that implements [`DeserializeBytes`].
pub trait WithDeserializerFromBytes: DeserializeBytes {
    /// Names of the root elements the type can be read from, see
    /// [`WithDeserializer::ROOT_NAMES`].
    const ROOT_NAMES: RootNames = &[];
}

impl<X> WithDeserializer for X
where
    X: WithDeserializerFromBytes + Debug,
{
    type Deserializer = ContentDeserializer<X>;

    const ROOT_NAMES: RootNames = <X as WithDeserializerFromBytes>::ROOT_NAMES;
}

impl<X> WithDeserializerFromBytes for X
where
    X: DeserializeBytesFromStr,
    X::Err: std::error::Error + Send + Sync + 'static,
{
}

/// Implements a [`Deserializer`] for any type that implements [`DeserializeBytes`].
#[derive(Debug)]
pub struct ContentDeserializer<T> {
    data: String,
    marker: PhantomData<T>,
}

impl<'de, T> Deserializer<'de, T> for ContentDeserializer<T>
where
    T: WithDeserializerFromBytes + Debug,
{
    fn init(helper: &mut DeserializeHelper, event: Event<'de>) -> DeserializerResult<'de, T> {
        match event {
            Event::Start(_) => Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(Self {
                    data: String::new(),
                    marker: PhantomData,
                }),
                event: DeserializerEvent::None,
                allow_any: false,
            }),
            Event::Empty(_) => {
                let data = T::deserialize_bytes(helper, &[])?;

                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(data),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            }
            event => Ok(DeserializerOutput {
                artifact: DeserializerArtifact::None,
                event: DeserializerEvent::Continue(event),
                allow_any: false,
            }),
        }
    }

    fn next(
        mut self,
        helper: &mut DeserializeHelper,
        event: Event<'de>,
    ) -> DeserializerResult<'de, T> {
        match event {
            Event::Text(x) => {
                let text = unescape(&x)?;
                self.data.push_str(&text);

                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            }
            Event::CData(x) => {
                self.data.push_str(&x);

                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            }
            Event::GeneralRef(x) => {
                let s = format!("&{};", &*x);
                let text = unescape(&s)?;
                self.data.push_str(&text);

                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            }
            Event::End(_) => {
                let data = self.finish(helper)?;

                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(data),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            }
            event @ (Event::Start(_) | Event::Empty(_)) => {
                Err(ErrorKind::UnexpectedEvent(event.into_owned()).into())
            }
            event => Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event: DeserializerEvent::Break(event),
                allow_any: false,
            }),
        }
    }

    fn finish(self, helper: &mut DeserializeHelper) -> Result<T, Error> {
        T::deserialize_bytes(helper, self.data.as_bytes())
    }
}

/// Helper that defines some useful methods needed for `quick_xml` deserialization.
///
/// Mainly used in [`Deserializer`] and [`DeserializeBytes`].
#[derive(Debug)]
pub struct DeserializeHelper {
    level: usize,
    resolver: NamespaceResolver,
    namespaces: Vec<(usize, Option<NamespacesShared<'static>>)>,
    pending_pop: bool,
}

impl DeserializeHelper {
    /// Resolves a [`QName`] in the current context of the parsed XML.
    ///
    /// For more details check [`quick_xml::name::NamespaceResolver::resolve`].
    #[must_use]
    pub fn resolve<'n>(
        &self,
        name: QName<'n>,
        attribute: bool,
    ) -> (ResolveResult<'_>, LocalName<'n>) {
        self.resolver.resolve(name, !attribute)
    }

    /// Creates a [`QName`](ResolvedQName) from the passed `raw` bytes and resolves its
    /// namespace in the current context of the parsed XML.
    ///
    /// The namespace stays unresolved if `raw` is not valid UTF-8.
    #[must_use]
    pub fn resolve_qname(&self, raw: &[u8]) -> ResolvedQName {
        let ns = from_utf8(raw)
            .ok()
            .and_then(|raw| match self.resolve(QName(raw), false).0 {
                ResolveResult::Unbound | ResolveResult::Unknown(_) => None,
                ResolveResult::Bound(ns) => Some(XmlNamespace::new(ns.0.as_bytes().to_owned())),
            });
        let qname = ResolvedQName::from_bytes(raw.to_owned());

        match ns {
            Some(ns) => qname.with_namespace(ns),
            None => qname,
        }
    }

    /// Gets a copy of the shared namespaces in the current context of the
    /// parsed XML.
    ///
    /// This may create the underlying [`Namespaces`](crate::xml::Namespaces)
    /// object, if it did not exist before.
    #[must_use]
    pub fn namespaces(&mut self) -> NamespacesShared<'static> {
        self.namespaces
            .last_mut()
            .map(|(_, x)| {
                let prefixes = self.resolver.bindings().map(|(decl, ns)| {
                    let key = match decl {
                        PrefixDeclaration::Named(x) => Cow::Owned(x.as_bytes().to_vec()),
                        PrefixDeclaration::Default => Cow::Borrowed(&b""[..]),
                    };
                    let value = Cow::Owned(ns.0.into());

                    (key, value)
                });

                x.get_or_insert_with(|| NamespacesShared::new(prefixes.collect()))
                    .clone()
            })
            .unwrap_or_default()
    }

    /// Helper function to convert and store an attribute from the XML event.
    ///
    /// Since attributes needs to be escaped this will convert the passed
    /// `value` bytes to a UTF-8 string, unescape it and then deserialize
    /// it using the [`DeserializeBytes::deserialize_str`] method.
    ///
    /// # Errors
    ///
    /// Returns an [`struct@Error`] with [`ErrorKind::DuplicateAttribute`] if `store`
    /// already contained a value.
    pub fn read_attrib<T>(
        &mut self,
        store: &mut Option<T>,
        name: &'static [u8],
        value: &str,
    ) -> Result<(), Error>
    where
        T: DeserializeBytes,
    {
        if store.is_some() {
            Err(ErrorKind::DuplicateAttribute(RawByteStr::from(name)))?;
        }

        let value = unescape(value)?;
        let value = T::deserialize_str(self, &value)?;

        *store = Some(value);

        Ok(())
    }

    /// Deserialize a list of values.
    ///
    /// # Errors
    ///
    /// Forwards the errors from [`DeserializeBytes::deserialize_bytes`].
    pub fn deserialize_list<T>(&mut self, bytes: &[u8]) -> Result<Vec<T>, Error>
    where
        T: DeserializeBytes,
    {
        let values = bytes
            .split(|b| matches!(*b, b' ' | b'\t' | b'\r' | b'\n'))
            .filter(|bytes| !bytes.is_empty())
            .map(|bytes| T::deserialize_bytes(self, bytes))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(values)
    }

    /// Deserialize a array of values.
    ///
    /// # Errors
    ///
    /// Returns an [`struct@Error`] with [`ErrorKind::InsufficientSize`] if the
    /// expected size of the array was not fulfilled or simply forwards the errors
    /// from [`DeserializeBytes::deserialize_bytes`].
    pub fn deserialize_arr<T, const N: usize>(&mut self, bytes: &[u8]) -> Result<[T; N], Error>
    where
        T: DeserializeBytes,
    {
        let parts = bytes
            .split(|b| matches!(*b, b' ' | b'\t' | b'\r' | b'\n'))
            .filter(|bytes| !bytes.is_empty())
            .map(|bytes| T::deserialize_bytes(self, bytes));
        let mut arr: [Option<T>; N] = std::array::from_fn(|_| None);
        let mut index = 0;

        for part in parts {
            if index >= N {
                return Err(Error::from(ErrorKind::InsufficientSize {
                    min: N,
                    max: Some(N),
                    actual: index,
                }));
            }

            arr[index] = Some(part?);

            index += 1;
        }

        if index < N {
            return Err(Error::from(ErrorKind::InsufficientSize {
                min: N,
                max: Some(N),
                actual: index,
            }));
        }

        Ok(arr.map(|x| x.unwrap()))
    }

    /// Returns an iterator that yields all attributes of the passed `bytes_start`
    /// object, except the `xmlns` attributes.
    pub fn filter_xmlns_attributes<'a>(
        &self,
        bytes_start: &'a BytesStart<'_>,
    ) -> impl Iterator<Item = Result<Attribute<'a>, AttrError>> {
        bytes_start.attributes().filter(|attrib| {
            let Ok(attrib) = attrib else {
                return true;
            };

            attrib.key.0 != "xmlns" && !attrib.key.0.starts_with("xmlns:")
        })
    }

    /// Raise the [`UnexpectedAttribute`](ErrorKind::UnexpectedAttribute) error
    /// for the passed `attrib`.
    ///
    /// # Errors
    ///
    /// Will always return the [`UnexpectedAttribute`](ErrorKind::UnexpectedAttribute)
    /// error.
    pub fn raise_unexpected_attrib(&self, attrib: &Attribute<'_>) -> Result<(), Error> {
        Err(ErrorKind::UnexpectedAttribute(RawByteStr::from_slice(
            attrib.key.into_inner().as_bytes(),
        )))?
    }

    /// Raises an [`UnexpectedAttribute`](ErrorKind::UnexpectedAttribute) error
    /// for the given attribute if it is not globally allowed (e.g., an XSI attribute).
    ///
    /// This method checks if the attribute is not globally allowed using
    /// [`is_globally_allowed_attrib`](DeserializeHelper::is_globally_allowed_attrib)
    /// and, if so, raises the error. Otherwise, it returns `Ok(())`.
    ///
    /// # Errors
    ///
    /// Returns [`UnexpectedAttribute`](ErrorKind::UnexpectedAttribute) if the
    /// attribute is not globally allowed.
    pub fn raise_unexpected_attrib_checked(&self, attrib: &Attribute<'_>) -> Result<(), Error> {
        if !self.is_globally_allowed_attrib(attrib) {
            self.raise_unexpected_attrib(attrib)?;
        }

        Ok(())
    }

    /// Returns `true` if the given attribute is a globally allowed XML Schema
    /// Instance (XSI) attribute, `false` otherwise.
    ///
    /// Specifically, this checks if the attribute is in the `xsi` namespace and
    /// has a local name of `schemaLocation`, `noNamespaceSchemaLocation`, `type`,
    /// or `nil`. These attributes are globally valid and do not need to be
    /// explicitly declared in the XML schema.
    #[must_use]
    pub fn is_globally_allowed_attrib(&self, attrib: &Attribute<'_>) -> bool {
        if let (ResolveResult::Bound(x), local) = self.resolve(attrib.key, true) {
            let local = local.into_inner();
            x.0.as_bytes() == &**crate::misc::Namespace::XSI
                && (local == "schemaLocation"
                    || local == "noNamespaceSchemaLocation"
                    || local == "type"
                    || local == "nil")
        } else {
            false
        }
    }

    /// Decides about a start or empty tag that the deserializer of `T` did not consume.
    ///
    /// The tag is handed back with `allow_any` set, so the driver skips the whole
    /// element. A tag that is part of the content model of `T` is an error, unless
    /// `allow_any` was already set.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorKind::UnexpectedEvent`] if the tag is known to `T` and
    /// `allow_any` is not set.
    pub fn decide_unknown_element<'de, T>(
        &self,
        event: DeserializerEvent<'de>,
        allow_any: bool,
    ) -> Result<(DeserializerEvent<'de>, bool), Error>
    where
        T: WithDeserializer,
        T::Deserializer: Deserializer<'de, T>,
    {
        match event {
            DeserializerEvent::Continue(ev @ (Event::Start(_) | Event::Empty(_)))
            | DeserializerEvent::Break(ev @ (Event::Start(_) | Event::Empty(_))) => {
                if let Event::Start(x) | Event::Empty(x) = &ev {
                    if !allow_any && T::Deserializer::is_known_start_tag(self, x) {
                        return Err(ErrorKind::UnexpectedEvent(ev.into_owned()).into());
                    }
                }

                Ok((DeserializerEvent::Break(ev), true))
            }
            event => Ok((event, allow_any)),
        }
    }

    /// Try to resolve the local name of the passed element qname and the expected namespace.
    ///
    /// Use this for element names and [`QName`] values (e.g. an `xsi:type` value).
    /// Checks if the passed [`QName`] `name` matches the expected namespace `ns`
    /// and returns the local name of it. A name without prefix is resolved in the
    /// default namespace, so it is accepted if that is `ns` or if no default
    /// namespace is in scope (also after `xmlns=\"\"`).
    #[must_use]
    pub fn resolve_element_local_name<'a>(&self, name: QName<'a>, ns: &[u8]) -> Option<&'a [u8]> {
        self.local_name_in(name, ns, false)
    }

    /// Try to resolve the local name of the passed attribute qname and the expected namespace.
    ///
    /// Checks if the passed [`QName`] `name` matches the expected namespace `ns`
    /// and returns the local name of it. A name without prefix is not in any
    /// namespace and is returned as is.
    #[must_use]
    pub fn resolve_attrib_local_name<'a>(&self, name: QName<'a>, ns: &[u8]) -> Option<&'a [u8]> {
        self.local_name_in(name, ns, true)
    }

    /// Try to resolve the local name of the passed qname and the expected namespace.
    ///
    /// Behaves like [`Self::resolve_attrib_local_name`].
    #[must_use]
    #[deprecated(
        note = "use `resolve_element_local_name` for element names or `resolve_attrib_local_name` for attribute names"
    )]
    pub fn resolve_local_name<'a>(&self, name: QName<'a>, ns: &[u8]) -> Option<&'a [u8]> {
        self.resolve_attrib_local_name(name, ns)
    }

    /// Try to extract the resolved tag name of either a [`Start`](Event::Start) or a
    /// [`Empty`](Event::Empty) event.
    #[must_use]
    pub fn check_start_tag_name(&self, event: &Event<'_>, ns: Option<&[u8]>, name: &[u8]) -> bool {
        let (Event::Start(x) | Event::Empty(x)) = event else {
            return false;
        };

        if let Some(ns) = ns {
            matches!(self.resolve_element_local_name(x.name(), ns), Some(x) if x == name)
        } else {
            x.name().local_name().into_inner().as_bytes() == name
        }
    }

    /// Try to initialize a deserializer for the given `event` if it is a start
    /// or empty tag that matches the passed `ns` and `name`.
    ///
    /// If the event does not match the expectations, the returned `DeserializerResult`
    /// will indicate continuation.
    ///
    /// # Errors
    ///
    /// Raises an error if the deserializer could not be initialized.
    #[inline]
    pub fn init_start_tag_deserializer<'a, T>(
        &mut self,
        event: Event<'a>,
        ns: Option<&[u8]>,
        name: &[u8],
        allow_any: bool,
    ) -> DeserializerResult<'a, T>
    where
        T: WithDeserializer,
    {
        if self.check_start_tag_name(&event, ns, name) {
            <T as WithDeserializer>::Deserializer::init(self, event)
        } else {
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::None,
                event: DeserializerEvent::Continue(event),
                allow_any,
            })
        }
    }

    /// Returns `true` if the element (or attribute) name is accepted by the
    /// passed `wildcard`.
    ///
    /// A name without prefix is only in a namespace if it is an element and a
    /// default namespace is in scope. A name with an unknown prefix is not
    /// accepted.
    #[must_use]
    pub fn matches_wildcard(&self, name: QName<'_>, attribute: bool, wildcard: &Wildcard) -> bool {
        let (ns, name) = self.resolve(name, attribute);
        let ns = match &ns {
            ResolveResult::Unbound => None,
            ResolveResult::Bound(ns) => Some(ns.0.as_bytes()),
            ResolveResult::Unknown(_) => return false,
        };

        wildcard.matches(ns, name.into_inner().as_bytes())
    }

    /// Returns `true` if `event` is a start or empty tag that is accepted by
    /// one of the passed `wildcards`, or if it is any other event.
    #[must_use]
    pub fn is_any_allowed(&self, event: &Event<'_>, wildcards: &[Wildcard]) -> bool {
        let (Event::Start(x) | Event::Empty(x)) = event else {
            return true;
        };

        wildcards
            .iter()
            .any(|wildcard| self.matches_wildcard(x.name(), false, wildcard))
    }

    /// Try to initialize a deserializer for a `xs:any` element.
    ///
    /// If the tag is not accepted by the `wildcard`, the returned
    /// `DeserializerResult` will indicate continuation.
    ///
    /// # Errors
    ///
    /// Raises an error if the deserializer could not be initialized.
    pub fn init_any_deserializer<'a, T>(
        &mut self,
        event: Event<'a>,
        wildcard: &Wildcard,
    ) -> DeserializerResult<'a, T>
    where
        T: WithDeserializer,
    {
        if self.is_any_allowed(&event, from_ref(wildcard)) {
            T::init(self, event)
        } else {
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::None,
                event: DeserializerEvent::Continue(event),
                allow_any: false,
            })
        }
    }

    /// Try to extract the type name of a dynamic type from the passed event.
    ///
    /// This method will try to extract the name of a dynamic type from
    /// [`Event::Start`] or [`Event::Empty`] by either using the explicit set name
    /// in the `type` attribute or by using the name of the xml tag.
    ///
    /// # Errors
    ///
    /// Raise an error if the attributes of the tag could not be resolved.
    pub fn get_dynamic_type_name<'a>(
        &self,
        event: &'a Event<'_>,
    ) -> Result<Option<Cow<'a, str>>, Error> {
        if let Some(name) = self.get_dynamic_type_from_attrib(event)? {
            return Ok(Some(name));
        }

        Ok(self.get_dynamic_type_from_tag(event))
    }

    /// Extract the type name of a dynamic type from the xml tag name of the
    /// passed event.
    ///
    /// This is used to dispatch dynamic types that are identified by the
    /// element name (e.g. substitution groups). Returns `None` if the event
    /// is not a [`Event::Start`] or [`Event::Empty`].
    #[must_use]
    pub fn get_dynamic_type_from_tag<'a>(&self, event: &'a Event<'_>) -> Option<Cow<'a, str>> {
        let (Event::Start(b) | Event::Empty(b)) = &event else {
            return None;
        };

        Some(Cow::Borrowed(b.name().0))
    }

    /// Extract the type name of a dynamic type from the `xsi:type` attribute of
    /// the passed event.
    ///
    /// This is used to dispatch dynamic types that are identified by their type
    /// (e.g. abstract types resolved via the `xsi:type` attribute). Returns
    /// `None` if the event is not a [`Event::Start`] or [`Event::Empty`], or if
    /// the tag does not carry a `xsi:type` attribute.
    ///
    /// # Errors
    ///
    /// Raise an error if the attributes of the tag could not be resolved.
    pub fn get_dynamic_type_from_attrib<'a>(
        &self,
        event: &'a Event<'_>,
    ) -> Result<Option<Cow<'a, str>>, Error> {
        let (Event::Start(b) | Event::Empty(b)) = &event else {
            return Ok(None);
        };

        self.get_dynamic_type_from_attrib_bytes(b)
    }

    /// Extract the type name of a dynamic type from the `xsi:type` attribute of
    /// the passed `BytesStart`.
    ///
    /// This is used to dispatch dynamic types that are identified by their type
    /// (e.g. abstract types resolved via the `xsi:type` attribute). Returns
    /// `None` if the tag does not carry a `xsi:type` attribute.
    ///
    /// # Errors
    ///
    /// Raise an error if the attributes of the tag could not be resolved.
    pub fn get_dynamic_type_from_attrib_bytes<'a>(
        &self,
        bytes: &'a BytesStart<'_>,
    ) -> Result<Option<Cow<'a, str>>, Error> {
        let attrib = bytes
            .attributes()
            .find(|attrib| {
                let Ok(attrib) = attrib else { return false };
                let (resolve, name) = self.resolve(attrib.key, true);
                matches!(
                    resolve,
                    ResolveResult::Unbound
                        | ResolveResult::Bound(Namespace(
                            "http://www.w3.org/2001/XMLSchema-instance"
                        ))
                ) && name.into_inner() == "type"
            })
            .transpose()?;

        Ok(attrib.map(|attrib| attrib.value))
    }

    /// Initializes a deserializer from the passed `event`.
    ///
    /// If the event is [`Start`](Event::Start) or [`Empty`](Event::Empty), the passed
    /// function `f` is called with the [`BytesStart`] from the event to initialize the actual
    /// deserializer.
    ///
    /// # Errors
    ///
    /// Forwards the errors from raised by `f`.
    pub fn init_deserializer_from_start_event<'a, T, F>(
        &mut self,
        event: Event<'a>,
        f: F,
    ) -> Result<DeserializerOutput<'a, T>, Error>
    where
        T: WithDeserializer,
        F: FnOnce(
            &mut Self,
            &BytesStart<'a>,
        ) -> Result<<T as WithDeserializer>::Deserializer, Error>,
    {
        match event {
            Event::Start(start) => {
                let deserializer = f(self, &start)?;

                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(deserializer),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            }
            Event::Empty(start) => {
                let deserializer = f(self, &start)?;
                let data = deserializer.finish(self)?;

                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(data),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            }
            event => Ok(DeserializerOutput {
                artifact: DeserializerArtifact::None,
                event: DeserializerEvent::Continue(event),
                allow_any: false,
            }),
        }
    }

    /// Try to extract the value from the storage type used by the deserializer.
    ///
    /// # Errors
    ///
    /// If the value is not valid a [`ErrorKind::MissingContent`] error is raised.
    #[inline]
    pub fn finish_content<T>(&self, value: Option<T>) -> Result<T, Error> {
        Ok(value.ok_or_else(|| ErrorKind::MissingContent)?)
    }

    /// Try to extract the value from the storage type used by the deserializer.
    ///
    /// # Errors
    ///
    /// If the value is not valid a [`ErrorKind::MissingElement`] error is raised.
    #[inline]
    pub fn finish_element<T>(&self, name: &'static str, value: Option<T>) -> Result<T, Error> {
        Ok(value.ok_or_else(|| ErrorKind::MissingElement(name.into()))?)
    }

    /// Try to extract the value from the storage type used by the deserializer
    /// or create a new default value.
    ///
    /// # Errors
    ///
    /// Forwards the error from the deserializer that is used to default construct
    /// a new value.
    #[inline]
    pub fn finish_default<T>(&mut self, value: Option<T>) -> Result<T, Error>
    where
        T: WithDeserializer,
        T::Deserializer: Default,
    {
        if let Some(value) = value {
            Ok(value)
        } else {
            T::default_value(self)
        }
    }

    /// Try to extract the value from the storage type used by the deserializer
    /// and checks it's bounds.
    ///
    /// # Errors
    ///
    /// If the value does not match the expected bounds a
    /// [`ErrorKind::InsufficientSize`] error is raised.
    #[inline]
    pub fn finish_vec<T>(
        &self,
        min: usize,
        max: Option<usize>,
        value: Vec<T>,
    ) -> Result<Vec<T>, Error> {
        if value.len() < min || matches!(max, Some(max) if value.len() > max) {
            return Err(ErrorKind::InsufficientSize {
                min,
                max,
                actual: value.len(),
            })?;
        }

        Ok(value)
    }

    /// Try to extract the value from the storage type used by the deserializer
    /// and fill it up with default constructed values until the lower bound is
    /// fulfilled.
    ///
    /// # Errors
    ///
    /// Forwards the error from the deserializer that is used to default construct
    /// a new value.
    #[inline]
    pub fn finish_vec_default<T>(&mut self, min: usize, mut value: Vec<T>) -> Result<Vec<T>, Error>
    where
        T: WithDeserializer,
        T::Deserializer: Default,
    {
        while value.len() < min {
            value.push(T::default_value(self)?);
        }

        Ok(value)
    }

    /// Try to extract the value from the storage type used by the deserializer,
    /// checks it's bounds and perform a conversion to the array.
    ///
    /// # Errors
    ///
    /// If the value does not match the expected bounds a
    /// [`ErrorKind::InsufficientSize`] error is raised.
    #[inline]
    pub fn finish_arr<T, const N: usize>(&self, value: Vec<T>) -> Result<[T; N], Error> {
        Ok(value
            .try_into()
            .map_err(|value: Vec<_>| ErrorKind::InsufficientSize {
                min: N,
                max: Some(N),
                actual: value.len(),
            })?)
    }

    /// Try to extract the value from the storage type used by the deserializer,
    /// fill it up with default constructed values until the lower bound is
    /// fulfilled and then convert it into an array.
    ///
    /// # Errors
    ///
    /// Forwards the error from the deserializer that is used to default construct
    /// a new value.
    #[inline]
    pub fn finish_arr_default<T, const N: usize>(&mut self, value: Vec<T>) -> Result<[T; N], Error>
    where
        T: WithDeserializer,
        T::Deserializer: Default,
    {
        let value = self.finish_vec_default(N, value)?;

        self.finish_arr(value)
    }

    fn local_name_in<'a>(&self, name: QName<'a>, ns: &[u8], attribute: bool) -> Option<&'a [u8]> {
        match self.resolve(name, attribute) {
            (ResolveResult::Unbound, local) => Some(local.into_inner().as_bytes()),
            (ResolveResult::Bound(x), local) if x.0.as_bytes() == ns => {
                Some(local.into_inner().as_bytes())
            }
            (_, _) => None,
        }
    }

    fn handle_event(&mut self, event: &Event<'_>) -> Result<(), NamespaceError> {
        if take(&mut self.pending_pop) {
            self.resolver.pop();

            self.level = self.level.saturating_sub(1);

            loop {
                let is_outdated = matches!(self.namespaces.last(), Some((last_level, _)) if *last_level > self.level);
                if is_outdated {
                    self.namespaces.pop();
                } else {
                    break;
                }
            }
        }

        match event {
            Event::Start(e) | Event::Empty(e) => {
                self.level += 1;

                for a in e.attributes().with_checks(false).flatten() {
                    if a.key.0.starts_with("xmlns") {
                        self.namespaces.push((self.level, None));

                        break;
                    }
                }

                self.resolver.push(e)?;
                self.pending_pop = matches!(event, Event::Empty(_));
            }
            Event::End(_) => {
                self.pending_pop = true;
            }
            _ => (),
        }

        Ok(())
    }
}

impl Default for DeserializeHelper {
    fn default() -> Self {
        Self {
            level: 0,
            resolver: NamespaceResolver::default(),
            namespaces: vec![(0, None)],
            pending_pop: false,
        }
    }
}

/* DeserializeImpl */

struct DeserializeImpl<'a, 'de, T, R>
where
    T: WithDeserializer,
{
    reader: &'a mut R,
    helper: DeserializeHelper,
    deserializer: Option<T::Deserializer>,
    skip_depth: Option<usize>,
    marker: PhantomData<&'de ()>,
}

impl<'a, 'de, T, R> DeserializeImpl<'a, 'de, T, R>
where
    T: WithDeserializer,
    R: XmlReader,
{
    fn new(reader: &'a mut R) -> Self {
        Self {
            reader,
            helper: DeserializeHelper::default(),
            deserializer: None,
            skip_depth: None,
            marker: PhantomData,
        }
    }

    fn handle_event(&mut self, event: Event<'de>) -> Result<Option<T>, Error> {
        self.helper
            .handle_event(&event)
            .map_err(QuickXmlError::from)?;

        let Some(event) = self.handle_skip(event) else {
            return Ok(None);
        };

        let ret = match self.deserializer.take() {
            None => {
                self.check_root_name(&event)?;

                T::Deserializer::init(&mut self.helper, event)
            }
            Some(b) => b.next(&mut self.helper, event),
        };

        let DeserializerOutput {
            artifact,
            event,
            allow_any,
        } = ret?;

        let (data, deserializer) = artifact.into_parts();

        self.deserializer = deserializer;

        match event.into_event() {
            None
            | Some(
                Event::Decl(_)
                | Event::Comment(_)
                | Event::DocType(_)
                | Event::GeneralRef(_)
                | Event::PI(_),
            ) => (),
            Some(event) if allow_any && !matches!(event, Event::Eof) => {
                if matches!(event, Event::Start(_)) {
                    self.skip_depth = Some(1);
                }
            }
            Some(Event::Text(text)) if text.trim().is_empty() => (),
            Some(event) => return Err(ErrorKind::UnexpectedEvent(event.into_owned()).into()),
        }

        Ok(data)
    }

    fn check_root_name(&self, event: &Event<'_>) -> Result<(), Error> {
        let (Event::Start(x) | Event::Empty(x)) = event else {
            return Ok(());
        };

        let names = T::ROOT_NAMES;
        let is_expected = names.is_empty()
            || names
                .iter()
                .any(|(ns, name)| self.helper.check_start_tag_name(event, *ns, name));

        if is_expected {
            Ok(())
        } else {
            let name = RawByteStr::from_slice(x.name().0.as_bytes());

            Err(ErrorKind::UnexpectedElement(name).into())
        }
    }

    fn handle_skip(&mut self, event: Event<'de>) -> Option<Event<'de>> {
        let Some(skip_depth) = self.skip_depth.as_mut() else {
            return Some(event);
        };

        match event {
            Event::Start(_) => *skip_depth += 1,
            Event::End(_) if *skip_depth == 1 => {
                self.skip_depth = None;

                return None;
            }
            Event::End(_) => *skip_depth -= 1,
            Event::Eof => return Some(Event::Eof),
            _ => (),
        }

        None
    }

    fn handle_trailing_event(event: Event<'_>) -> Result<bool, Error> {
        match event {
            Event::Eof => Ok(true),
            Event::Comment(_) | Event::PI(_) => Ok(false),
            Event::Text(text)
                if text
                    .bytes()
                    .all(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n')) =>
            {
                Ok(false)
            }
            event => Err(ErrorKind::UnexpectedEvent(event.into_owned()).into()),
        }
    }
}

impl<'de, T, R> DeserializeImpl<'_, 'de, T, R>
where
    T: WithDeserializer,
    R: XmlReaderSync<'de>,
{
    fn read_root_sync(&mut self) -> Result<(T, bool), Error> {
        loop {
            let event = self.reader.read_event()?;
            let is_eof = matches!(event, Event::Eof);

            if let Some(data) = self.handle_event(event)? {
                return Ok((data, is_eof));
            }
        }
    }

    fn deserialize_sync(&mut self) -> Result<T, Error> {
        let (data, _) = self.read_root_sync()?;

        Ok(data)
    }

    fn deserialize_document_sync(&mut self) -> Result<T, Error> {
        let (data, saw_eof) = self.read_root_sync()?;

        if !saw_eof {
            loop {
                let event = self.reader.read_event()?;

                if Self::handle_trailing_event(event)? {
                    break;
                }
            }
        }

        Ok(data)
    }
}
#[cfg(feature = "async")]
impl<'de, T, R> DeserializeImpl<'_, 'de, T, R>
where
    T: WithDeserializer,
    R: super::XmlReaderAsync<'de>,
{
    async fn read_root_async(&mut self) -> Result<(T, bool), Error> {
        loop {
            let event = self.reader.read_event_async().await?;
            let is_eof = matches!(event, Event::Eof);

            if let Some(data) = self.handle_event(event)? {
                return Ok((data, is_eof));
            }
        }
    }

    async fn deserialize_async(&mut self) -> Result<T, Error> {
        let (data, _) = self.read_root_async().await?;

        Ok(data)
    }

    async fn deserialize_document_async(&mut self) -> Result<T, Error> {
        let (data, saw_eof) = self.read_root_async().await?;

        if !saw_eof {
            loop {
                let event = self.reader.read_event_async().await?;

                if Self::handle_trailing_event(event)? {
                    break;
                }
            }
        }

        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use quick_xml::events::BytesEnd;

    use super::*;

    #[derive(Debug)]
    struct Marker;

    #[derive(Debug, Default)]
    struct MarkerDeserializer;

    impl WithDeserializer for Marker {
        type Deserializer = MarkerDeserializer;
    }

    impl<'de> Deserializer<'de, Marker> for MarkerDeserializer {
        fn init(
            _helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, Marker> {
            Err(ErrorKind::UnexpectedEvent(event.into_owned()).into())
        }

        fn next(
            self,
            _helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, Marker> {
            Err(ErrorKind::UnexpectedEvent(event.into_owned()).into())
        }

        fn finish(self, _helper: &mut DeserializeHelper) -> Result<Marker, Error> {
            Ok(Marker)
        }

        fn is_known_start_tag(_helper: &DeserializeHelper, bytes: &BytesStart<'_>) -> bool {
            bytes.name().local_name().as_ref() == "known"
        }
    }

    fn decide(
        event: DeserializerEvent<'_>,
        allow_any: bool,
    ) -> Result<(DeserializerEvent<'_>, bool), Error> {
        DeserializeHelper::default().decide_unknown_element::<Marker>(event, allow_any)
    }

    #[test]
    fn decide_unknown_element_breaks_with_allow_any_for_unknown_tag() {
        for event in [
            DeserializerEvent::Continue(Event::Start(BytesStart::new("other"))),
            DeserializerEvent::Break(Event::Empty(BytesStart::new("other"))),
        ] {
            let (event, allow_any) = decide(event, false).unwrap();

            assert!(matches!(event, DeserializerEvent::Break(_)));
            assert!(allow_any);
        }
    }

    #[test]
    fn decide_unknown_element_rejects_known_tag() {
        for event in [
            DeserializerEvent::Continue(Event::Start(BytesStart::new("known"))),
            DeserializerEvent::Break(Event::Empty(BytesStart::new("known"))),
        ] {
            let err = decide(event, false).unwrap_err();

            assert!(matches!(err.kind, ErrorKind::UnexpectedEvent(_)), "{err:?}");
        }
    }

    #[test]
    fn decide_unknown_element_breaks_any_tag_if_any_is_allowed() {
        for event in [
            DeserializerEvent::Continue(Event::Start(BytesStart::new("known"))),
            DeserializerEvent::Continue(Event::Empty(BytesStart::new("other"))),
        ] {
            let (event, allow_any) = decide(event, true).unwrap();

            assert!(matches!(event, DeserializerEvent::Break(_)));
            assert!(allow_any);
        }
    }

    #[test]
    fn decide_unknown_element_keeps_everything_else() {
        let (event, allow_any) = decide(
            DeserializerEvent::Break(Event::Start(BytesStart::new("known"))),
            true,
        )
        .unwrap();
        assert!(matches!(event, DeserializerEvent::Break(Event::Start(_))));
        assert!(allow_any);

        let (event, allow_any) = decide(
            DeserializerEvent::Continue(Event::End(BytesEnd::new("other"))),
            false,
        )
        .unwrap();
        assert!(matches!(event, DeserializerEvent::Continue(Event::End(_))));
        assert!(!allow_any);
    }

    #[test]
    fn content_deserializer_rejects_child_elements() {
        let mut helper = DeserializeHelper::default();

        for event in [
            Event::Start(BytesStart::new("child")),
            Event::Empty(BytesStart::new("child")),
        ] {
            let output = ContentDeserializer::<String>::init(
                &mut helper,
                Event::Start(BytesStart::new("outer")),
            )
            .unwrap();
            let DeserializerArtifact::Deserializer(deserializer) = output.artifact else {
                panic!("expected a deserializer");
            };

            let err = deserializer.next(&mut helper, event).unwrap_err();

            assert!(matches!(err.kind, ErrorKind::UnexpectedEvent(_)), "{err:?}");
        }
    }

    #[test]
    fn init_with_name_ignores_the_name_of_a_plain_deserializer() {
        let mut helper = DeserializeHelper::default();

        // Success: a start tag is taken whatever name is expected.
        for (ns, name) in [(None, &b"other"[..]), (Some(&b"T"[..]), &b"outer"[..])] {
            let named = ContentDeserializer::<String>::init_with_name(
                &mut helper,
                Event::Start(BytesStart::new("outer")),
                ns,
                name,
            )
            .unwrap();

            assert!(matches!(
                named.artifact,
                DeserializerArtifact::Deserializer(_)
            ));
            assert!(matches!(named.event, DeserializerEvent::None));
        }

        // Failure: the error of `init` is returned unchanged.
        let err = <Marker as WithDeserializer>::init_with_name(
            &mut helper,
            Event::Start(BytesStart::new("known")),
            Some(b"T"),
            b"known",
        )
        .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::UnexpectedEvent(_)), "{err:?}");
    }

    /// Builds a helper that has seen the given start tags (`"name attrs"`).
    fn helper_in(tags: &[&str]) -> DeserializeHelper {
        let mut helper = DeserializeHelper::default();
        for tag in tags {
            let name_len = tag.find(' ').unwrap_or(tag.len());
            let event = Event::Start(BytesStart::from_content(*tag, name_len));
            helper.handle_event(&event).unwrap();
        }
        helper
    }

    fn element(tags: &[&str], name: &str) -> Option<Vec<u8>> {
        let helper = helper_in(tags);

        helper
            .resolve_element_local_name(QName(name), b"T")
            .map(<[u8]>::to_vec)
    }

    fn attrib(tags: &[&str], name: &str) -> Option<Vec<u8>> {
        let helper = helper_in(tags);

        helper
            .resolve_attrib_local_name(QName(name), b"T")
            .map(<[u8]>::to_vec)
    }

    #[test]
    #[expect(deprecated)]
    fn resolve_local_name_forwards_to_attrib() {
        let tags = ["r xmlns:p=\"T\" xmlns:q=\"O\" xmlns=\"O\""];

        for name in ["a", "p:a", "q:a", "u:a"] {
            let helper = helper_in(&tags);

            assert_eq!(
                helper.resolve_local_name(QName(name), b"T"),
                helper.resolve_attrib_local_name(QName(name), b"T"),
                "{name}"
            );
        }
    }

    #[test]
    fn resolve_element_local_name_uses_default_namespace() {
        assert_eq!(element(&["r xmlns=\"T\""], "a"), Some(b"a".to_vec()));
        assert_eq!(element(&["r xmlns=\"O\""], "a"), None);
    }

    #[test]
    fn resolve_element_local_name_is_lenient_without_namespace() {
        assert_eq!(element(&[], "a"), Some(b"a".to_vec()));
        assert_eq!(element(&["r xmlns:x=\"O\""], "a"), Some(b"a".to_vec()));
        assert_eq!(
            element(&["r xmlns=\"T\"", "a xmlns=\"\""], "a"),
            Some(b"a".to_vec())
        );
    }

    #[test]
    fn resolve_element_local_name_prefixed() {
        let tags = ["r xmlns:p=\"T\" xmlns:q=\"O\" xmlns=\"O\""];

        assert_eq!(element(&tags, "p:a"), Some(b"a".to_vec()));
        assert_eq!(element(&tags, "q:a"), None);
        assert_eq!(element(&tags, "u:a"), None);
        assert_eq!(element(&[], "u:a"), None);
    }

    #[test]
    fn resolve_attrib_local_name_ignores_default_namespace() {
        assert_eq!(attrib(&["r xmlns=\"O\""], "a"), Some(b"a".to_vec()));
        assert_eq!(attrib(&["r xmlns=\"T\""], "a"), Some(b"a".to_vec()));
        assert_eq!(attrib(&[], "a"), Some(b"a".to_vec()));
    }

    #[test]
    fn resolve_attrib_local_name_prefixed() {
        let tags = ["r xmlns:p=\"T\" xmlns:q=\"O\""];

        assert_eq!(attrib(&tags, "p:a"), Some(b"a".to_vec()));
        assert_eq!(attrib(&tags, "q:a"), None);
        assert_eq!(attrib(&tags, "u:a"), None);
    }

    #[test]
    fn check_start_tag_name_uses_default_namespace() {
        fn tag(t: &str) -> Event<'_> {
            Event::Start(BytesStart::from_content(t, 1))
        }

        let mut helper = helper_in(&["r xmlns=\"O\""]);
        helper.handle_event(&tag("a")).unwrap();

        assert!(!helper.check_start_tag_name(&tag("a"), Some(b"T"), b"a"));
        assert!(helper.check_start_tag_name(&tag("a"), Some(b"O"), b"a"));
        assert!(helper.check_start_tag_name(&tag("a"), None, b"a"));
    }

    #[test]
    fn deserialize_list_collapses_xml_whitespace() {
        let mut helper = DeserializeHelper::default();

        assert_eq!(
            helper.deserialize_list::<String>(b"").unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            helper.deserialize_list::<String>(b"  \t\r\n  ").unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            helper
                .deserialize_list::<String>(b"  a   b\t\r\n  c  ")
                .unwrap(),
            vec!["a", "b", "c"]
        );
        assert_eq!(
            helper
                .deserialize_list::<i32>(b"  1  \t\n  2   3 ")
                .unwrap(),
            vec![1, 2, 3]
        );
    }

    #[test]
    fn deserialize_arr_collapses_xml_whitespace() {
        let mut helper = DeserializeHelper::default();

        assert_eq!(
            helper.deserialize_arr::<String, 0>(b"  \t\r\n ").unwrap(),
            Vec::<String>::new().as_slice()
        );
        assert_eq!(
            helper
                .deserialize_arr::<String, 3>(b"  a   b\t\n  c  ")
                .unwrap(),
            ["a", "b", "c"]
        );
        assert_eq!(
            helper
                .deserialize_arr::<i32, 2>(b" 10  \r\n\t  20 ")
                .unwrap(),
            [10, 20]
        );
        let err = helper.deserialize_arr::<i32, 2>(b"   ").unwrap_err();
        assert!(
            matches!(
                err.kind,
                ErrorKind::InsufficientSize {
                    min: 2,
                    max: Some(2),
                    actual: 0,
                }
            ),
            "unexpected error: {err:?}"
        );
    }

    #[test]
    fn finish_vec_enforces_min_and_max_bounds() {
        let helper = DeserializeHelper::default();

        assert_eq!(
            helper.finish_vec(2, Some(3), vec![1, 2]).unwrap(),
            vec![1, 2]
        );
        assert_eq!(
            helper.finish_vec(2, Some(3), vec![1, 2, 3]).unwrap(),
            vec![1, 2, 3]
        );
        assert_eq!(helper.finish_vec(1, None, vec![1]).unwrap(), vec![1]);

        let err = helper.finish_vec(2, Some(3), vec![1]).unwrap_err();
        assert!(
            matches!(
                err.kind,
                ErrorKind::InsufficientSize {
                    min: 2,
                    max: Some(3),
                    actual: 1,
                }
            ),
            "unexpected error: {err:?}"
        );

        let err = helper.finish_vec(2, Some(3), vec![1, 2, 3, 4]).unwrap_err();
        assert!(
            matches!(
                err.kind,
                ErrorKind::InsufficientSize {
                    min: 2,
                    max: Some(3),
                    actual: 4,
                }
            ),
            "unexpected error: {err:?}"
        );

        let err = helper.finish_vec::<i32>(1, None, vec![]).unwrap_err();
        assert!(
            matches!(
                err.kind,
                ErrorKind::InsufficientSize {
                    min: 1,
                    max: None,
                    actual: 0,
                }
            ),
            "unexpected error: {err:?}"
        );
    }

    #[test]
    fn finish_arr_default_rejects_excess_items() {
        let mut helper = DeserializeHelper::default();

        let err = helper
            .finish_arr_default::<Marker, 2>(vec![Marker, Marker, Marker])
            .unwrap_err();
        assert!(
            matches!(
                err.kind,
                ErrorKind::InsufficientSize {
                    min: 2,
                    max: Some(2),
                    actual: 3,
                }
            ),
            "unexpected error: {err:?}"
        );
    }

    #[derive(Debug)]
    struct EofRoot;

    #[derive(Debug)]
    struct EofRootDeserializer;

    impl WithDeserializer for EofRoot {
        type Deserializer = EofRootDeserializer;
    }

    impl<'de> Deserializer<'de, EofRoot> for EofRootDeserializer {
        fn init(
            _helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, EofRoot> {
            match event {
                Event::Eof => Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(EofRoot),
                    event: DeserializerEvent::None,
                    allow_any: false,
                }),
                _ => Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(Self),
                    event: DeserializerEvent::None,
                    allow_any: false,
                }),
            }
        }

        fn next(
            self,
            _helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, EofRoot> {
            match event {
                Event::Eof => Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(EofRoot),
                    event: DeserializerEvent::None,
                    allow_any: false,
                }),
                _ => Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::None,
                    allow_any: false,
                }),
            }
        }

        fn finish(self, _helper: &mut DeserializeHelper) -> Result<EofRoot, Error> {
            Ok(EofRoot)
        }
    }

    struct EofOnceReader<'a> {
        inner: super::super::SliceReader<'a>,
        eof_seen: bool,
    }

    impl<'a> EofOnceReader<'a> {
        fn new(s: &'a str) -> Self {
            Self {
                inner: super::super::SliceReader::new(s),
                eof_seen: false,
            }
        }
    }

    impl XmlReader for EofOnceReader<'_> {
        fn extend_error(&self, error: Error) -> Error {
            self.inner.extend_error(error)
        }
    }

    impl<'a> XmlReaderSync<'a> for EofOnceReader<'a> {
        fn read_event(&mut self) -> Result<Event<'a>, Error> {
            let event = self.inner.read_event()?;
            if matches!(event, Event::Eof) {
                assert!(
                    !std::mem::replace(&mut self.eof_seen, true),
                    "read past the end"
                );
            }
            Ok(event)
        }
    }

    #[cfg(feature = "async")]
    impl<'a> super::super::XmlReaderAsync<'a> for EofOnceReader<'a> {
        type ReadEventFut<'x>
            = std::future::Ready<Result<Event<'a>, Error>>
        where
            Self: 'x;

        fn read_event_async(&mut self) -> Self::ReadEventFut<'_> {
            std::future::ready(self.read_event())
        }
    }

    #[test]
    fn deserialize_document_sync_validates_trailing_events() {
        use super::super::SliceReader;

        for xml in [
            "<root>ok</root>",
            "<?xml version=\"1.0\"?><!-- pre --><root>ok</root>",
            "<root>ok</root> \t\r\n",
            "<root>ok</root><!-- comment --><?pi target?>\n",
        ] {
            let value = String::deserialize_document(&mut SliceReader::new(xml)).unwrap();
            assert_eq!(value, "ok", "input: {xml:?}");
        }

        for xml in [
            "<root>ok</root><extra/>",
            "<root>ok</root><extra></extra>",
            "<root>ok</root>trailing",
            "<root>ok</root>\u{00A0}",
            "<root>ok</root><![CDATA[x]]>",
            "<root>ok</root><?xml version=\"1.0\"?>",
            "<root>ok</root><!DOCTYPE root>",
            "<root>ok</root>&amp;",
        ] {
            let err = String::deserialize_document(&mut SliceReader::new(xml)).unwrap_err();
            assert!(
                matches!(err.kind, ErrorKind::UnexpectedEvent(_)),
                "input {xml:?}: unexpected error {err:?}"
            );
            assert!(
                err.position.is_some(),
                "input {xml:?}: missing error position"
            );
        }
    }

    #[test]
    fn deserialize_sync_preserves_fragment_reads() {
        use super::super::SliceReader;

        let xml = "<item>first</item><item>second</item>";
        let mut reader = SliceReader::new(xml);

        assert_eq!(String::deserialize(&mut reader).unwrap(), "first");
        assert_eq!(String::deserialize(&mut reader).unwrap(), "second");

        let err = String::deserialize_document(&mut SliceReader::new(xml)).unwrap_err();
        assert!(
            matches!(err.kind, ErrorKind::UnexpectedEvent(_)),
            "unexpected error: {err:?}"
        );
    }

    #[test]
    fn deserialize_document_sync_does_not_reread_after_eof() {
        for xml in ["<a/>", ""] {
            let mut reader = EofOnceReader::new(xml);
            EofRoot::deserialize_document(&mut reader).unwrap();
            assert!(reader.eof_seen, "input {xml:?}: expected EOF");
        }
    }

    #[test]
    fn manual_deserialize_sync_impl_unaffected() {
        use super::super::SliceReader;

        #[derive(Debug, PartialEq, Eq)]
        struct ManualRoot(usize);

        impl<'de, R> DeserializeSync<'de, R> for ManualRoot
        where
            R: XmlReaderSync<'de>,
        {
            type Error = Error;

            fn deserialize(reader: &mut R) -> Result<Self, Self::Error> {
                let mut count = 0;
                while !matches!(reader.read_event()?, Event::Eof) {
                    count += 1;
                }
                Ok(Self(count))
            }
        }

        let mut reader = SliceReader::new("<a/>");
        assert_eq!(ManualRoot::deserialize(&mut reader).unwrap(), ManualRoot(1));
    }

    #[cfg(feature = "async")]
    #[test]
    fn deserialize_document_async_validates_trailing_events() {
        use futures::executor::block_on;

        use super::super::SliceReader;

        block_on(async {
            for xml in [
                "<root>ok</root>",
                "<?xml version=\"1.0\"?><root>ok</root> <!-- comment --> <?pi data?> \r\n",
            ] {
                let value = String::deserialize_document_async(&mut SliceReader::new(xml))
                    .await
                    .unwrap();
                assert_eq!(value, "ok", "input: {xml:?}");
            }

            for xml in [
                "<root>ok</root><extra/>",
                "<root>ok</root>trailing",
                "<root>ok</root>\u{00A0}",
                "<root>ok</root><![CDATA[x]]>",
                "<root>ok</root><?xml version=\"1.0\"?>",
                "<root>ok</root><!DOCTYPE root>",
                "<root>ok</root>&amp;",
            ] {
                let err = String::deserialize_document_async(&mut SliceReader::new(xml))
                    .await
                    .unwrap_err();
                assert!(
                    matches!(err.kind, ErrorKind::UnexpectedEvent(_)),
                    "input {xml:?}: unexpected error {err:?}"
                );
                assert!(
                    err.position.is_some(),
                    "input {xml:?}: missing error position"
                );
            }
        });
    }

    #[cfg(feature = "async")]
    #[test]
    fn deserialize_async_preserves_fragment_reads() {
        use futures::executor::block_on;

        use super::super::SliceReader;

        block_on(async {
            let xml = "<item>first</item><item>second</item>";
            let mut reader = SliceReader::new(xml);

            assert_eq!(
                String::deserialize_async(&mut reader).await.unwrap(),
                "first"
            );
            assert_eq!(
                String::deserialize_async(&mut reader).await.unwrap(),
                "second"
            );

            let err = String::deserialize_document_async(&mut SliceReader::new(xml))
                .await
                .unwrap_err();
            assert!(
                matches!(err.kind, ErrorKind::UnexpectedEvent(_)),
                "unexpected error: {err:?}"
            );
        });
    }

    #[cfg(feature = "async")]
    #[test]
    fn deserialize_document_async_does_not_reread_after_eof() {
        use futures::executor::block_on;

        block_on(async {
            for xml in ["<a/>", ""] {
                let mut reader = EofOnceReader::new(xml);
                EofRoot::deserialize_document_async(&mut reader)
                    .await
                    .unwrap();
                assert!(reader.eof_seen, "input {xml:?}: expected EOF");
            }
        });
    }

    #[test]
    fn float_deserialize_enforces_xsd_lexical_space() {
        fn assert_marker<T: DeserializeBytesFromStr>() {}
        assert_marker::<f32>();
        assert_marker::<f64>();

        let mut helper = DeserializeHelper::default();

        let v = f32::deserialize_str(&mut helper, "INF").unwrap();
        assert!(v.is_infinite() && v.is_sign_positive());
        let v = f32::deserialize_str(&mut helper, "+INF").unwrap();
        assert!(v.is_infinite() && v.is_sign_positive());
        let v = f32::deserialize_str(&mut helper, "-INF").unwrap();
        assert!(v.is_infinite() && v.is_sign_negative());
        assert!(f32::deserialize_str(&mut helper, "NaN").unwrap().is_nan());
        let v = f32::deserialize_str(&mut helper, " \t+INF\r\n ").unwrap();
        assert!(v.is_infinite() && v.is_sign_positive());

        let v = f64::deserialize_str(&mut helper, "INF").unwrap();
        assert!(v.is_infinite() && v.is_sign_positive());
        let v = f64::deserialize_str(&mut helper, "+INF").unwrap();
        assert!(v.is_infinite() && v.is_sign_positive());
        let v = f64::deserialize_str(&mut helper, "-INF").unwrap();
        assert!(v.is_infinite() && v.is_sign_negative());
        assert!(f64::deserialize_str(&mut helper, "NaN").unwrap().is_nan());
        let v = f64::deserialize_str(&mut helper, "1e1000").unwrap();
        assert!(v.is_infinite() && v.is_sign_positive());
        assert!((f64::deserialize_str(&mut helper, "+.5e1").unwrap() - 5.0).abs() < f64::EPSILON);

        for bad in [
            "inf",
            "-inf",
            "+inf",
            "infinity",
            "Infinity",
            "-Infinity",
            "nan",
            "NAN",
            "+NaN",
            "-NaN",
            "\x0c1.0",
            "",
            "   ",
            ".",
        ] {
            assert!(
                f32::deserialize_str(&mut helper, bad).is_err(),
                "f32 accepted {bad:?}"
            );
            assert!(
                f64::deserialize_str(&mut helper, bad).is_err(),
                "f64 accepted {bad:?}"
            );
        }
    }

    #[test]
    fn bool_deserialize_enforces_xsd_lexical_space() {
        let mut helper = DeserializeHelper::default();

        for (raw, expected) in [
            (&b"true"[..], true),
            (b"1", true),
            (b"false", false),
            (b"0", false),
            (b" \ttrue\r\n ", true),
            (b"\n 0 \t", false),
        ] {
            assert_eq!(
                bool::deserialize_bytes(&mut helper, raw).unwrap(),
                expected,
                "{raw:?}"
            );
        }

        for bad in [
            &b"TRUE"[..],
            b"True",
            b"FALSE",
            b"False",
            b"yes",
            b"YES",
            b"Yes",
            b"no",
            b"NO",
            b"No",
            b"",
            b"   ",
            b"2",
            b"true false",
            b"\x0ctrue",
        ] {
            let err = bool::deserialize_bytes(&mut helper, bad).unwrap_err();
            assert!(
                matches!(err.kind, ErrorKind::UnknownOrInvalidValue(_)),
                "input {bad:?}: unexpected error {err:?}"
            );
        }

        // Invalid xsi:nil value is rejected as an error instead of treated as not-nil.
        let xml = r#"<a xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:nil="yes">x</a>"#;
        let err =
            crate::xml::Nillable::<String>::deserialize(&mut super::super::SliceReader::new(xml))
                .unwrap_err();
        assert!(
            matches!(err.kind, ErrorKind::UnknownOrInvalidValue(_)),
            "unexpected error for invalid xsi:nil: {err:?}"
        );
    }
}
