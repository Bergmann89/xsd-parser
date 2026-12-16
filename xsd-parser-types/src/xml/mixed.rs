use std::ops::{Deref, DerefMut};

use super::text::Text;

/// Used to represent xml elements with mixed content
#[derive(Default, Debug, Clone, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Mixed<T> {
    /// The actual element
    pub value: T,

    /// The text after the element
    pub text_after: Option<Text>,
}

impl<T> Mixed<T> {
    /// Create a new [`Mixed`] instance from the passed `value`.
    #[must_use]
    pub fn new(value: T) -> Self {
        Self {
            value,
            text_after: None,
        }
    }

    /// Set the text after the actual XML element.
    #[must_use]
    pub fn with_text_after(mut self, text: Text) -> Self {
        self.text_after = Some(text);

        self
    }
}

impl<T> Deref for Mixed<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> DerefMut for Mixed<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}
