use xsd_parser_xpath::{
    CompileError, Expr, FunctionBody, FunctionDefinition, FunctionLibrary, FunctionResult, Program,
    QName, StaticContext, FN_NAMESPACE,
};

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

#[test]
fn free_variables_are_the_names_not_bound_inside() {
    let names = |input: &str| -> Vec<String> {
        variables_of(input)
            .variables()
            .into_iter()
            .map(|name| name.local)
            .collect()
    };

    assert_eq!(names("$a + count(for $b in $c return $b)"), ["a", "c"]);
    assert_eq!(names("some $x in $y satisfies $x"), ["y"]);
    assert_eq!(names("for $x in $x return $x"), ["x"]);
    assert_eq!(names("let $x := $a return $x"), ["a"]);
    assert_eq!(names("let $x := $x return $x"), ["x"]);
    assert_eq!(names("/r/a[@n = $b]/c[$a]"), ["a", "b"]);
    assert_eq!(names("(/r/a)[$c]"), ["c"]);
    assert!(names("1 + count(/r)").is_empty());
}

#[test]
fn boolean_valued_programs_are_never_numbers() {
    for input in ["$a = 1", "exists(/r)", "/r/a", "not($a)"] {
        assert!(variables_of(input).is_boolean_valued(), "{input}");
    }
    for input in ["1", "$a", "count(/r)", "$a + 1"] {
        assert!(!variables_of(input).is_boolean_valued(), "{input}");
    }
}

#[test]
fn a_call_reads_the_globals_of_the_function_and_of_the_functions_it_calls() {
    let function =
        |name: &str, params: &[&str], result: Option<&str>, body: &str| FunctionDefinition {
            name: QName::new("urn:test:u", name),
            params: params
                .iter()
                .map(|param| (QName::local(*param), None))
                .collect(),
            result: result.map(str::to_owned),
            body: FunctionBody {
                variables: Vec::new(),
                result: FunctionResult::Sequence(body.into()),
            },
            namespaces: Vec::new(),
        };
    let ctx = ["a", "b", "c"]
        .into_iter()
        .fold(StaticContext::new(), |ctx, name| {
            ctx.variable(QName::local(name))
        })
        .namespace("u", "urn:test:u");
    let definitions = vec![
        function("reads-a", &[], None, "$a + 1"),
        function("reads-b-and-calls", &["a"], None, "$a + $b + u:reads-a()"),
        function("test", &["n"], Some("xs:boolean"), "$n = 1"),
    ];
    let library = FunctionLibrary::compile(definitions, &ctx).unwrap();
    let ctx = ctx.library(library);
    let names = |input: &str| -> Vec<String> {
        Program::compile(&Expr::parse(input).unwrap(), &ctx)
            .unwrap()
            .variables()
            .into_iter()
            .map(|name| name.local)
            .collect()
    };

    assert_eq!(names("u:reads-a()"), ["a"]);
    assert_eq!(names("u:reads-b-and-calls($c)"), ["a", "b", "c"]);
    assert_eq!(names("for $a in 1 return u:reads-a()"), ["a"]);
    assert!(Program::compile(&Expr::parse("u:test(1)").unwrap(), &ctx)
        .unwrap()
        .is_boolean_valued());
    assert!(
        !Program::compile(&Expr::parse("u:reads-a()").unwrap(), &ctx)
            .unwrap()
            .is_boolean_valued()
    );
}

/// Corpus lines that are known not to compile. Expected to stay empty.
const UNSUPPORTED: &[&str] = &[];

fn compile(input: &str) -> Result<Program, CompileError> {
    let ctx = factur_x_context()
        .namespace("p", "urn:p")
        .variable(QName::local("v"));

    Program::compile(&Expr::parse(input).unwrap(), &ctx)
}

fn variables_of(input: &str) -> Program {
    let ctx = ["a", "b", "c", "x", "y"]
        .into_iter()
        .fold(StaticContext::new(), |ctx, name| {
            ctx.variable(QName::local(name))
        });

    Program::compile(&Expr::parse(input).unwrap(), &ctx).unwrap()
}

fn unsupported(input: &str) -> bool {
    matches!(compile(input), Err(CompileError::Unsupported { .. }))
}
