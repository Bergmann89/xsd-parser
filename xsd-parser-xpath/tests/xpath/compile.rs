use xsd_parser_xpath::{CompileError, Expr, Program, QName, StaticContext, FN_NAMESPACE};

use crate::utils::{corpus, factur_x_context};

#[test]
fn corpus_compiles() {
    let ctx = factur_x_context();
    let mut failures = Vec::new();
    for xpath in corpus() {
        let result = Program::compile(&Expr::parse(&xpath).unwrap(), &ctx);
        match (UNSUPPORTED.contains(&xpath.as_str()), result) {
            (false, Err(err)) => failures.push(format!("{err}: {xpath}")),
            (true, Ok(_)) => failures.push(format!("listed as unsupported but compiles: {xpath}")),
            _ => {}
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert!(UNSUPPORTED.is_empty());
}

#[test]
fn program_is_send_and_sync() {
    fn check<T: Send + Sync>() {}
    check::<Program>();
}

#[test]
fn unknown_function() {
    assert_eq!(
        compile("foo(1)").unwrap_err(),
        CompileError::UnknownFunction {
            name: QName::new(FN_NAMESPACE, "foo"),
            arity: 1
        }
    );
    assert!(matches!(
        compile("count(1, 2)"),
        Err(CompileError::UnknownFunction { arity: 2, .. })
    ));
    assert!(matches!(
        compile("xs:date('2020-01-01')"),
        Err(CompileError::UnknownFunction { .. })
    ));
    assert!(matches!(
        Program::compile(
            &Expr::parse("document('x')").unwrap(),
            &StaticContext::new()
        ),
        Err(CompileError::UnknownFunction { .. })
    ));
}

#[test]
fn unknown_prefix_and_undeclared_variable() {
    assert_eq!(
        compile("bad:a").unwrap_err(),
        CompileError::UnknownPrefix {
            prefix: "bad".into()
        }
    );
    assert_eq!(
        compile("bad:f()").unwrap_err(),
        CompileError::UnknownPrefix {
            prefix: "bad".into()
        }
    );
    assert_eq!(
        compile("$x").unwrap_err(),
        CompileError::UndeclaredVariable {
            name: QName::local("x")
        }
    );
    assert!(compile("$v").is_ok());
    assert!(compile("for $x in (1, 2) return $x").is_ok());
    assert_eq!(
        compile("(for $x in (1, 2) return $x), $x").unwrap_err(),
        CompileError::UndeclaredVariable {
            name: QName::local("x")
        }
    );
}

#[test]
fn unsupported_constructs() {
    for input in [
        "map { 'a': 1 }",
        "[1, 2]",
        "array { 1 }",
        "'a' => upper-case()",
        "(1, 2) ! string()",
        "function($x) { $x }",
        "count#1",
        "'a' || 'b'",
        "let $x := 1 return $x",
        "a/comment()",
        "a/processing-instruction()",
        "a/namespace-node()",
        "namespace::*",
        "substring(?, 1)",
        "$v?a",
        "1 = 1 = 1",
        "1 cast as xs:date",
        "a/schema-element(b)",
        "99999999999999999999",
    ] {
        assert!(unsupported(input), "{input}: {:?}", compile(input));
    }
}

#[test]
fn supported_constructs_compile() {
    for input in [
        "/",
        "//a",
        "a//b",
        "../@x",
        "p:a/p:*/*:b",
        "*",
        "a[1][@x]",
        "(1, 2)[. > 1]",
        "a/text()",
        "a/node()",
        "element(a)",
        "attribute()",
        "self::document-node()",
        "ancestor::a",
        "preceding-sibling::*[1]",
        "1 to 3",
        "a | b",
        "a intersect b",
        "a except b",
        "-1",
        "+1",
        "1 eq 1",
        "1 = 1",
        "a is b",
        "a << b",
        "if (1) then 2 else 3",
        "some $x in (1, 2) satisfies $x",
        "every $x in (1, 2), $y in (3) satisfies $x",
        "'1' cast as xs:integer?",
        "'1' castable as xs:double",
        "1 instance of xs:integer+",
        "a treat as element()*",
        "() instance of empty-sequence()",
        "fn:count(a)",
        "Q{http://www.w3.org/2005/xpath-functions}count(a)",
        "xs:decimal('1')",
        "concat('a', 'b', 'c', 'd')",
        "1.5",
        "1e3",
    ] {
        assert!(compile(input).is_ok(), "{input}: {:?}", compile(input));
    }
}

/// Corpus lines that are known not to compile. Expected to stay empty.
const UNSUPPORTED: &[&str] = &[];

fn compile(input: &str) -> Result<Program, CompileError> {
    let ctx = factur_x_context()
        .namespace("p", "urn:p")
        .variable(QName::local("v"));

    Program::compile(&Expr::parse(input).unwrap(), &ctx)
}

fn unsupported(input: &str) -> bool {
    matches!(compile(input), Err(CompileError::Unsupported { .. }))
}
