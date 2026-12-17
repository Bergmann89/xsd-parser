use std::error::Error;

use xsd_parser_types::xml::Integer;
use xsd_parser_xpath::{
    CompileError, Expr, FunctionDefinition, FunctionLibrary, Program, QName, StaticContext,
    FN_NAMESPACE,
};

use crate::utils::{self, corpus, factur_x_context};

#[test]
fn corpus_compiles() -> Result<(), Box<dyn Error>> {
    let ctx = factur_x_context();
    let mut failures = Vec::new();
    for xpath in corpus() {
        let result = Program::compile(&Expr::parse(&xpath)?, &ctx);
        if let Err(err) = result {
            failures.push(format!("{err}: {xpath}"));
        }
    }

    assert!(failures.is_empty(), "{failures:#?}");

    Ok(())
}

#[test]
fn program_is_send_and_sync() {
    fn check<T>()
    where
        T: Send + Sync,
    {
    }
    check::<Program>();
}

#[test]
fn unknown_function() -> Result<(), Box<dyn Error>> {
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
        compile("xs:unknown('2020-01-01')"),
        Err(CompileError::UnknownFunction { .. })
    ));
    assert!(matches!(
        Program::compile(&Expr::parse("document('x')")?, &StaticContext::new()),
        Err(CompileError::UnknownFunction { .. })
    ));

    Ok(())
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
    let too_long = "9".repeat(Integer::MAX_DIGITS + 1);

    for input in [
        "a/comment()",
        "a/processing-instruction()",
        "a/namespace-node()",
        "namespace::*",
        "1 = 1 = 1",
        "1 cast as xs:anyAtomicType",
        "a/schema-element(b)",
        too_long.as_str(),
    ] {
        assert!(unsupported(input), "{input}: {:?}", compile(input));
    }
}

#[test]
fn integer_literals_have_up_to_the_digit_limit() {
    assert!(compile(&"9".repeat(Integer::MAX_DIGITS)).is_ok());
    assert!(compile("99999999999999999999").is_ok());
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
        "(1, 2) ! string()",
        "a ! b ! c",
        "a ! (. + 1) ! (b, @c)",
        "$v ! ..",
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
        "'a' || 'b' || (: c :) 'c'",
        "a || b = c",
        "1.5",
        "1e3",
    ] {
        assert!(compile(input).is_ok(), "{input}: {:?}", compile(input));
    }
}

#[test]
fn free_variables_are_the_names_not_bound_inside() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        free_names("$a + count(for $b in $c return $b)")?,
        ["a", "c"]
    );
    assert_eq!(free_names("some $x in $y satisfies $x")?, ["y"]);
    assert_eq!(free_names("for $x in $x return $x")?, ["x"]);
    assert_eq!(free_names("let $x := $a return $x")?, ["a"]);
    assert_eq!(free_names("let $x := $x return $x")?, ["x"]);
    assert_eq!(free_names("$a ! (. + $b) ! $c")?, ["a", "b", "c"]);
    assert_eq!(free_names("for $x in $a return $x ! (. + $b)")?, ["a", "b"]);
    assert_eq!(free_names("/r/a[@n = $b]/c[$a]")?, ["a", "b"]);
    assert_eq!(free_names("(/r/a)[$c]")?, ["c"]);
    assert!(free_names("1 + count(/r)")?.is_empty());

    Ok(())
}

#[test]
fn boolean_valued_programs_are_never_numbers() -> Result<(), Box<dyn Error>> {
    for input in ["$a = 1", "exists(/r)", "/r/a", "not($a)"] {
        assert!(variables_of(input)?.is_boolean_valued(), "{input}");
    }

    for input in ["1", "$a", "count(/r)", "$a + 1"] {
        assert!(!variables_of(input)?.is_boolean_valued(), "{input}");
    }

    Ok(())
}

#[test]
fn a_call_reads_the_globals_of_the_function_and_of_the_functions_it_calls(
) -> Result<(), Box<dyn Error>> {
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
    let library = FunctionLibrary::compile(definitions, &ctx)?;
    let ctx = ctx.library(library);

    assert_eq!(called_names(&ctx, "u:reads-a()")?, ["a"]);
    assert_eq!(
        called_names(&ctx, "u:reads-b-and-calls($c)")?,
        ["a", "b", "c"]
    );
    assert_eq!(called_names(&ctx, "for $a in 1 return u:reads-a()")?, ["a"]);
    assert!(Program::compile(&Expr::parse("u:test(1)")?, &ctx)?.is_boolean_valued());
    assert!(!Program::compile(&Expr::parse("u:reads-a()")?, &ctx)?.is_boolean_valued());

    Ok(())
}

fn compile(input: &str) -> Result<Program, CompileError> {
    let ctx = factur_x_context()
        .namespace("p", "urn:p")
        .variable(QName::local("v"));

    Program::compile(&Expr::parse(input).unwrap(), &ctx)
}

fn variables_of(input: &str) -> Result<Program, Box<dyn Error>> {
    let ctx = ["a", "b", "c", "x", "y"]
        .into_iter()
        .fold(StaticContext::new(), |ctx, name| {
            ctx.variable(QName::local(name))
        });

    Ok(Program::compile(&Expr::parse(input)?, &ctx)?)
}

/// The names of the variables `input` reads.
fn free_names(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(variable_names(&variables_of(input)?))
}

/// The names of the variables the call of a function in `ctx` reads.
fn called_names(ctx: &StaticContext<'_>, input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(variable_names(&Program::compile(
        &Expr::parse(input)?,
        ctx,
    )?))
}

fn variable_names(program: &Program) -> Vec<String> {
    program
        .variables()
        .into_iter()
        .map(|name| name.local)
        .collect()
}

fn function(name: &str, params: &[&str], result: Option<&str>, body: &str) -> FunctionDefinition {
    utils::function("urn:test:u", name, params, result, body)
}

fn unsupported(input: &str) -> bool {
    matches!(compile(input), Err(CompileError::Unsupported { .. }))
}
