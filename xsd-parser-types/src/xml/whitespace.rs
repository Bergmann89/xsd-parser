use std::borrow::Cow;

const XML_WHITESPACE: [char; 4] = [' ', '\t', '\r', '\n'];

#[cfg(feature = "quick-xml")]
#[inline]
pub(crate) const fn is_xml_whitespace_byte(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

/// Returns `true` when `s` contains no XML 1.0 line-break or tab characters
/// (`\t`, `\r`, `\n`), i.e., is already normalized per `whiteSpace = replace`.
#[inline]
#[must_use]
pub(crate) const fn is_xml_normalized(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if matches!(bytes[i], b'\t' | b'\r' | b'\n') {
            return false;
        }
        i += 1;
    }

    true
}

/// Returns `true` when `s` is already normalized per `whiteSpace = collapse`
/// (no `\t`/`\r`/`\n`, no leading or trailing space, and no consecutive spaces).
#[inline]
#[must_use]
pub(crate) const fn is_xml_collapsed(s: &str) -> bool {
    let bytes = s.as_bytes();
    let len = bytes.len();

    if len == 0 {
        return true;
    }

    if bytes[0] == b' ' || bytes[len - 1] == b' ' {
        return false;
    }

    let mut i = 0;
    let mut prev_space = false;

    while i < len {
        match bytes[i] {
            b'\t' | b'\r' | b'\n' => return false,
            b' ' if prev_space => return false,
            b' ' => prev_space = true,
            _ => prev_space = false,
        }
        i += 1;
    }

    true
}

/// Replaces XML 1.0 tab (`\t`), line feed (`\n`), and carriage return (`\r`)
/// characters with spaces (`' '`), per XML Schema `whiteSpace = replace`.
///
/// Borrows `s` without allocating when it contains no `\t`, `\r`, or `\n`.
#[must_use]
pub(crate) fn replace_xml_whitespace(s: &str) -> Cow<'_, str> {
    if is_xml_normalized(s) {
        return Cow::Borrowed(s);
    }

    Cow::Owned(s.replace(['\t', '\n', '\r'], " "))
}

/// Replaces XML 1.0 whitespace (`' '`, `'\t'`, `'\r'`, `'\n'`) with spaces,
/// collapses contiguous runs to a single space, and strips leading and trailing
/// spaces, per XML Schema `whiteSpace = collapse`.
///
/// Borrows `s` without allocating when it is already collapsed.
#[must_use]
pub(crate) fn collapse_xml_whitespace(s: &str) -> Cow<'_, str> {
    if is_xml_collapsed(s) {
        return Cow::Borrowed(s);
    }

    let mut parts = s.split(XML_WHITESPACE).filter(|part| !part.is_empty());

    let Some(first) = parts.next() else {
        return Cow::Owned(String::new());
    };

    let mut out = String::with_capacity(s.len());
    out.push_str(first);

    for part in parts {
        out.push(' ');
        out.push_str(part);
    }

    Cow::Owned(out)
}

/// Strips leading and trailing XML 1.0 whitespace (`' '`, `'\t'`, `'\r'`, `'\n'`).
#[cfg(feature = "quick-xml")]
#[must_use]
pub(crate) fn trim_xml_whitespace(s: &str) -> &str {
    s.trim_matches(XML_WHITESPACE)
}

/// Strips leading and trailing XML 1.0 whitespace bytes (`b' '`, `b'\t'`, `b'\r'`, `b'\n'`).
#[cfg(feature = "quick-xml")]
#[must_use]
pub(crate) fn trim_xml_whitespace_bytes(mut bytes: &[u8]) -> &[u8] {
    while let Some((&first, rest)) = bytes.split_first() {
        if is_xml_whitespace_byte(first) {
            bytes = rest;
        } else {
            break;
        }
    }

    while let Some((&last, rest)) = bytes.split_last() {
        if is_xml_whitespace_byte(last) {
            bytes = rest;
        } else {
            break;
        }
    }

    bytes
}

/// Implements the shared string-wrapper methods, trait impls, and optional
/// `quick-xml`/`serde` impls for [`super::NormalizedString`] and [`super::Token`].
macro_rules! impl_whitespace_string {
    (
        $ty:ident,
        normalize = $normalize:path,
        check_const = $check_const:path,
        const_panic_msg = $panic_msg:expr
    ) => {
        const _: () = {
            use std::borrow::{Borrow, Cow};
            use std::convert::Infallible;
            use std::fmt::{Display, Formatter, Result as FmtResult};
            use std::ops::Deref;
            use std::str::{from_utf8, FromStr};

            #[cfg(feature = "quick-xml")]
            use crate::quick_xml::{
                DeserializeBytes, DeserializeHelper, Error, SerializeBytes, SerializeHelper,
                WithDeserializerFromBytes, WithSerializeToBytes,
            };
            #[cfg(feature = "serde")]
            use serde::{Deserialize, Deserializer, Serialize, Serializer};

            impl $ty {
                /// Creates a new instance from a `'static` string slice in a `const` context.
                ///
                /// # Panics
                ///
                /// Panics (or fails `const` evaluation) if `value` does not already satisfy
                /// this type's whitespace invariant.
                #[must_use]
                pub const fn new_const(value: &'static str) -> Self {
                    assert!($check_const(value), $panic_msg);

                    Self(Cow::Borrowed(value))
                }

                /// Creates a new instance by normalizing `value`.
                ///
                /// An owned [`String`] that is already normalized is reused without
                /// a new allocation.
                #[must_use]
                pub fn new<S: Into<String>>(value: S) -> Self {
                    Self::from(value.into())
                }

                /// Returns the normalized string as a string slice.
                #[must_use]
                pub fn as_str(&self) -> &str {
                    self.0.as_ref()
                }

                /// Consumes the wrapper and returns the underlying [`String`].
                #[must_use]
                pub fn into_inner(self) -> String {
                    self.0.into_owned()
                }
            }

            impl Display for $ty {
                fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
                    self.0.fmt(f)
                }
            }

            impl Deref for $ty {
                type Target = str;

                fn deref(&self) -> &Self::Target {
                    self.0.as_ref()
                }
            }

            impl AsRef<str> for $ty {
                fn as_ref(&self) -> &str {
                    self.0.as_ref()
                }
            }

            impl Borrow<str> for $ty {
                fn borrow(&self) -> &str {
                    self.0.as_ref()
                }
            }

            impl PartialEq<str> for $ty {
                fn eq(&self, other: &str) -> bool {
                    self.as_str() == other
                }
            }

            impl PartialEq<&str> for $ty {
                fn eq(&self, other: &&str) -> bool {
                    self.as_str() == *other
                }
            }

            impl PartialEq<String> for $ty {
                fn eq(&self, other: &String) -> bool {
                    self.as_str() == other.as_str()
                }
            }

            impl PartialEq<Cow<'_, str>> for $ty {
                fn eq(&self, other: &Cow<'_, str>) -> bool {
                    self.as_str() == other.as_ref()
                }
            }

            impl PartialEq<$ty> for str {
                fn eq(&self, other: &$ty) -> bool {
                    self == other.as_str()
                }
            }

            impl PartialEq<$ty> for &str {
                fn eq(&self, other: &$ty) -> bool {
                    *self == other.as_str()
                }
            }

            impl PartialEq<$ty> for String {
                fn eq(&self, other: &$ty) -> bool {
                    self.as_str() == other.as_str()
                }
            }

            impl PartialEq<$ty> for Cow<'_, str> {
                fn eq(&self, other: &$ty) -> bool {
                    self.as_ref() == other.as_str()
                }
            }

            impl From<String> for $ty {
                fn from(value: String) -> Self {
                    match $normalize(&value) {
                        Cow::Borrowed(_) => Self(Cow::Owned(value)),
                        Cow::Owned(normalized) => Self(Cow::Owned(normalized)),
                    }
                }
            }

            impl From<&str> for $ty {
                fn from(value: &str) -> Self {
                    Self(Cow::Owned($normalize(value).into_owned()))
                }
            }

            impl From<Cow<'static, str>> for $ty {
                fn from(value: Cow<'static, str>) -> Self {
                    match value {
                        Cow::Borrowed(s) => match $normalize(s) {
                            Cow::Borrowed(_) => Self(Cow::Borrowed(s)),
                            Cow::Owned(normalized) => Self(Cow::Owned(normalized)),
                        },
                        Cow::Owned(s) => Self::from(s),
                    }
                }
            }

            impl From<$ty> for String {
                fn from(value: $ty) -> Self {
                    value.0.into_owned()
                }
            }

            impl From<$ty> for Cow<'static, str> {
                fn from(value: $ty) -> Self {
                    value.0
                }
            }

            impl FromStr for $ty {
                type Err = Infallible;

                fn from_str(value: &str) -> Result<Self, Self::Err> {
                    Ok(Self::new(value))
                }
            }

            #[cfg(feature = "quick-xml")]
            impl SerializeBytes for $ty {
                fn serialize_bytes(
                    &self,
                    _helper: &mut SerializeHelper,
                ) -> Result<Option<Cow<'_, str>>, Error> {
                    Ok(Some(Cow::Borrowed(self.as_str())))
                }
            }

            #[cfg(feature = "quick-xml")]
            impl WithSerializeToBytes for $ty {}

            #[cfg(feature = "quick-xml")]
            impl DeserializeBytes for $ty {
                fn deserialize_bytes(
                    helper: &mut DeserializeHelper,
                    bytes: &[u8],
                ) -> Result<Self, Error> {
                    let s = from_utf8(bytes).map_err(Error::from)?;

                    Self::deserialize_str(helper, s)
                }

                fn deserialize_str(
                    _helper: &mut DeserializeHelper,
                    s: &str,
                ) -> Result<Self, Error> {
                    Ok(Self::new(s))
                }
            }

            #[cfg(feature = "quick-xml")]
            impl WithDeserializerFromBytes for $ty {}

            #[cfg(feature = "serde")]
            impl Serialize for $ty {
                fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                where
                    S: Serializer,
                {
                    serializer.serialize_str(self.as_str())
                }
            }

            #[cfg(feature = "serde")]
            impl<'de> Deserialize<'de> for $ty {
                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                where
                    D: Deserializer<'de>,
                {
                    let s = String::deserialize(deserializer)?;

                    Ok(Self::from(s))
                }
            }
        };
    };
}

pub(crate) use impl_whitespace_string;
