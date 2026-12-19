/// Strips leading and trailing XML 1.0 whitespace (`' '`, `'\t'`, `'\r'`, `'\n'`).
pub(crate) fn trim_xml_whitespace(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\r', '\n'])
}

/// Strips leading and trailing XML 1.0 whitespace bytes (`b' '`, `b'\t'`, `b'\r'`, `b'\n'`).
pub(crate) fn trim_xml_whitespace_bytes(bytes: &[u8]) -> &[u8] {
    let is_content = |byte: &u8| !matches!(byte, b' ' | b'\t' | b'\r' | b'\n');
    let start = bytes.iter().position(is_content).unwrap_or(bytes.len());
    let end = bytes.iter().rposition(is_content).map_or(start, |x| x + 1);

    &bytes[start..end]
}

#[cfg(test)]
mod tests {
    use super::{trim_xml_whitespace, trim_xml_whitespace_bytes};

    #[test]
    fn trims_only_the_four_xml_characters() {
        assert_eq!(trim_xml_whitespace(" \t\r\na b\n "), "a b");
        assert_eq!(trim_xml_whitespace("\u{a0}a\u{a0}"), "\u{a0}a\u{a0}");
        assert_eq!(trim_xml_whitespace(" \t "), "");
        assert_eq!(trim_xml_whitespace_bytes(b" \t\r\na b\n "), b"a b");
        assert_eq!(trim_xml_whitespace_bytes(b"\x0ca\x0c"), b"\x0ca\x0c");
        assert_eq!(trim_xml_whitespace_bytes(b" \t "), b"");
        assert_eq!(trim_xml_whitespace_bytes(b""), b"");
    }
}
