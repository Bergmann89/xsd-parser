use std::fmt::{Debug, Formatter, Result as FmtResult};

use super::{
    DeserializeHelper, Deserializer, DeserializerOutput, DeserializerResult, Error, Event,
    WithDeserializer,
};

/// Reads a value of type `T` from a root element with any name.
///
/// The name of the root element is usually checked against
/// [`ROOT_NAMES`](WithDeserializer::ROOT_NAMES). Use this wrapper to read
/// fragments, or documents that use a different name.
///
/// ```
/// # use xsd_parser_runtime::quick_xml::{
/// #     AnyRoot, DeserializeBytes, DeserializeHelper, DeserializeSync, Error, ErrorKind, RootNames,
/// #     SliceReader, WithDeserializerFromBytes,
/// # };
/// #[derive(Debug)]
/// struct Title(String);
///
/// impl DeserializeBytes for Title {
///     fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
///         String::deserialize_bytes(helper, bytes).map(Self)
///     }
/// }
///
/// impl WithDeserializerFromBytes for Title {
///     const ROOT_NAMES: RootNames = &[(None, b"Title")];
/// }
///
/// let error = Title::deserialize(&mut SliceReader::new("<Other>x</Other>")).unwrap_err();
/// assert!(matches!(error.kind, ErrorKind::UnexpectedElement(_)));
///
/// let AnyRoot(title) = AnyRoot::<Title>::deserialize(&mut SliceReader::new("<Other>x</Other>"))?;
/// assert_eq!(title.0, "x");
/// # Ok::<(), Error>(())
/// ```
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct AnyRoot<T>(pub T);

impl<T> WithDeserializer for AnyRoot<T>
where
    T: WithDeserializer,
{
    type Deserializer = AnyRootDeserializer<T>;
}

/// Implements the [`Deserializer`] trait for the [`AnyRoot`] type.
pub struct AnyRootDeserializer<T>(T::Deserializer)
where
    T: WithDeserializer;

impl<T> Debug for AnyRootDeserializer<T>
where
    T: WithDeserializer,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_tuple("AnyRootDeserializer").field(&self.0).finish()
    }
}

impl<T> AnyRootDeserializer<T>
where
    T: WithDeserializer,
{
    fn map_output(output: DeserializerOutput<'_, T>) -> DeserializerOutput<'_, AnyRoot<T>> {
        DeserializerOutput {
            artifact: output.artifact.map(AnyRoot, Self),
            event: output.event,
            allow_any: output.allow_any,
        }
    }
}

impl<'de, T> Deserializer<'de, AnyRoot<T>> for AnyRootDeserializer<T>
where
    T: WithDeserializer,
{
    fn init(
        helper: &mut DeserializeHelper,
        event: Event<'de>,
    ) -> DeserializerResult<'de, AnyRoot<T>> {
        T::Deserializer::init(helper, event).map(Self::map_output)
    }

    fn init_with_name(
        helper: &mut DeserializeHelper,
        event: Event<'de>,
        ns: Option<&[u8]>,
        name: &[u8],
    ) -> DeserializerResult<'de, AnyRoot<T>> {
        T::Deserializer::init_with_name(helper, event, ns, name).map(Self::map_output)
    }

    fn next(
        self,
        helper: &mut DeserializeHelper,
        event: Event<'de>,
    ) -> DeserializerResult<'de, AnyRoot<T>> {
        self.0.next(helper, event).map(Self::map_output)
    }

    fn finish(self, helper: &mut DeserializeHelper) -> Result<AnyRoot<T>, Error> {
        self.0.finish(helper).map(AnyRoot)
    }
}
