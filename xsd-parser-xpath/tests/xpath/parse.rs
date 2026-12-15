use std::collections::HashSet;

use xsd_parser_xpath::{Expr, ParseError, MAX_NESTING_DEPTH};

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

#[test]
fn kind_tests_are_not_function_calls() {
    for input in [
        "a/text()",
        "node()",
        "a/element(b)",
        "@attribute(x)",
        "document-node()",
    ] {
        let debug = format!("{:?}", Expr::parse(input).unwrap());
        assert!(!debug.contains("FunctionCall"), "{input}: {debug}");
    }
}

#[test]
fn decimal_literals_beyond_precision_or_range_are_parse_errors() {
    for (input, offset) in [
        ("79228162514264337593543950336.0", 0),
        ("0.12345678901234567890123456789012", 0),
        ("0.00000000000000000000000000001", 0),
        ("1 + 0.00000000000000000000000000001", 4),
    ] {
        let err = Expr::parse(input).unwrap_err();
        assert_eq!(err.offset, offset, "{input}");
        assert!(
            err.message
                .contains("more significant digits than xs:decimal can hold"),
            "{input}: {err}"
        );
    }
    assert!(Expr::parse("0.0000000000000000000000000001").is_ok());
}

#[test]
fn keywords_are_case_sensitive() {
    assert_eq!(Expr::parse("1 EQ 1").unwrap_err().offset, 2);
    assert_eq!(Expr::parse("1 DIV 1").unwrap_err().offset, 2);
}

#[test]
fn nesting_limit() {
    // The innermost literal of `MAX_NESTING_DEPTH - 1` parentheses sits exactly at the limit.
    assert!(Expr::parse(&nested("(", MAX_NESTING_DEPTH - 1, ")")).is_ok());
    for depth in [MAX_NESTING_DEPTH, MAX_NESTING_DEPTH + 1, 100_000] {
        for input in [
            nested("(", depth, ")"),
            nested("abs(", depth, ")"),
            nested("(1)[", depth, "]"),
            nested("if (1) then ", depth, " else 2"),
        ] {
            let err = Expr::parse(&input).unwrap_err();
            assert_eq!(
                err.message,
                format!("expression nested too deeply (limit {MAX_NESTING_DEPTH})")
            );
            assert!(err.offset < input.len(), "{err}");
        }
    }
}

#[test]
fn comparison_operators_keep_their_kind() {
    let inputs = [
        "a = b", "a != b", "a < b", "a <= b", "a > b", "a >= b", "a eq b", "a ne b", "a lt b",
        "a le b", "a gt b", "a ge b", "a is b", "a << b", "a >> b",
    ];
    let trees: HashSet<String> = inputs
        .into_iter()
        .map(|input| format!("{:?}", Expr::parse(input).unwrap()))
        .collect();
    assert_eq!(trees.len(), inputs.len());
}

#[test]
fn reverse_axes_parse() {
    for input in [
        "parent::a",
        "ancestor::*",
        "ancestor-or-self::a",
        "preceding::a",
        "preceding-sibling::a[1]",
        "a/ancestor::node()",
    ] {
        assert!(Expr::parse(input).is_ok(), "{input}");
    }
}

#[test]
fn decimal_literals_keep_their_digits() {
    for digits in ["1.50", "100.00", "0.1000000000000000000000000001"] {
        let debug = format!("{:?}", Expr::parse(digits).unwrap());
        assert!(debug.contains(digits), "{digits}: {debug}");
    }
}

#[test]
fn unary_signs_may_be_separated_by_whitespace() {
    assert_eq!(Expr::parse("- -1"), Expr::parse("--1"));
    assert_eq!(Expr::parse("- - - -1"), Expr::parse("----1"));
    assert_eq!(Expr::parse("+ - 1"), Expr::parse("+-1"));
    assert!(Expr::parse("- -1").is_ok());
}

#[test]
fn doubled_quotes_are_escapes_inside_string_literals() {
    for input in [
        "'it''s'",
        r#""a""b""#,
        "''''",
        "concat('it''s', 'x')",
        r#""""""#,
    ] {
        assert!(Expr::parse(input).is_ok(), "{input}");
    }
    assert_eq!(Expr::parse("'it''s").unwrap_err().offset, 0);
}

#[test]
fn xpath_31_constructs_are_rejected() {
    for input in [
        "$m => f()",
        "map { 'a': 1 }",
        "map{}",
        "array { 1, 2 }",
        "[1, 2]",
        "$m?a",
        "?a",
        "abs#1",
        "function($x) { $x }",
        "abs(?)",
        "$f(1)",
        "1 instance of map(*)",
        "1 instance of array(*)",
        "1 instance of function(*)",
    ] {
        assert!(Expr::parse(input).is_err(), "{input}");
    }
}

fn nested(open: &str, depth: usize, close: &str) -> String {
    format!("{}1{}", open.repeat(depth), close.repeat(depth))
}
