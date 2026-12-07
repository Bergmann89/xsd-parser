use std::error::Error;

use xsd_parser_xpath::{
    AtomicValue, CompileError, DynamicContext, EvalError, Expr, FunctionResolver,
    FunctionSignatures, Program, QName, RoxNode, Sequence, StaticContext, FN_NAMESPACE,
};

use crate::utils::factur_x_context;

#[test]
fn matches_finds_a_plain_pattern() {
    assert_eq!(run("matches('abc', 'b')"), Ok(b(true)));
    assert_eq!(run("matches('abc', '^b')"), Ok(b(false)));
    assert_eq!(run("matches((), 'a')"), Ok(b(false)));
    assert_eq!(run("matches((), '^$')"), Ok(b(true)));
}

#[test]
fn a_host_tokenize_is_not_called() -> Result<(), Box<dyn Error>> {
    let doc = roxmltree::Document::parse("<r/>")?;
    let ctx = StaticContext::new().resolver(&HostTokenize);
    let program = Program::compile(&Expr::parse("tokenize('a b', ' ')")?, &ctx)?;
    let resolver = HostTokenize;
    let result = program.evaluate(&DynamicContext::new(RoxNode::root(&doc)).resolver(&resolver));

    assert_eq!(
        result.map(|sequence| sequence.items().len()),
        Ok(2),
        "the built-in tokenize wins over the host function"
    );

    Ok(())
}

#[test]
fn flags_follow_xpath() {
    let rows = [
        ("matches('a\nb', 'a.b')", b(false)),
        ("matches('a\nb', 'a.b', 's')", b(true)),
        ("matches('a\nb', '^b')", b(false)),
        ("matches('a\nb', '^b', 'm')", b(true)),
        ("matches('A', 'a')", b(false)),
        ("matches('A', 'a', 'i')", b(true)),
        ("matches('ab', 'a b', 'x')", b(true)),
        ("matches('a#b', 'a#b', 'x')", b(true)),
        ("matches('#', '[# ]', 'x')", b(true)),
        ("matches(' ', '[# ]', 'x')", b(true)),
        ("matches('a b', 'a\\sb', 'x')", b(true)),
        ("matches('a\u{a0}b', 'a\u{a0}b', 'x')", b(true)),
        ("matches('a\u{a0}b', 'a[\u{a0}]b', 'x')", b(true)),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }

    assert_eq!(
        run("matches('a', 'a', 'z')"),
        Err("compile:FORX0001".into())
    );
    assert_eq!(
        run_with("matches('a', 'a', $v)", "z"),
        Err("FORX0001".into())
    );
}

#[test]
fn q_flag_is_literal() {
    let rows = [
        ("matches('a.b', '.', 'q')", b(true)),
        ("matches('axb', 'a.b', 'q')", b(false)),
        ("matches('A.B', 'a.b', 'iq')", b(true)),
        ("matches('a b', 'a b', 'qx')", b(true)),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }
}

#[test]
fn xpath_classes() {
    let rows = [
        ("matches('\u{a0}', '\\s')", b(false)),
        ("matches(' ', '\\s')", b(true)),
        ("matches('a', '\\w')", b(true)),
        ("matches('.', '\\w')", b(false)),
        ("matches('.', '\\W')", b(true)),
        ("matches('a', '\\S')", b(true)),
        ("matches(' ', '\\S')", b(false)),
        ("matches(' ', '[\\s]')", b(true)),
        ("matches('a', '[^\\s]')", b(true)),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }
}

#[test]
fn class_operators() {
    let rows = [
        ("matches('&', '[a&&b]')", Ok(b(true))),
        ("matches('a', '[a&&b]')", Ok(b(true))),
        ("matches('b', '[a&&b]')", Ok(b(true))),
        ("matches('~', '[a~~b]')", Ok(b(true))),
        ("matches('a', '[a[b]')", Err("compile:FORX0002".into())),
        ("matches('a', '[a--b]')", Err("compile:FORX0002".into())),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), expected, "{expr}");
    }
}

#[test]
fn class_subtraction() {
    let rows = [
        ("matches('b', '^[a-z-[aeiou]]$')", Ok(b(true))),
        ("matches('e', '^[a-z-[aeiou]]$')", Ok(b(false))),
        ("matches('B', '^[a-z-[aeiou]]$')", Ok(b(false))),
        ("matches('b', '^[a-z-[a-c-[b]]]$')", Ok(b(true))),
        ("matches('a', '^[a-z-[a-c-[b]]]$')", Ok(b(false))),
        ("matches('d', '^[a-z-[a-c-[b]]]$')", Ok(b(true))),
        ("matches('1', '^[^a-z-[aeiou]]$')", Ok(b(true))),
        ("matches('e', '^[^a-z-[aeiou]]$')", Ok(b(false))),
        ("matches('1', '^[^a-z-[0-4]]$')", Ok(b(false))),
        ("matches('5', '^[^a-z-[0-4]]$')", Ok(b(true))),
        ("matches('a', '^[a-z-[^a-c-[b]]]$')", Ok(b(true))),
        ("matches('b', '^[a-z-[^a-c-[b]]]$')", Ok(b(true))),
        ("matches('d', '^[a-z-[^a-c-[b]]]$')", Ok(b(false))),
        ("matches('b', '^[^a-z-[aeiou]]$')", Ok(b(false))),
        ("matches('-', '^[-a-[a]]$')", Ok(b(true))),
        ("matches('a', '^[-a-[a]]$')", Ok(b(false))),
        ("matches('b', '^[a-z-[^b]]$')", Ok(b(true))),
        ("matches('c', '^[a-z-[^b]]$')", Ok(b(false))),
        ("matches('x', '^[a-z-[\\p{Ll}]]$')", Ok(b(false))),
        ("matches('b', '^[a-z-[a]]+$')", Ok(b(true))),
        ("matches('a', '[a-[b]c]')", Err("compile:FORX0002".into())),
        ("matches('a', '[-[a]]')", Err("compile:FORX0002".into())),
        ("matches('a', '[a-z-[b]')", Err("compile:FORX0002".into())),
        ("matches('a', '[a-z-[]]')", Err("compile:FORX0002".into())),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), expected, "{expr}");
    }
}

#[test]
fn name_classes() {
    let rows = [
        ("matches('a:b-c.d_1', '^\\i\\c*$')", b(true)),
        ("matches('_x', '^\\i\\c*$')", b(true)),
        ("matches('\u{e4}\u{b7}', '^\\i\\c*$')", b(true)),
        ("matches('1a', '^\\i\\c*$')", b(false)),
        ("matches('-a', '^\\i\\c*$')", b(false)),
        ("matches('a b', '^\\i\\c*$')", b(false)),
        ("matches('a', '\\I')", b(false)),
        ("matches('1', '\\I')", b(true)),
        ("matches('a-', '^\\i\\C$')", b(false)),
        ("matches('a ', '^\\i\\C$')", b(true)),
        ("matches('-', '\\C')", b(false)),
        ("matches('<', '\\C')", b(true)),
        ("matches('1', '[\\i]')", b(false)),
        ("matches('b', '[\\i]')", b(true)),
        ("matches('1', '^[\\c]$')", b(true)),
        ("matches('1', '^[\\I]$')", b(true)),
        ("matches('a', '^[\\I]$')", b(false)),
        ("matches('-', '^[\\C0-9]$')", b(false)),
        ("matches('5', '^[\\C0-9]$')", b(true)),
        ("matches('1', '^[^\\i]$')", b(true)),
        ("matches('a', '^[^\\i]$')", b(false)),
        ("matches('b', '^[\\i-[a]]$')", b(true)),
        ("matches('a', '^[\\i-[a]]$')", b(false)),
        ("matches('a', '^[\\c-[\\d]]$')", b(true)),
        ("matches('1', '^[\\c-[\\d]]$')", b(false)),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }
}

#[test]
fn name_classes_ignore_pattern_whitespace_under_x() {
    assert_eq!(run("matches('a1', '\\i \\c', 'x')"), Ok(b(true)));
    assert_eq!(run("matches('a1', '^[\\i\\c] +$', 'x')"), Ok(b(true)));
    assert_eq!(run("matches('a 1', '^[\\i\\c] +$', 'x')"), Ok(b(false)));
}

#[test]
fn rejected_constructs() {
    let patterns = [
        "(a)\\1",
        "\\p{IsBasicLatin}",
        "\\P{IsBasicLatin}",
        "\\p{l}",
        "\\p{Greek}",
        "\\P{Greek}",
    ];
    for pattern in patterns {
        assert_eq!(
            run(&format!("matches('a', '{pattern}')")),
            Err("compile:FORX0002".into()),
            "{pattern}"
        );
        assert_eq!(
            run_with("matches('a', $v)", pattern),
            Err("FORX0002".into()),
            "{pattern}"
        );
    }
}

#[test]
fn dot_excludes_both_line_breaks() {
    let rows = [
        ("matches('a\rb', 'a.b')", b(false)),
        ("matches('a\rb', 'a.b', 's')", b(true)),
        ("matches('a\rb', 'a[.]b')", b(false)),
        ("matches('a.b', 'a[.]b')", b(true)),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }
}

#[test]
fn only_xpath_escapes_and_groups_pass() {
    let rows = [
        ("matches('a\tb', 'a\\tb')", Ok(b(true))),
        ("matches('a.b', 'a\\.b')", Ok(b(true))),
        ("matches('axb', 'a\\.b')", Ok(b(false))),
        ("matches('1', '\\d')", Ok(b(true))),
        ("matches('a', '\\d')", Ok(b(false))),
        ("matches('a', '\\D')", Ok(b(true))),
        ("matches('1', '\\D')", Ok(b(false))),
        ("matches('A', '\\p{Lu}')", Ok(b(true))),
        ("matches('a', '\\p{Lu}')", Ok(b(false))),
        ("matches('a', '\\P{Lu}')", Ok(b(true))),
        ("matches('A', '\\P{Lu}')", Ok(b(false))),
        ("matches('ab', '(?:a)b')", Ok(b(true))),
        ("matches('A', '\\x41')", Err("compile:FORX0002".into())),
        ("matches('a', '\\a')", Err("compile:FORX0002".into())),
        ("matches('a', 'a\\b')", Err("compile:FORX0002".into())),
        ("matches('a', 'a\\B')", Err("compile:FORX0002".into())),
        ("matches('a', '\\Aa')", Err("compile:FORX0002".into())),
        ("matches('a', 'a\\z')", Err("compile:FORX0002".into())),
        ("matches('A', '(?i)a')", Err("compile:FORX0002".into())),
        ("matches('a', '(?P<n>a)')", Err("compile:FORX0002".into())),
        ("matches('a', '(?=a)')", Err("compile:FORX0002".into())),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), expected, "{expr}");
    }
}

#[test]
fn single_char_escapes_match_their_character() {
    let escapes = [
        ('n', '\n'),
        ('r', '\r'),
        ('t', '\t'),
        ('\\', '\\'),
        ('|', '|'),
        ('.', '.'),
        ('-', '-'),
        ('^', '^'),
        ('?', '?'),
        ('*', '*'),
        ('+', '+'),
        ('{', '{'),
        ('}', '}'),
        ('(', '('),
        (')', ')'),
        ('[', '['),
        (']', ']'),
        ('$', '$'),
    ];
    for (escape, literal) in escapes {
        assert_eq!(
            run(&format!("matches('{literal}', '^\\{escape}$')")),
            Ok(b(true)),
            "\\{escape}"
        );
        assert_eq!(
            run(&format!("matches('x', '^\\{escape}$')")),
            Ok(b(false)),
            "\\{escape}"
        );
    }
}

#[test]
fn an_unterminated_property_is_rejected() {
    assert_eq!(run("matches('a', '\\p{L')"), Err("compile:FORX0002".into()));
}

#[test]
fn invalid_literal_fails_at_compile() {
    assert_eq!(
        run("if (false()) then matches('a', '(') else true()"),
        Err("compile:FORX0002".into())
    );
}

#[test]
fn replace_expands_groups() {
    let rows = [
        ("replace('abc', '(b)', '[$1]')", Ok(strings(&["a[b]c"]))),
        ("replace('abc', 'b', '<$0>')", Ok(strings(&["a<b>c"]))),
        ("replace('abc', '(b)', '$12')", Ok(strings(&["ab2c"]))),
        ("replace('ac', '(b)?c', '[$1]')", Ok(strings(&["a[]"]))),
        ("replace('abc', 'b', '\\$')", Ok(strings(&["a$c"]))),
        ("replace('abc', 'b', '\\\\')", Ok(strings(&["a\\c"]))),
        ("replace('a', 'a', '\\x')", Err("FORX0004".into())),
        ("replace('a', 'a', '$')", Err("FORX0004".into())),
        ("replace('a.b', '.', '$1', 'q')", Ok(strings(&["a$1b"]))),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), expected, "{expr}");
    }
}

#[test]
fn tokenize_splits() {
    let rows = [
        ("tokenize('30 58', '\\s')", strings(&["30", "58"])),
        ("tokenize(' a', ' ')", strings(&["", "a"])),
        ("tokenize('a ', ' ')", strings(&["a", ""])),
        ("tokenize('a B c', 'b', 'i')", strings(&["a ", " c"])),
        ("tokenize((), 'a')", strings(&[])),
        ("tokenize('', 'a')", strings(&[])),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }
}

#[test]
fn an_empty_sequence_is_not_a_pattern_or_flags() {
    let rows = [
        "matches('a', ())",
        "matches('a', 'a', ())",
        "replace('a', (), 'b')",
        "replace('a', 'a', ())",
        "replace('a', 'a', 'b', ())",
        "tokenize('a', ())",
        "tokenize('a', 'a', ())",
    ];
    for expr in rows {
        assert_eq!(run(expr), Err("XPTY0004".into()), "{expr}");
    }
}

#[test]
fn escaped_backslash_is_not_a_construct() {
    let rows = [
        (r"matches('\1', '\\1')", b(true)),
        (r"matches('\i', '\\i')", b(true)),
        ("matches('[', '[\\[]')", b(true)),
        ("matches('a', '\\p{L}')", b(true)),
        ("matches('1', '\\p{L}')", b(false)),
        ("matches('1', '\\P{L}')", b(true)),
        ("matches('m', '[a-z]')", b(true)),
        ("matches('-', '[a-z]')", b(false)),
        ("matches('-', '[a\\-z]')", b(true)),
        ("matches('b', '[a\\-z]')", b(false)),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }
}

#[test]
fn replace_and_tokenize_flags_and_dynamic_errors() {
    let rows = [
        ("replace('aXb', 'x', '-', 'i')", Ok(strings(&["a-b"]))),
        ("replace('a.b', '.', '$', 'q')", Ok(strings(&["a$b"]))),
        ("replace('a.b', '.', $v, 'q')", Ok(strings(&["a\\xb"]))),
        ("replace('a\nb', 'a.b', '-', 's')", Ok(strings(&["-"]))),
        ("replace('a', 'a', $v)", Err("FORX0004".into())),
        ("replace('a', 'a', 'b', $v)", Err("FORX0001".into())),
        ("tokenize('a.b', '.', 'q')", Ok(strings(&["a", "b"]))),
        ("tokenize('aXb', 'x', 'i')", Ok(strings(&["a", "b"]))),
        ("tokenize('a.b', '.', $v)", Err("FORX0001".into())),
    ];
    for (expr, expected) in rows {
        assert_eq!(run_with(expr, "\\x"), expected, "{expr}");
    }
}

#[test]
fn wrong_arity_and_argument_types() {
    let rows = [
        ("matches('a')", "matches#1"),
        ("matches('a', 'a', 'i', 'i')", "matches#4"),
        ("replace('a', 'a')", "replace#2"),
        ("replace('a', 'a', 'b', 'i', 'i')", "replace#5"),
        ("tokenize('a')", "tokenize#1"),
        ("tokenize('a', 'a', 'i', 'i')", "tokenize#4"),
    ];
    for (expr, signature) in rows {
        assert_eq!(
            run(expr),
            Err(format!("unknown function Q{{{FN_NAMESPACE}}}{signature}")),
            "{expr}"
        );
    }

    let rows = [
        "matches(('a', 'b'), 'a')",
        "matches('a', ('a', 'b'))",
        "matches('a', 'a', ('i', 'i'))",
        "replace('a', 'a', ('b', 'c'))",
        "tokenize(('a', 'b'), 'a')",
    ];
    for expr in rows {
        assert_eq!(run(expr), Err("XPTY0004".into()), "{expr}");
    }
}

#[test]
fn size_limit_is_forx0002() {
    let pattern = "((a{100}){100}){100}";

    assert_eq!(
        run(&format!("matches('a', '{pattern}')")),
        Err("compile:FORX0002".into())
    );
    assert_eq!(
        run_with("matches('a', $v)", pattern),
        Err("FORX0002".into())
    );
}

#[test]
fn empty_matching_patterns() {
    let rows = [
        ("tokenize('a', 'x*')", Err("compile:FORX0003".into())),
        ("replace('a', 'x*', 'y')", Err("compile:FORX0003".into())),
        ("tokenize('a', $v)", Err("FORX0003".into())),
        ("replace('a', $v, 'y')", Err("FORX0003".into())),
        ("matches('a', 'x*')", Ok(b(true))),
    ];
    for (expr, expected) in rows {
        assert_eq!(run_with(expr, "x*"), expected, "{expr}");
    }
}

/// The atomic values of `expr` on `<r/>`, nodes left out. The error is `compile:<code>` for an
/// invalid regular expression, else the text of another parse or compile error, else the bare
/// code of a dynamic error.
fn run(expr: &str) -> Result<Vec<AtomicValue>, String> {
    run_with(expr, "")
}

/// Like [`run`] with `$v` bound to the string `value`, so a pattern taken from it is dynamic.
fn run_with(expr: &str, value: &str) -> Result<Vec<AtomicValue>, String> {
    let doc = roxmltree::Document::parse("<r/>").map_err(|err| err.to_string())?;
    let ctx = factur_x_context().variable(QName::local("v"));
    let ast = Expr::parse(expr).map_err(|err| err.to_string())?;
    let program = Program::compile(&ast, &ctx).map_err(|err| match err {
        CompileError::InvalidRegex { code, .. } => format!("compile:{code}"),
        err => err.to_string(),
    })?;
    let context = DynamicContext::new(RoxNode::root(&doc)).variable(
        QName::local("v"),
        Sequence::from(AtomicValue::String(value.into())),
    );
    let sequence = program
        .evaluate(&context)
        .map_err(|err| err.code.to_string())?;

    Ok(sequence
        .into_items()
        .into_iter()
        .filter_map(|item| match item {
            xsd_parser_xpath::Item::Atomic(value) => Some(value),
            xsd_parser_xpath::Item::Node(_) => None,
        })
        .collect())
}

struct HostTokenize;

impl FunctionSignatures for HostTokenize {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(FN_NAMESPACE, "tokenize") && arity == 2
    }
}

impl<'a, N> FunctionResolver<'a, N> for HostTokenize {
    fn call(
        &'a self,
        _name: &QName,
        _args: &[Sequence<N>],
        _ctx: &DynamicContext<'a, N>,
    ) -> Result<Sequence<N>, EvalError> {
        Err(EvalError::new("HOST", "the host function was called"))
    }
}

fn b(value: bool) -> Vec<AtomicValue> {
    vec![AtomicValue::Boolean(value)]
}

fn strings(values: &[&str]) -> Vec<AtomicValue> {
    values
        .iter()
        .map(|value| AtomicValue::String((*value).into()))
        .collect()
}
