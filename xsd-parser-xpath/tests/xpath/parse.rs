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

#[test]
fn comparison_operators_keep_their_kind() {
    for input in [
        "a = b", "a != b", "a < b", "a <= b", "a > b", "a >= b", "a eq b", "a ne b", "a lt b",
        "a le b", "a gt b", "a ge b", "a is b", "a << b", "a >> b",
    ] {
        assert_eq!(reprint(input), Ok(input.to_owned()));
    }
}

#[test]
fn full_reverse_axes_parse() {
    for input in [
        "parent::a",
        "ancestor::*",
        "ancestor-or-self::a",
        "preceding::a",
        "preceding-sibling::a[1]",
        "a/ancestor::node()",
    ] {
        assert_eq!(reprint(input), Ok(input.to_owned()));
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
fn decimal_literals_keep_their_digits() {
    assert_eq!(reprint("1.50"), Ok("1.50".to_owned()));
    assert_eq!(reprint("100.00"), Ok("100.00".to_owned()));
    assert_eq!(
        reprint("0.1000000000000000000000000001"),
        Ok("0.1000000000000000000000000001".to_owned())
    );
    assert!(reprint("1.").unwrap().contains('.'));
    assert!(reprint(".5").unwrap().contains('.'));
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
fn unary_signs_may_be_separated_by_whitespace() {
    assert_eq!(reprint("- -1"), reprint("--1"));
    assert_eq!(reprint("- - - -1"), reprint("----1"));
    assert_eq!(reprint("+ - 1"), reprint("+-1"));
    assert!(reprint("- -1").is_ok());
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
        assert_eq!(reprint(input), Ok(input.to_owned()));
    }
    assert_eq!(Expr::parse("'it''s").unwrap_err().offset, 0);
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
fn inline_functions_parse_as_function_items() {
    for input in ["function($x) { $x }", "1 + function() { 2 }"] {
        let result = Expr::parse(input);
        assert!(result.is_ok(), "{input}: {result:?}");
        let debug = format!("{result:?}");
        assert!(debug.contains("Inline"), "{input}: {debug}");
    }
}

fn reprint(input: &str) -> Result<String, ParseError> {
    Expr::parse(input).map(|expr| expr.to_string())
}

fn nested(open: &str, depth: usize, close: &str) -> String {
    format!("{}1{}", open.repeat(depth), close.repeat(depth))
}
