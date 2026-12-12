use std::borrow::Cow;

use super::whitespace::{collapse_xml_whitespace, impl_whitespace_string, is_xml_collapsed};

/// Type representing an `xs:token` value (and types derived from it, such as
/// `xs:NMTOKEN`, `xs:Name`, `xs:NCName`, `xs:ID`, `xs:IDREF`, `xs:ENTITY`,
/// `xs:language`, and the other `whiteSpace = collapse` built-ins).
///
/// All constructors (`new`, `From`, `FromStr`) and XML/serde deserialization
/// replace XML 1.0 whitespace (`' '`, `'\t'`, `'\r'`, `'\n'`) with spaces,
/// collapse contiguous runs to a single space, and strip leading and trailing
/// spaces.
#[derive(Default, Debug, Clone, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Token(Cow<'static, str>);

impl_whitespace_string!(
    Token,
    normalize = collapse_xml_whitespace,
    check_const = is_xml_collapsed,
    const_panic_msg = "Token::new_const requires already collapsed input"
);

#[cfg(test)]
mod tests {
    use std::borrow::{Borrow, Cow};
    use std::collections::HashSet;

    use super::Token;

    #[test]
    fn const_construction_and_equality() {
        const C: Token = Token::new_const("hello world");
        const EMPTY: Token = Token::new_const("");

        assert_eq!(C.as_str(), "hello world");
        assert_eq!(EMPTY.as_str(), "");
        assert_eq!(C, Token::new(" \t hello \r\n\t world \n "));
        assert_eq!(C, "hello world");
        assert_eq!("hello world", C);
        assert_eq!(C, String::from("hello world"));
        assert_eq!(String::from("hello world"), C);
        assert_eq!(C, Cow::Borrowed("hello world"));
    }

    #[test]
    #[should_panic(expected = "Token::new_const")]
    fn new_const_rejects_leading_space() {
        let _ = Token::new_const(" hello");
    }

    #[test]
    #[should_panic(expected = "Token::new_const")]
    fn new_const_rejects_double_space() {
        let _ = Token::new_const("hello  world");
    }

    #[test]
    #[should_panic(expected = "Token::new_const")]
    fn new_const_rejects_tab() {
        let _ = Token::new_const("hello\tworld");
    }

    #[test]
    fn collapse_normalizes_and_strips_xml_whitespace() {
        assert_eq!(Token::new(""), "");
        assert_eq!(Token::new("   \t\r\n  "), "");
        assert_eq!(Token::new("hello"), "hello");
        assert_eq!(Token::new("  hello   world  "), "hello world");
        assert_eq!(Token::new("\t\na\r\n  b\tc\n"), "a b c");
        assert_eq!(Token::new("  a\u{00A0}b  "), "a\u{00A0}b");
        assert_eq!(Token::new(" \x0c "), "\x0c");

        let from_owned = Token::from(String::from("  foo   bar  "));
        assert_eq!(from_owned.as_str(), "foo bar");
        assert_eq!(from_owned.into_inner(), "foo bar");

        let from_cow = Token::from(Cow::Borrowed("already collapsed"));
        assert!(matches!(
            Cow::from(from_cow),
            Cow::Borrowed("already collapsed")
        ));

        let parsed: Token = "  x\t\ny  ".parse().unwrap();
        assert_eq!(&*parsed, "x y");
        assert_eq!(format!("{parsed}"), "x y");

        let mut set = HashSet::new();
        set.insert(Token::new("  foo\tbar  "));
        assert!(set.contains("foo bar"));
        assert_eq!(<Token as Borrow<str>>::borrow(&parsed), "x y");
    }

    #[cfg(feature = "quick-xml")]
    #[test]
    fn quick_xml_roundtrip() {
        use crate::quick_xml::{
            DeserializeBytes, DeserializeHelper, SerializeBytes, SerializeHelper,
        };

        let mut de = DeserializeHelper::default();
        let mut ser = SerializeHelper::default();

        let tok = Token::deserialize_bytes(&mut de, b" \t a \r\n b \t ").unwrap();
        assert_eq!(tok, "a b");
        assert_eq!(
            tok.serialize_bytes(&mut ser).unwrap().as_deref(),
            Some("a b")
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_deserialize_collapses() {
        use serde::de::value::{Error as ValueError, StrDeserializer};
        use serde::Deserialize;

        let de = StrDeserializer::<ValueError>::new("  foo\t\nbar  ");
        let tok = Token::deserialize(de).unwrap();
        assert_eq!(tok, "foo bar");
    }
}
