use xsd_parser_xpath::{Expr, ParseError};

use crate::utils::corpus;

#[test]
fn corpus_has_all_expressions() {
    assert_eq!(corpus().len(), 372);
}

#[test]
fn corpus_parses_completely() {
    let failures: Vec<(String, ParseError)> = corpus()
        .into_iter()
        .filter_map(|xpath| Expr::parse(&xpath).err().map(|err| (xpath, err)))
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn corpus_roundtrips_through_display() {
    for xpath in corpus() {
        let first = Expr::parse(&xpath).unwrap();
        let printed = first.to_string();
        let second = Expr::parse(&printed)
            .unwrap_or_else(|err| panic!("reparse of `{printed}` failed: {err}"));
        assert_eq!(
            first, second,
            "roundtrip changed the AST of `{xpath}` (printed `{printed}`)"
        );
    }
}

#[test]
fn try_from_matches_parse() {
    assert_eq!(Expr::try_from("count(a) = 1"), Expr::parse("count(a) = 1"));
}

#[test]
fn trailing_garbage_is_rejected() {
    assert_eq!(Expr::parse("a b").unwrap_err().offset, 2);
    assert_eq!(Expr::parse("count(a) )").unwrap_err().offset, 9);
    assert_eq!(Expr::parse("a == b").unwrap_err().offset, 2);
}

#[test]
fn invalid_input_is_rejected() {
    for input in ["count(a", ")", "1 +", "", "a[", "'unterminated"] {
        let err = Expr::parse(input).unwrap_err();
        assert!(err.offset <= input.len(), "{input}: {err}");
        assert!(!err.message.is_empty(), "{input}");
    }
}
