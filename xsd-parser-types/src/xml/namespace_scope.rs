//! This module provides the [`NamespaceScope`] type.

use std::fmt::Debug;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};

use crate::xml::NamespacesShared;

/// A wrapper type to store the namespaces in scope for a given XML element or attribute.
///
/// This wrapper type can be used for any type that needs to have access to the namespaces
/// after the deserialization is finished.
#[derive(Debug, Clone)]
pub struct NamespaceScope<T> {
    /// The actual value that was deserialized.
    pub inner: T,

    /// The namespaces in scope for the deserialized value.
    pub namespaces: NamespacesShared<'static>,
}

impl<T> Deref for NamespaceScope<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T> DerefMut for NamespaceScope<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl<T> Eq for NamespaceScope<T> where T: Eq {}

impl<T> PartialEq for NamespaceScope<T>
where
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.inner.eq(&other.inner)
    }
}

impl<T> Ord for NamespaceScope<T>
where
    T: Ord,
{
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.inner.cmp(&other.inner)
    }
}

impl<T> PartialOrd for NamespaceScope<T>
where
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.inner.partial_cmp(&other.inner)
    }
}

impl<T> Hash for NamespaceScope<T>
where
    T: Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.inner.hash(state);
    }
}

impl<T> NamespaceScope<T> {
    /// Returns the inner value, consuming the wrapper.
    pub fn into_inner(self) -> T {
        self.inner
    }

    /// Splits the wrapper into its inner value and the namespaces, consuming the wrapper.
    pub fn into_parts(self) -> (T, NamespacesShared<'static>) {
        (self.inner, self.namespaces)
    }
}
