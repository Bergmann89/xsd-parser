use std::cmp::Ordering;
use std::convert::Infallible;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};
use std::str::FromStr;

use crate::misc::is_xml_whitespace;

/// Wrapper for hexBinary encoded as String.
///
/// Comparing, ordering and hashing ignore the case of the digits and the white space around
/// the text, so `0a` equals `0A`. The stored text is kept as it is, comparing the inner
/// [`String`] directly still compares the text.
#[derive(Default, Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HexString(pub String);

impl HexString {
    /// Returns the byte length of the decoded data, and not the length of the string. The
    /// white space around the text does not count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.digits().count() / 2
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

    fn digits(&self) -> impl Iterator<Item = u8> + '_ {
        self.0
            .trim_matches(is_xml_whitespace)
            .bytes()
            .map(|x| x.to_ascii_lowercase())
    }
}

impl Eq for HexString {}

impl PartialEq for HexString {
    fn eq(&self, other: &Self) -> bool {
        self.digits().eq(other.digits())
    }
}

impl Ord for HexString {
    fn cmp(&self, other: &Self) -> Ordering {
        self.digits().cmp(other.digits())
    }
}

impl PartialOrd for HexString {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Hash for HexString {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.digits().for_each(|x| x.hash(state));
    }
}

impl From<String> for HexString {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<HexString> for String {
    fn from(value: HexString) -> Self {
        value.0
    }
}

impl FromStr for HexString {
    type Err = Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self(value.to_owned()))
    }
}

impl Deref for HexString {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for HexString {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Wrapper for hexBinary as decoded bytes.
#[derive(Debug, Clone, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct HexBinary(pub Vec<u8>);

impl Deref for HexBinary {
    type Target = Vec<u8>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for HexBinary {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for HexBinary {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let hex_string = const_hex::encode(&self.0);
        serializer.serialize_str(&hex_string)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for HexBinary {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let hex_string = String::deserialize(deserializer)?;
        let bytes = const_hex::decode(hex_string.as_bytes())
            .map_err(|e| serde::de::Error::custom(format!("Invalid hex string: {}", e)))?;
        Ok(Self(bytes))
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::hash::{DefaultHasher, Hash, Hasher};

    use super::HexString;

    #[test]
    fn compares_without_case_and_surrounding_white_space() {
        // left, right, equal
        let table = [
            ("0a", "0A", true),
            ("0aFf", "0AfF", true),
            (" 0a\n", "0A", true),
            ("0a", "0b", false),
            ("0a", "0a0a", false),
            ("0a 0a", "0a0a", false),
        ];

        for (left, right, equal) in table {
            let (left, right) = (HexString(left.into()), HexString(right.into()));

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
    fn orders_without_case() {
        let (upper, lower) = (HexString("0B".into()), HexString("0a".into()));

        assert_eq!(upper.cmp(&lower), Ordering::Greater);
        assert_eq!(lower.cmp(&upper), Ordering::Less);
        assert_eq!(lower.partial_cmp(&upper), Some(Ordering::Less));
    }

    #[test]
    fn keeps_the_stored_text() {
        let value = HexString(" 0A".into());

        assert_eq!(value.as_str(), " 0A");
        assert_eq!(*value, " 0A");
    }

    #[test]
    fn counts_the_decoded_bytes_without_surrounding_white_space() {
        let table = [
            ("", 0),
            ("0a", 1),
            (" 0a\n", 1),
            ("0aff", 2),
            ("\n0aff ", 2),
        ];

        for (text, len) in table {
            let value = HexString(text.into());

            assert_eq!(value.len(), len, "len of {text:?}");
            assert_eq!(value.is_empty(), len == 0, "is_empty of {text:?}");
        }
    }

    fn hash_of(value: &HexString) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);

        hasher.finish()
    }
}
