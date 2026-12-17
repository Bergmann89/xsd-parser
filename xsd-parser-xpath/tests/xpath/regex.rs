use std::error::Error;

use roxmltree::Document;
use xsd_parser_xpath::{
    AtomicValue, CompileError, DynamicContext, EvalError, Expr, FunctionResolver,
    FunctionSignatures, Item, Program, QName, RoxNode, Sequence, StaticContext, FN_NAMESPACE,
};

use crate::utils::factur_x_context;

#[test]
fn matches_finds_a_plain_pattern() {
    assert_eq!(run("matches('abc', 'b')"), Ok(boolean(true)));
    assert_eq!(run("matches('abc', '^b')"), Ok(boolean(false)));
    assert_eq!(run("matches((), 'a')"), Ok(boolean(false)));
    assert_eq!(run("matches((), '^$')"), Ok(boolean(true)));
}

#[test]
fn a_host_tokenize_is_not_called() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse("<r/>")?;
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
        ("matches('a\nb', 'a.b')", boolean(false)),
        ("matches('a\nb', 'a.b', 's')", boolean(true)),
        ("matches('a\nb', '^b')", boolean(false)),
        ("matches('a\nb', '^b', 'm')", boolean(true)),
        ("matches('A', 'a')", boolean(false)),
        ("matches('A', 'a', 'i')", boolean(true)),
        ("matches('ab', 'a b', 'x')", boolean(true)),
        ("matches('a#b', 'a#b', 'x')", boolean(true)),
        ("matches('#', '[# ]', 'x')", boolean(true)),
        ("matches(' ', '[# ]', 'x')", boolean(true)),
        ("matches('a b', 'a\\sb', 'x')", boolean(true)),
        ("matches('a\u{a0}b', 'a\u{a0}b', 'x')", boolean(true)),
        ("matches('a\u{a0}b', 'a[\u{a0}]b', 'x')", boolean(true)),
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
        ("matches('a.b', '.', 'q')", boolean(true)),
        ("matches('axb', 'a.b', 'q')", boolean(false)),
        ("matches('A.B', 'a.b', 'iq')", boolean(true)),
        ("matches('a b', 'a b', 'qx')", boolean(true)),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }
}

#[test]
fn xpath_classes() {
    let rows = [
        ("matches('\u{a0}', '\\s')", boolean(false)),
        ("matches(' ', '\\s')", boolean(true)),
        ("matches('a', '\\w')", boolean(true)),
        ("matches('.', '\\w')", boolean(false)),
        ("matches('.', '\\W')", boolean(true)),
        ("matches('a', '\\S')", boolean(true)),
        ("matches(' ', '\\S')", boolean(false)),
        ("matches(' ', '[\\s]')", boolean(true)),
        ("matches('a', '[^\\s]')", boolean(true)),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }
}

#[test]
fn class_operators() {
    let rows = [
        ("matches('&', '[a&&b]')", Ok(boolean(true))),
        ("matches('a', '[a&&b]')", Ok(boolean(true))),
        ("matches('b', '[a&&b]')", Ok(boolean(true))),
        ("matches('~', '[a~~b]')", Ok(boolean(true))),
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
        ("matches('b', '^[a-z-[aeiou]]$')", Ok(boolean(true))),
        ("matches('e', '^[a-z-[aeiou]]$')", Ok(boolean(false))),
        ("matches('B', '^[a-z-[aeiou]]$')", Ok(boolean(false))),
        ("matches('b', '^[a-z-[a-c-[b]]]$')", Ok(boolean(true))),
        ("matches('a', '^[a-z-[a-c-[b]]]$')", Ok(boolean(false))),
        ("matches('d', '^[a-z-[a-c-[b]]]$')", Ok(boolean(true))),
        ("matches('1', '^[^a-z-[aeiou]]$')", Ok(boolean(true))),
        ("matches('e', '^[^a-z-[aeiou]]$')", Ok(boolean(false))),
        ("matches('1', '^[^a-z-[0-4]]$')", Ok(boolean(false))),
        ("matches('5', '^[^a-z-[0-4]]$')", Ok(boolean(true))),
        ("matches('a', '^[a-z-[^a-c-[b]]]$')", Ok(boolean(true))),
        ("matches('b', '^[a-z-[^a-c-[b]]]$')", Ok(boolean(true))),
        ("matches('d', '^[a-z-[^a-c-[b]]]$')", Ok(boolean(false))),
        ("matches('b', '^[^a-z-[aeiou]]$')", Ok(boolean(false))),
        ("matches('-', '^[-a-[a]]$')", Ok(boolean(true))),
        ("matches('a', '^[-a-[a]]$')", Ok(boolean(false))),
        ("matches('b', '^[a-z-[^b]]$')", Ok(boolean(true))),
        ("matches('c', '^[a-z-[^b]]$')", Ok(boolean(false))),
        ("matches('x', '^[a-z-[\\p{Ll}]]$')", Ok(boolean(false))),
        ("matches('b', '^[a-z-[a]]+$')", Ok(boolean(true))),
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
        ("matches('a:b-c.d_1', '^\\i\\c*$')", boolean(true)),
        ("matches('_x', '^\\i\\c*$')", boolean(true)),
        ("matches('\u{e4}\u{b7}', '^\\i\\c*$')", boolean(true)),
        ("matches('1a', '^\\i\\c*$')", boolean(false)),
        ("matches('-a', '^\\i\\c*$')", boolean(false)),
        ("matches('a b', '^\\i\\c*$')", boolean(false)),
        ("matches('a', '\\I')", boolean(false)),
        ("matches('1', '\\I')", boolean(true)),
        ("matches('a-', '^\\i\\C$')", boolean(false)),
        ("matches('a ', '^\\i\\C$')", boolean(true)),
        ("matches('-', '\\C')", boolean(false)),
        ("matches('<', '\\C')", boolean(true)),
        ("matches('1', '[\\i]')", boolean(false)),
        ("matches('b', '[\\i]')", boolean(true)),
        ("matches('1', '^[\\c]$')", boolean(true)),
        ("matches('1', '^[\\I]$')", boolean(true)),
        ("matches('a', '^[\\I]$')", boolean(false)),
        ("matches('-', '^[\\C0-9]$')", boolean(false)),
        ("matches('5', '^[\\C0-9]$')", boolean(true)),
        ("matches('1', '^[^\\i]$')", boolean(true)),
        ("matches('a', '^[^\\i]$')", boolean(false)),
        ("matches('b', '^[\\i-[a]]$')", boolean(true)),
        ("matches('a', '^[\\i-[a]]$')", boolean(false)),
        ("matches('a', '^[\\c-[\\d]]$')", boolean(true)),
        ("matches('1', '^[\\c-[\\d]]$')", boolean(false)),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }
}

#[test]
fn name_classes_ignore_pattern_whitespace_under_x() {
    assert_eq!(run("matches('a1', '\\i \\c', 'x')"), Ok(boolean(true)));
    assert_eq!(run("matches('a1', '^[\\i\\c] +$', 'x')"), Ok(boolean(true)));
    assert_eq!(
        run("matches('a 1', '^[\\i\\c] +$', 'x')"),
        Ok(boolean(false))
    );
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
        ("matches('a\rb', 'a.b')", boolean(false)),
        ("matches('a\rb', 'a.b', 's')", boolean(true)),
        ("matches('a\rb', 'a[.]b')", boolean(false)),
        ("matches('a.b', 'a[.]b')", boolean(true)),
    ];
    for (expr, expected) in rows {
        assert_eq!(run(expr), Ok(expected), "{expr}");
    }
}

#[test]
fn only_xpath_escapes_and_groups_pass() {
    let rows = [
        ("matches('a\tb', 'a\\tb')", Ok(boolean(true))),
        ("matches('a.b', 'a\\.b')", Ok(boolean(true))),
        ("matches('axb', 'a\\.b')", Ok(boolean(false))),
        ("matches('1', '\\d')", Ok(boolean(true))),
        ("matches('a', '\\d')", Ok(boolean(false))),
        ("matches('a', '\\D')", Ok(boolean(true))),
        ("matches('1', '\\D')", Ok(boolean(false))),
        ("matches('A', '\\p{Lu}')", Ok(boolean(true))),
        ("matches('a', '\\p{Lu}')", Ok(boolean(false))),
        ("matches('a', '\\P{Lu}')", Ok(boolean(true))),
        ("matches('A', '\\P{Lu}')", Ok(boolean(false))),
        ("matches('ab', '(?:a)b')", Ok(boolean(true))),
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
            Ok(boolean(true)),
            "\\{escape}"
        );
        assert_eq!(
            run(&format!("matches('x', '^\\{escape}$')")),
            Ok(boolean(false)),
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
        (r"matches('\1', '\\1')", boolean(true)),
        (r"matches('\i', '\\i')", boolean(true)),
        ("matches('[', '[\\[]')", boolean(true)),
        ("matches('a', '\\p{L}')", boolean(true)),
        ("matches('1', '\\p{L}')", boolean(false)),
        ("matches('1', '\\P{L}')", boolean(true)),
        ("matches('m', '[a-z]')", boolean(true)),
        ("matches('-', '[a-z]')", boolean(false)),
        ("matches('-', '[a\\-z]')", boolean(true)),
        ("matches('b', '[a\\-z]')", boolean(false)),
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
        ("matches('a', 'x*')", Ok(boolean(true))),
    ];
    for (expr, expected) in rows {
        assert_eq!(run_with(expr, "x*"), expected, "{expr}");
    }
}

/// The atomic values of `expr` on `<r/>`, or the error as text.
fn run(expr: &str) -> Result<Vec<AtomicValue>, String> {
    run_with(expr, "")
}

/// Like [`run`] with `$v` bound to the string `value`, so a pattern taken from it is dynamic.
fn run_with(expr: &str, value: &str) -> Result<Vec<AtomicValue>, String> {
    let doc = Document::parse("<r/>").map_err(|err| err.to_string())?;
    let ctx = factur_x_context().variable(QName::local("v"));
    let ast = Expr::parse(expr).map_err(|err| err.to_string())?;
    let program = Program::compile(&ast, &ctx).map_err(|err| match err {
        CompileError::InvalidRegex { code, .. } => format!("compile:{code}"),
        err => err.to_string(),
    })?;
    let context = DynamicContext::new(RoxNode::root(&doc)).variable(
        QName::local("v"),
        Sequence::from(AtomicValue::from(value.to_owned())),
    );
    let sequence = program
        .evaluate(&context)
        .map_err(|err| err.code.to_string())?;

    Ok(sequence
        .into_items()
        .into_iter()
        .filter_map(|item| match item {
            Item::Atomic(value) => Some(value),
            Item::Node(_) => None,
        })
        .collect())
}

struct HostTokenize;

impl FunctionSignatures for HostTokenize {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(FN_NAMESPACE, "tokenize") && arity == 2
    }
}

impl<'a, TNode> FunctionResolver<'a, TNode> for HostTokenize {
    fn call(
        &'a self,
        _name: &QName,
        _args: &[Sequence<TNode>],
        _ctx: &DynamicContext<'a, TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        Err(EvalError::new("HOST", "the host function was called"))
    }
}

fn boolean(value: bool) -> Vec<AtomicValue> {
    vec![AtomicValue::from(value)]
}

fn strings(values: &[&str]) -> Vec<AtomicValue> {
    values
        .iter()
        .map(|value| AtomicValue::from((*value).to_owned()))
        .collect()
}
