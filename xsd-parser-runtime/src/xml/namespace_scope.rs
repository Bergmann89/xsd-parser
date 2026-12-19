//! This module provides the serializers and deserializers of the [`NamespaceScope`] type.

use std::borrow::Cow;
use std::fmt::{Debug, Formatter, Result as FmtResult};

use quick_xml::events::Event;

use crate::quick_xml::{
    DeserializeBytes, DeserializeHelper, Deserializer, DeserializerArtifact, DeserializerOutput,
    DeserializerResult, ElementNamespace, Error, RootNames, SerializeBytes, SerializeHelper,
    WithDeserializer, WithSerializer,
};

use super::NamespaceScope;

impl<T> SerializeBytes for NamespaceScope<T>
where
    T: SerializeBytes,
{
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.inner.serialize_bytes(helper)
    }
}

impl<T> DeserializeBytes for NamespaceScope<T>
where
    T: DeserializeBytes,
{
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let inner = T::deserialize_bytes(helper, bytes)?;

        Ok(Self {
            inner,
            namespaces: helper.namespaces(),
        })
    }

    fn deserialize_str(helper: &mut DeserializeHelper, s: &str) -> Result<Self, Error> {
        let inner = T::deserialize_str(helper, s)?;

        Ok(Self {
            inner,
            namespaces: helper.namespaces(),
        })
    }
}

impl<T> WithSerializer for NamespaceScope<T>
where
    T: WithSerializer,
{
    type Serializer<'x>
        = T::Serializer<'x>
    where
        Self: 'x;

    fn serializer<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, crate::quick_xml::Error> {
        self.inner.serializer(name, is_root)
    }

    fn serializer_with_namespace<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        namespace: ElementNamespace,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, crate::quick_xml::Error> {
        self.inner
            .serializer_with_namespace(name, namespace, is_root)
    }
}

impl<T> WithDeserializer for NamespaceScope<T>
where
    T: WithDeserializer,
{
    type Deserializer = NamespaceScopeDeserializer<T>;

    const ROOT_NAMES: RootNames = T::ROOT_NAMES;
}

/* NamespaceScopeDeserializer */

pub struct NamespaceScopeDeserializer<T>
where
    T: WithDeserializer,
{
    inner: T::Deserializer,
}

impl<T> NamespaceScopeDeserializer<T>
where
    T: WithDeserializer,
{
    fn map_output<'de>(
        helper: &mut DeserializeHelper,
        output: DeserializerOutput<'de, T>,
    ) -> DeserializerOutput<'de, NamespaceScope<T>> {
        let DeserializerOutput {
            artifact,
            event,
            allow_any,
        } = output;

        let artifact = match artifact {
            DeserializerArtifact::None => DeserializerArtifact::None,
            DeserializerArtifact::Data(inner) => DeserializerArtifact::Data(NamespaceScope {
                inner,
                namespaces: helper.namespaces(),
            }),
            DeserializerArtifact::Deserializer(inner) => {
                DeserializerArtifact::Deserializer(NamespaceScopeDeserializer { inner })
            }
        };

        DeserializerOutput {
            artifact,
            event,
            allow_any,
        }
    }
}

impl<'de, T> Deserializer<'de, NamespaceScope<T>> for NamespaceScopeDeserializer<T>
where
    T: WithDeserializer,
{
    fn init(
        helper: &mut DeserializeHelper,
        event: Event<'de>,
    ) -> DeserializerResult<'de, NamespaceScope<T>> {
        let output = T::Deserializer::init(helper, event)?;

        Ok(Self::map_output(helper, output))
    }

    fn init_with_name(
        helper: &mut DeserializeHelper,
        event: Event<'de>,
        ns: Option<&[u8]>,
        name: &[u8],
    ) -> DeserializerResult<'de, NamespaceScope<T>> {
        let output = T::Deserializer::init_with_name(helper, event, ns, name)?;

        Ok(Self::map_output(helper, output))
    }

    fn next(
        self,
        helper: &mut DeserializeHelper,
        event: Event<'de>,
    ) -> DeserializerResult<'de, NamespaceScope<T>> {
        let output = self.inner.next(helper, event)?;

        Ok(Self::map_output(helper, output))
    }

    fn finish(self, helper: &mut DeserializeHelper) -> Result<NamespaceScope<T>, Error> {
        let inner = self.inner.finish(helper)?;

        Ok(NamespaceScope {
            inner,
            namespaces: helper.namespaces(),
        })
    }
}

impl<T> Debug for NamespaceScopeDeserializer<T>
where
    T: WithDeserializer,
    T::Deserializer: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("NamespaceScopeDeserializer")
            .field("inner", &self.inner)
            .finish()
    }
}
