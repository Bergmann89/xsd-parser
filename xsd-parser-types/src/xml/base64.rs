use std::cmp::Ordering;
use std::convert::Infallible;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};
use std::str::FromStr;

use crate::misc::is_xml_whitespace;

#[cfg(all(feature = "base64", feature = "serde"))]
use base64::{engine::general_purpose, Engine as _};

/// Wrapper for base64Binary encoded as a String.
///
/// Comparing, ordering and hashing ignore the white space anywhere in the text, but not the
/// case, because it carries data in base64. The stored text is kept as it is.
#[derive(Default, Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Base64String(pub String);

impl Base64String {
    /// Returns the byte length of the decoded data, not the length of the string.
    #[must_use]
    pub fn len(&self) -> usize {
        let digits = self.chars().rev().skip_while(|x| *x == '=').count();

        digits * 3 / 4
    }

    /// Returns `true` if [`len`](Self::len) is zero.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Get the inner string as a &str.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    fn chars(&self) -> impl DoubleEndedIterator<Item = char> + '_ {
        self.0.chars().filter(|x| !is_xml_whitespace(*x))
    }
}

impl Eq for Base64String {}

impl PartialEq for Base64String {
    fn eq(&self, other: &Self) -> bool {
        self.chars().eq(other.chars())
    }
}

impl Ord for Base64String {
    fn cmp(&self, other: &Self) -> Ordering {
        self.chars().cmp(other.chars())
    }
}

impl PartialOrd for Base64String {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Hash for Base64String {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.chars().for_each(|x| x.hash(state));
    }
}

impl From<String> for Base64String {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<Base64String> for String {
    fn from(value: Base64String) -> Self {
        value.0
    }
}

impl FromStr for Base64String {
    type Err = Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self(value.to_owned()))
    }
}

impl Deref for Base64String {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Base64String {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Wrapper for base64Binary as decoded bytes.
#[derive(Debug, Clone, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Base64Binary(pub Vec<u8>);

impl From<Vec<u8>> for Base64Binary {
    fn from(value: Vec<u8>) -> Self {
        Self(value)
    }
}

impl From<Base64Binary> for Vec<u8> {
    fn from(value: Base64Binary) -> Self {
        value.0
    }
}

impl Deref for Base64Binary {
    type Target = Vec<u8>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Base64Binary {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[cfg(all(feature = "base64", feature = "serde"))]
impl serde::Serialize for Base64Binary {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let base64_string = general_purpose::STANDARD.encode(&self.0);
        serializer.serialize_str(&base64_string)
    }
}

#[cfg(all(feature = "base64", feature = "serde"))]
impl<'de> serde::Deserialize<'de> for Base64Binary {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let base64_string = String::deserialize(deserializer)?;
        let bytes = general_purpose::STANDARD
            .decode(base64_string.as_bytes())
            .map_err(|e| serde::de::Error::custom(format!("Invalid base64 string: {}", e)))?;
        Ok(Self(bytes))
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::hash::{DefaultHasher, Hash, Hasher};

    use super::Base64String;

    #[test]
    fn compares_with_case_and_without_white_space() {
        // left, right, equal
        let table = [
            ("YQ==", "YQ==", true),
            ("YQ==", "Y Q=\n=", true),
            ("YWJj\nZGVm", "YWJjZGVm", true),
            ("YQ==", "yq==", false),
            ("YQ==", "YQ=", false),
        ];

        for (left, right, equal) in table {
            let (left, right) = (Base64String(left.into()), Base64String(right.into()));

            assert_eq!(left == right, equal, "{left:?} == {right:?}");
            assert_eq!(right == left, equal, "{right:?} == {left:?}");
            assert_eq!(
                left.cmp(&right) == Ordering::Equal,
                equal,
                "{left:?} <=> {right:?}"
            );
            if equal {
                assert_eq!(hash_of(&left), hash_of(&right), "{left:?} and {right:?}");
            }
        }
    }

    #[test]
    fn counts_the_decoded_bytes_without_white_space() {
        let table = [
            ("", 0),
            ("YQ==", 1),
            ("YWI=", 2),
            ("YWJj\nZGVm\n", 6),
            ("YQ=\n=", 1),
            ("\n", 0),
        ];

        for (text, len) in table {
            let value = Base64String(text.into());

            assert_eq!(value.len(), len, "len of {text:?}");
            assert_eq!(value.is_empty(), len == 0, "is_empty of {text:?}");
        }
    }

    fn hash_of(value: &Base64String) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);

        hasher.finish()
    }
}
