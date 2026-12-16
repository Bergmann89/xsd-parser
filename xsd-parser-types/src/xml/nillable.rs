use std::ops::{Deref, DerefMut};

use crate::traits::WithNamespace;

/// Implements a nillable XML element.
///
/// ```xml
/// <element xsi:nil="true" />
/// ```
#[derive(Default, Debug, Clone, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Nillable<T>(pub Option<T>);

impl<T> Nillable<T> {
    /// Create a new [`Nillable`] instance that contains the passed `value`.
    #[inline]
    #[must_use]
    pub fn new(value: T) -> Self {
        Self(Some(value))
    }

    /// Create a new [`Nillable`] instance that is `nil`.
    #[inline]
    #[must_use]
    pub fn nil() -> Self {
        Self(None)
    }

    /// Extracts the inner `Option<T>`.
    #[inline]
    pub fn into_inner(self) -> Option<T> {
        self.0
    }

    /// Returns `true` if this instance is `nil`, `false` otherwise.
    #[inline]
    pub fn is_nil(&self) -> bool {
        self.0.is_none()
    }

    /// Returns the contained [`Some`] value, consuming the `self` value.
    ///
    /// Panics if the nillable does not contain a value.
    #[inline]
    pub fn unwrap(self) -> T {
        self.0.unwrap()
    }
}

impl<T> From<Nillable<T>> for Option<T> {
    #[inline]
    fn from(value: Nillable<T>) -> Self {
        value.0
    }
}

impl<T> From<T> for Nillable<T> {
    #[inline]
    fn from(value: T) -> Self {
        Self(Some(value))
    }
}

impl<T> From<Option<T>> for Nillable<T> {
    #[inline]
    fn from(value: Option<T>) -> Self {
        Self(value)
    }
}

impl<T> Deref for Nillable<T> {
    type Target = Option<T>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for Nillable<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T> WithNamespace for Nillable<T>
where
    T: WithNamespace,
{
    fn prefix() -> Option<&'static str> {
        T::prefix()
    }

    fn namespace() -> Option<&'static str> {
        T::namespace()
    }
}
