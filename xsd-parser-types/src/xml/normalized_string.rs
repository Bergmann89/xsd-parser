use std::borrow::Cow;

use super::whitespace::{impl_whitespace_string, is_xml_normalized, replace_xml_whitespace};

/// Type representing an `xs:normalizedString` value (`whiteSpace = replace`).
///
/// All constructors (`new`, `From`, `FromStr`) and XML/serde deserialization
/// replace XML 1.0 tab (`\t`), line feed (`\n`), and carriage return (`\r`)
/// characters with spaces (`' '`) while preserving leading, trailing, and
/// repeated spaces.
#[derive(Default, Debug, Clone, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct NormalizedString(Cow<'static, str>);

impl_whitespace_string!(
    NormalizedString,
    normalize = replace_xml_whitespace,
    check_const = is_xml_normalized,
    const_panic_msg =
        "NormalizedString::new_const requires already normalized input without \\t, \\r, or \\n"
);

#[cfg(test)]
mod tests {
    use std::borrow::{Borrow, Cow};
    use std::collections::HashSet;
    use std::panic::catch_unwind;

    use super::NormalizedString;

    #[test]
    fn const_construction_and_equality() {
        const C: NormalizedString = NormalizedString::new_const("  hello   world  ");

        assert_eq!(C.as_str(), "  hello   world  ");
        assert_eq!(C, NormalizedString::new("\t hello \r\nworld \t"));
        assert_eq!(C, "  hello   world  ");
        assert_eq!("  hello   world  ", C);
        assert_eq!(C, String::from("  hello   world  "));
        assert_eq!(String::from("  hello   world  "), C);
        assert_eq!(C, Cow::Borrowed("  hello   world  "));
    }

    #[test]
    fn new_const_rejects_unnormalized_input() {
        for input in ["hello\tworld", "hello\nworld", "hello\rworld"] {
            let result = catch_unwind(|| NormalizedString::new_const(input));

            assert!(result.is_err(), "accepted {input:?}");
        }
    }

    #[test]
    fn replace_normalizes_tabs_and_newlines_preserving_spaces() {
        assert_eq!(NormalizedString::new(""), "");
        assert_eq!(NormalizedString::new("   "), "   ");
        assert_eq!(NormalizedString::new("\t\r\n"), "   ");
        assert_eq!(NormalizedString::new("  a\tb\nc\rd  "), "  a b c d  ");
        assert_eq!(NormalizedString::new("a\r\nb"), "a  b");
        assert_eq!(NormalizedString::new("a\u{00A0}b"), "a\u{00A0}b");
        assert_eq!(NormalizedString::new("a\x0cb"), "a\x0cb");

        let from_owned = NormalizedString::from(String::from("a\tb"));
        assert_eq!(from_owned.as_str(), "a b");
        assert_eq!(from_owned.into_inner(), "a b");

        let from_cow = NormalizedString::from(Cow::Borrowed("already ok"));
        assert!(matches!(Cow::from(from_cow), Cow::Borrowed("already ok")));

        let parsed: NormalizedString = "x\ny".parse().unwrap();
        assert_eq!(&*parsed, "x y");
        assert_eq!(format!("{parsed}"), "x y");

        let mut set = HashSet::new();
        set.insert(NormalizedString::new("a\tb"));
        assert!(set.contains("a b"));
        assert_eq!(<NormalizedString as Borrow<str>>::borrow(&parsed), "x y");
    }

    #[cfg(feature = "quick-xml")]
    #[test]
    fn quick_xml_roundtrip() {
        use crate::quick_xml::{
            DeserializeBytes, DeserializeHelper, SerializeBytes, SerializeHelper,
        };

        let mut de = DeserializeHelper::default();
        let mut ser = SerializeHelper::default();

        let ns = NormalizedString::deserialize_bytes(&mut de, b" \ta\r\nb ").unwrap();
        assert_eq!(ns, "  a  b ");
        assert_eq!(
            ns.serialize_bytes(&mut ser).unwrap().as_deref(),
            Some("  a  b ")
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_deserialize_normalizes() {
        use serde::de::value::{Error as ValueError, StrDeserializer};
        use serde::Deserialize;

        let de = StrDeserializer::<ValueError>::new("  a\tb\nc  ");
        let ns = NormalizedString::deserialize(de).unwrap();
        assert_eq!(ns, "  a b c  ");
    }
}
