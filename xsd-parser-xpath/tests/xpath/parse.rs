use std::collections::HashSet;
use std::error::Error;

use xsd_parser_xpath::{Expr, ParseError, Program, StaticContext, MAX_NESTING_DEPTH};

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
    for (input, offset, message) in [
        ("count(a", 0, "unexpected input"),
        (")", 0, "unexpected input"),
        ("1 +", 2, "unexpected trailing input"),
        ("", 0, "unexpected input"),
        ("a[", 1, "unexpected trailing input"),
        ("'unterminated", 0, "unexpected input"),
    ] {
        let err = Expr::parse(input).unwrap_err();

        assert_eq!(err.offset, offset, "{input}");
        assert_eq!(err.message, message, "{input}");
    }
}

#[test]
fn kind_tests_are_not_function_calls() -> Result<(), Box<dyn Error>> {
    for input in [
        "a/text()",
        "node()",
        "a/element(b)",
        "@attribute(x)",
        "document-node()",
    ] {
        Program::compile(&Expr::parse(input)?, &StaticContext::new())?;
    }

    Ok(())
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
fn comparison_operators_keep_their_kind() -> Result<(), Box<dyn Error>> {
    let inputs = [
        "a = b", "a != b", "a < b", "a <= b", "a > b", "a >= b", "a eq b", "a ne b", "a lt b",
        "a le b", "a gt b", "a ge b", "a is b", "a << b", "a >> b",
    ];
    let trees = inputs
        .into_iter()
        .map(|input| Ok(format!("{:?}", Expr::parse(input)?)))
        .collect::<Result<HashSet<String>, ParseError>>()?;
    assert_eq!(trees.len(), inputs.len());

    Ok(())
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
fn decimal_literals_keep_their_digits() -> Result<(), Box<dyn Error>> {
    for digits in ["1.50", "100.00", "0.1000000000000000000000000001"] {
        let debug = format!("{:?}", Expr::parse(digits)?);
        assert!(debug.contains(digits), "{digits}: {debug}");
    }

    Ok(())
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
    for (input, offset, message) in [
        ("$m => f()", 3, "unexpected trailing input"),
        ("map { 'a': 1 }", 4, "unexpected trailing input"),
        ("map{}", 3, "unexpected trailing input"),
        ("array { 1, 2 }", 6, "unexpected trailing input"),
        ("[1, 2]", 0, "unexpected input"),
        ("$m?a", 2, "unexpected trailing input"),
        ("?a", 0, "unexpected input"),
        ("abs#1", 3, "unexpected trailing input"),
        ("function($x) { $x }", 8, "unexpected trailing input"),
        ("abs(?)", 0, "unexpected input"),
        ("$f(1)", 2, "unexpected trailing input"),
        ("1 instance of map(*)", 17, "unexpected trailing input"),
        ("1 instance of array(*)", 19, "unexpected trailing input"),
        ("1 instance of function(*)", 22, "unexpected trailing input"),
    ] {
        let err = Expr::parse(input).unwrap_err();

        assert_eq!(err.offset, offset, "{input}");
        assert_eq!(err.message, message, "{input}");
    }
}

fn nested(open: &str, depth: usize, close: &str) -> String {
    format!("{}1{}", open.repeat(depth), close.repeat(depth))
}
