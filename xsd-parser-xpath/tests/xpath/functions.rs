use std::thread::Builder;

use xsd_parser_xpath::{
    AtomicValue as V, CompileError, DynamicContext, EvalError, Expr, FunctionBody,
    FunctionDefinition, FunctionError, FunctionLibrary, FunctionResolver, FunctionResult,
    FunctionSignatures, FunctionValue, FunctionVariable, Item, Program, QName, RoxNode, Sequence,
    StaticContext, XNode, MAX_CALL_DEPTH,
};

use crate::utils::{b, dec, err, eval, one, s, value, DocumentFunction};

const XML: &str = r#"<r xmlns:p="urn:p"><a id="1">x</a><a id="2"><b>y</b><b>z</b></a><p:c n=" 12.50 ">3</p:c><d>10</d><d>20</d><d>abc</d><u>&#228;&#246;&#252;</u></r>"#;

#[test]
fn aggregates() {
    assert_eq!(one!("count(/r/d)"), int(3));
    assert_eq!(one!("sum((1, 2, 3))"), int(6));
    assert_eq!(one!("sum(())"), int(0));
    assert_eq!(one!("sum(/r/d[position() < 3])"), V::Double(30.0));
    assert_eq!(one!("sum((1, 2.5))"), dec!("3.5"));
    assert_eq!(err!("sum(('a'))"), "FORG0006");
    assert_eq!(one!("avg((1, 2))"), dec!("1.5"));
    assert!(value!("avg(())").is_empty());
    assert_eq!(one!("min((3, 1, 2))"), int(1));
    assert_eq!(one!("max(('a', 'b'))"), V::String("b".into()));
    assert_eq!(one!("max(/r/d[position() < 3])"), V::Double(20.0));
    assert!(value!("min(())").is_empty());
    assert_eq!(err!("max((1, 'a'))"), "FORG0006");
}

#[test]
fn numeric_functions() {
    assert_eq!(one!("abs(-2)"), int(2));
    assert_eq!(one!("abs(-1.5)"), dec!("1.5"));
    assert_eq!(one!("abs(/r/d[1])"), V::Double(10.0));
    assert_eq!(one!("round(2.5)"), dec!("3"));
    assert_eq!(one!("round(-2.5)"), dec!("-2"));
    assert_eq!(one!("round(-2.5e0)"), V::Double(-2.0));
    assert_eq!(one!("round(2.4999)"), dec!("2"));
    assert_eq!(one!("round(1)"), int(1));
    assert_eq!(s!("string(round(-0.5e0))"), "-0");
    assert!(value!("round(())").is_empty());
    assert_eq!(one!("floor(-1.5)"), dec!("-2"));
    assert_eq!(one!("ceiling(1.2)"), dec!("2"));
    assert_eq!(one!("floor(1.5e0)"), V::Double(1.0));
    assert_eq!(err!("abs('1')"), "XPTY0004");
    assert_eq!(err!("round((1, 2))"), "XPTY0004");
}

#[test]
fn string_functions() {
    // Non-ASCII via Rust escapes (source stays ASCII): \u{e4} = a-umlaut, \u{c4} = A-umlaut.
    assert_eq!(one!("string-length('\u{e4}bc')"), int(3));
    assert_eq!(one!("string-length(())"), int(0));
    assert_eq!(one!("string-length(/r/u)"), int(3));
    assert_eq!(one!("/r/a[1]/string-length()"), int(1));
    assert_eq!(s!("normalize-space('  a \n b ')"), "a b");
    assert_eq!(s!("upper-case('\u{e4}b')"), "\u{c4}B");
    assert_eq!(s!("lower-case('\u{c4}B')"), "\u{e4}b");
    assert!(b!("contains('abc', 'b')"));
    assert!(b!("contains((), '')"));
    assert!(b!("starts-with('abc', 'ab')"));
    assert!(b!("ends-with('abc', 'bc')"));
    assert_eq!(s!("substring('12345', 1.5, 2.6)"), "234");
    assert_eq!(s!("substring('12345', 0, 3)"), "12");
    assert_eq!(s!("substring('motor car', 6)"), " car");
    assert_eq!(s!("substring(/r/u, 2, 1)"), "\u{f6}");
    assert_eq!(s!("substring('12345', 0e0 div 0, 3)"), "");
    assert_eq!(s!("substring-before('a.b', '.')"), "a");
    assert_eq!(s!("substring-after('198.00', '.')"), "00");
    assert_eq!(s!("substring-after('198', '.')"), "");
    assert_eq!(s!("concat('a', 1, ())"), "a1");
    assert_eq!(s!("string-join(('a', 'b'), '-')"), "a-b");
    assert_eq!(err!("concat('a', (1, 2))"), "XPTY0004");
}

#[test]
fn string_to_codepoints() {
    let codes = |expr: &str| value!(expr);

    assert_eq!(
        codes("string-to-codepoints('abc')"),
        [int(97), int(98), int(99)]
    );
    assert!(codes("string-to-codepoints('')").is_empty());
    assert!(codes("string-to-codepoints(())").is_empty());
    assert_eq!(codes("string-to-codepoints('\u{1F600}')"), [int(128_512)]);
    assert_eq!(
        codes("string-to-codepoints('a\u{e4}\u{1F600}')"),
        [int(97), int(228), int(128_512)]
    );
    assert_eq!(err!("string-to-codepoints(('a', 'b'))"), "XPTY0004");
}

#[test]
fn conversions() {
    assert_eq!(s!("string(1.0)"), "1");
    assert_eq!(s!("string(1e7)"), "1.0E7");
    assert_eq!(s!("string(0.1e0)"), "0.1");
    assert_eq!(s!("string(/r/a[2])"), "yz");
    assert_eq!(s!("/r/a[1]/string()"), "x");
    assert_eq!(one!("number('12')"), V::Double(12.0));
    assert_eq!(s!("string(number('abc'))"), "NaN");
    assert_eq!(s!("string(number(()))"), "NaN");
    assert!(!b!("boolean('')"));
    assert!(b!("boolean(/r/a)"));
    assert_eq!(err!("boolean((1, 2))"), "FORG0006");
    assert!(b!("not(())"));
    assert!(b!("true()") && !b!("false()"));
    assert!(b!("exists(/r/a)") && !b!("empty(/r/a)"));
}

#[test]
fn node_functions() {
    assert_eq!(s!("name(/r/p:c)"), "p:c");
    assert_eq!(s!("local-name(/r/p:c)"), "c");
    assert_eq!(one!("namespace-uri(/r/p:c)"), V::String("urn:p".into()));
    assert_eq!(s!("name(/r/a[1]/@id)"), "id");
    assert_eq!(s!("name(())"), "");
    assert_eq!(s!("/r/a[1]/name()"), "a");
    assert_eq!(err!("name(1)"), "XPTY0004");
    assert!(b!("root(/r/a[1]) is /"));
    assert_eq!(one!("data(/r/d[1])"), V::UntypedAtomic("10".into()));
    assert_eq!(one!("count(/r/a[position() = last()])"), int(1));
}

#[test]
fn distinct_values() {
    assert_eq!(
        value!("distinct-values((1, 1.0, '1', 2))"),
        [int(1), V::String("1".into()), int(2)]
    );
    assert_eq!(
        value!("distinct-values((/r/d[1], '10'))"),
        [V::UntypedAtomic("10".into())]
    );
    assert_eq!(
        value!("count(distinct-values((0e0 div 0, 0e0 div 0)))"),
        [int(1)]
    );
}

#[test]
fn constructors() {
    assert_eq!(one!("xs:integer('5')"), int(5));
    assert_eq!(one!("xs:untypedAtomic(5)"), V::UntypedAtomic("5".into()));
    assert_eq!(one!("xs:decimal('1.50')"), dec!("1.50"));
    assert_eq!(s!("string(xs:decimal('1.50'))"), "1.5");
    assert_eq!(one!("xs:double('INF')"), V::Double(f64::INFINITY));
    assert_eq!(err!("xs:double('inf')"), "FORG0001");
    assert!(b!("xs:boolean('1')"));
    assert_eq!(s!("xs:string(5)"), "5");
    assert!(value!("xs:decimal(())").is_empty());
    assert_eq!(one!("xs:decimal(' 1 ')"), dec!("1"));
    assert_eq!(one!("fn:count((1, 2))"), int(2));
}

struct Twice;

impl FunctionSignatures for Twice {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        // `count` tries to shadow the built-in
        (name.namespace.as_deref() == Some("urn:test") || name.local == "count") && arity == 1
    }
}

impl<'a, N> FunctionResolver<'a, N> for Twice {
    fn call(
        &'a self,
        name: &QName,
        args: &[Sequence<N>],
        _ctx: &DynamicContext<'a, N>,
    ) -> Result<Sequence<N>, EvalError> {
        if name.local == "count" {
            return Ok(Sequence::from(V::Integer(-1)));
        }
        match args[0].items() {
            [Item::Atomic(V::Integer(i))] => Ok(Sequence::from(V::Integer(i * 2))),
            _ => Err(EvalError::new("XPTY0004", "integer expected")),
        }
    }
}

#[test]
fn host_functions_and_builtin_precedence() {
    let doc = roxmltree::Document::parse("<a/>").unwrap();
    let ctx = StaticContext::new()
        .namespace("t", "urn:test")
        .resolver(&Twice);
    let run = |expr: &str| {
        let program = Program::compile(&Expr::parse(expr).unwrap(), &ctx).unwrap();
        program.evaluate(&DynamicContext::new(RoxNode::root(&doc)).resolver(&Twice))
    };
    assert_eq!(run("t:twice(21)").unwrap(), Sequence::from(V::Integer(42)));
    assert_eq!(run("count((1, 2))").unwrap(), Sequence::from(V::Integer(2)));
    assert_eq!(run("t:twice('x')").unwrap_err().code, "XPTY0004");

    let program = Program::compile(&Expr::parse("t:twice(1)").unwrap(), &ctx).unwrap();
    assert_eq!(
        program
            .evaluate(&DynamicContext::new(RoxNode::root(&doc)))
            .unwrap_err()
            .code,
        "XPST0017"
    );
}

/// A `document()` like host function: the resolver owns its code list document.
struct CodeLists {
    codedb: roxmltree::Document<'static>,
}

impl FunctionSignatures for CodeLists {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        DocumentFunction.has_function(name, arity)
    }
}

impl<'a, 'input: 'a> FunctionResolver<'a, RoxNode<'a, 'input>> for CodeLists {
    fn call(
        &'a self,
        _name: &QName,
        _args: &[Sequence<RoxNode<'a, 'input>>],
        _ctx: &DynamicContext<'a, RoxNode<'a, 'input>>,
    ) -> Result<Sequence<RoxNode<'a, 'input>>, EvalError> {
        Ok(Sequence::from(RoxNode::root(&self.codedb)))
    }
}

#[test]
fn host_documents_mix_with_the_context_document() {
    const CODEDB: &str =
        r#"<codedb><cl id="1"><enumeration value="DE"/><enumeration value="FR"/></cl></codedb>"#;

    let resolver = CodeLists {
        codedb: roxmltree::Document::parse(CODEDB).unwrap(),
    };
    let doc = roxmltree::Document::parse("<inv><country>FR</country></inv>").unwrap();
    let code_value = QName::local("codeValue1");
    let country = QName::local("country");
    let country_value = RoxNode::root(&doc)
        .children()
        .next()
        .and_then(|inv| inv.children().next())
        .map(XNode::string_value)
        .unwrap();
    let ctx = StaticContext::new()
        .resolver(&resolver)
        .variable(code_value.clone())
        .variable(country.clone());
    let run = |expr: &str, value: &str| -> Vec<String> {
        let program = Program::compile(&Expr::parse(expr).unwrap(), &ctx).unwrap();
        let dynamic = DynamicContext::new(RoxNode::root(&doc))
            .resolver(&resolver)
            .variable(code_value.clone(), Sequence::from(V::String(value.into())))
            .variable(
                country.clone(),
                Sequence::from(V::String(country_value.clone())),
            );
        let result = program.evaluate(&dynamic).unwrap();
        let mut out: Vec<String> = result.atomize().iter().map(ToString::to_string).collect();
        if result.nodes().next().is_some() {
            out = result
                .nodes()
                .map(|n| n.name().map_or_else(String::new, |q| q.local.to_owned()))
                .collect();
        }
        out
    };

    // Factur-X code list rule shape: variable + document() + predicates on the code list.
    let rule = "string-length($codeValue1)=0 or document('codedb.xml')/codedb/cl[@id=1]/enumeration[@value=$codeValue1]";
    assert_eq!(run(&format!("boolean({rule})"), "FR"), ["true"]);
    assert_eq!(run(&format!("boolean({rule})"), "XX"), ["false"]);

    // Navigation inside the host document and predicates across both documents.
    assert_eq!(
        run("document('x')//enumeration[1]/../@id = 1", ""),
        ["true"]
    );
    assert_eq!(
        run(
            "string(document('x')//enumeration[@value = $country]/@value)",
            ""
        ),
        ["FR"]
    );
    assert_eq!(
        run("root(document('x')//enumeration[1]) is /", ""),
        ["false"]
    );

    // One sequence with nodes of both documents: deduplicated, each document in its own order,
    // documents in a stable order.
    let mixed = "document('x')//enumeration | /inv/country | document('x')//enumeration";
    let names = run(mixed, "");
    assert_eq!(names.len(), 3);
    assert!(
        names == ["enumeration", "enumeration", "country"]
            || names == ["country", "enumeration", "enumeration"],
        "{names:?}"
    );
    assert_eq!(run(mixed, ""), names);
}

#[test]
fn round_half_towards_positive_infinity() {
    const XML: &str = "<r><n>10</n><m>9</m><d>abc</d><d>x</d></r>";

    assert_eq!(one!("round(0.5)"), dec!("1"));
    assert_eq!(one!("round(-1.5)"), dec!("-1"));
    assert_eq!(one!("round(-0.4)"), dec!("0"));
    assert_eq!(one!("round(2.5e0)"), V::Double(3.0));
    assert_eq!(one!("round(-3.5e0)"), V::Double(-3.0));
    assert_eq!(one!("round(/r/n)"), V::Double(10.0));
}

#[test]
fn decimal_overflow_in_aggregates_is_foar0002() {
    const XML: &str = "<r><n>10</n><m>9</m><d>abc</d><d>x</d></r>";

    assert_eq!(
        eval!(XML, "sum((xs:decimal('79228162514264337593543950335'), 1))")
            .unwrap_err()
            .code,
        "FOAR0002"
    );
}

#[test]
fn min_and_max_promote_to_the_common_numeric_type() {
    assert_eq!(one!("max((1, 0.5e0))"), V::Double(1.0));
    assert_eq!(one!("min((2, 0.5e0))"), V::Double(0.5));
    assert_eq!(one!("max((1, 0.5))"), dec!("1"));
    assert_eq!(one!("min((1, 2.5, 3))"), dec!("1"));
    assert_eq!(one!("max((1, 2))"), int(2));
}

#[test]
fn strings_count_unicode_scalars_not_bytes() {
    assert_eq!(one!("string-length('\u{1F600}ab')"), int(3));
    assert_eq!(s!("substring('\u{1F600}ab', 2)"), "ab");
    assert_eq!(s!("substring('\u{1F600}ab', 1, 1)"), "\u{1F600}");
    assert_eq!(s!("concat('it''s', 'x')"), "it'sx");
}

const U: &str = "urn:test:u";

#[test]
fn typed_params_variables_and_nested_choose() {
    let classify = FunctionDefinition {
        params: vec![
            (QName::local("n"), Some("xs:integer".into())),
            (QName::local("label"), None),
        ],
        result: Some("xs:string".into()),
        body: FunctionBody {
            variables: vec![
                variable("double", Some("xs:integer"), "$n * 2"),
                FunctionVariable {
                    name: QName::local("text"),
                    type_: None,
                    value: FunctionValue::Text("t".into()),
                },
            ],
            result: FunctionResult::Choose {
                when: vec![(
                    "$double gt 10".into(),
                    FunctionBody {
                        variables: vec![variable("v", Some("xs:string"), "concat($text, $label)")],
                        result: FunctionResult::Sequence {
                            select: "$v".into(),
                        },
                    },
                )],
                otherwise: Some(Box::new(select("'small'"))),
            },
        },
        ..definition("classify", select("()"))
    };
    let optional = FunctionDefinition {
        params: vec![(QName::local("n"), None)],
        body: FunctionBody {
            variables: vec![],
            result: FunctionResult::Choose {
                when: vec![("$n gt 0".into(), select("1"))],
                otherwise: None,
            },
        },
        ..definition("optional", select("()"))
    };
    let run = |expr: &str| run(vec![classify.clone(), optional.clone()], expr);

    assert_eq!(run("u:classify(6, 'x')").unwrap(), [V::String("tx".into())]);
    assert_eq!(
        run("u:classify(2, 'x')").unwrap(),
        [V::String("small".into())]
    );
    assert_eq!(run("u:optional(1)").unwrap(), [int(1)]);
    assert!(run("u:optional(0)").unwrap().is_empty());
}

#[test]
fn a_text_variable() {
    let text = FunctionDefinition {
        body: FunctionBody {
            variables: vec![FunctionVariable {
                name: QName::local("t"),
                type_: Some("xs:string".into()),
                value: FunctionValue::Text("hello".into()),
            }],
            result: FunctionResult::Sequence {
                select: "$t".into(),
            },
        },
        ..definition("text", select("()"))
    };

    assert_eq!(
        run(vec![text], "u:text()").unwrap(),
        [V::String("hello".into())]
    );
}

#[test]
fn arguments_are_evaluated_in_the_caller_scope() {
    let swap = FunctionDefinition {
        params: vec![(QName::local("a"), None), (QName::local("b"), None)],
        ..definition("swap", select("($a, $b)"))
    };

    assert_eq!(
        run(vec![swap], "for $a in 1, $b in 2 return u:swap($b, $a)").unwrap(),
        [int(2), int(1)]
    );
}

#[test]
fn a_global_in_the_body() {
    let plus_one = definition("plus-one", select("$g + 1"));

    assert_eq!(
        run_bound(vec![plus_one], "u:plus-one()", &[("g", int(41))], &[]).unwrap(),
        [int(42)]
    );
}

#[test]
fn the_global_bound_at_the_call_is_not_seen() {
    let plus_one = definition("plus-one", select("$g + 1"));
    let globals = [("g", int(10))];
    let variables = [("g", int(99))];
    let run = |expr: &str| run_bound(vec![plus_one.clone()], expr, &globals, &variables);

    assert_eq!(run("$g").unwrap(), [int(99)]);
    assert_eq!(run("u:plus-one()").unwrap(), [int(11)]);
    assert_eq!(run("for $g in 1 return u:plus-one()").unwrap(), [int(11)]);
}

#[test]
fn a_param_named_like_a_global_hides_it_in_the_body_only() {
    let double = FunctionDefinition {
        params: vec![(QName::local("g"), None)],
        ..definition("double", select("$g * 2"))
    };

    assert_eq!(
        run_bound(vec![double], "(u:double(5), $g)", &[("g", int(7))], &[]).unwrap(),
        [int(10), int(7)]
    );
}

#[test]
fn recursion() {
    assert_eq!(run(vec![sum_to()], "u:sum(10)").unwrap(), [int(55)]);
}

#[test]
fn mutual_recursion() {
    let parity = |name: &str, base: &str, other: &str| FunctionDefinition {
        params: vec![(QName::local("n"), None)],
        ..definition(
            name,
            select(&format!("if ($n eq 0) then {base} else u:{other}($n - 1)")),
        )
    };
    let definitions = || {
        vec![
            parity("even", "true()", "odd"),
            parity("odd", "false()", "even"),
        ]
    };

    assert_eq!(
        run(definitions(), "u:even(10)").unwrap(),
        [V::Boolean(true)]
    );
    assert_eq!(
        run(definitions(), "u:odd(10)").unwrap(),
        [V::Boolean(false)]
    );
    assert_eq!(run(definitions(), "u:odd(11)").unwrap(), [V::Boolean(true)]);
}

#[test]
fn the_call_depth_is_limited() {
    let limit = i64::try_from(MAX_CALL_DEPTH).unwrap();
    let on_small_stack = |depth: i64| {
        Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || run(vec![sum_to()], &format!("u:sum({depth})")))
            .unwrap()
            .join()
            .unwrap()
    };

    assert_eq!(
        on_small_stack(limit - 1).unwrap(),
        [int(limit * (limit - 1) / 2)]
    );
    assert_eq!(on_small_stack(limit + 1).unwrap_err().code, "FOER0000");
}

#[test]
fn failing_conversions() {
    let typed = FunctionDefinition {
        params: vec![(QName::local("n"), Some("xs:integer".into()))],
        result: Some("xs:integer".into()),
        ..definition("typed", select("$n"))
    };
    let wrong_result = FunctionDefinition {
        result: Some("xs:integer".into()),
        ..definition("wrong", select("'x'"))
    };
    let run = |expr: &str| run(vec![typed.clone(), wrong_result.clone()], expr);

    assert_eq!(run("u:typed(3)").unwrap(), [int(3)]);
    assert_eq!(run("u:typed('x')").unwrap_err().code, "XPTY0004");
    assert_eq!(run("u:typed(1.5)").unwrap_err().code, "XPTY0004");
    assert_eq!(run("u:typed((1, 2))").unwrap_err().code, "XPTY0004");
    assert_eq!(run("u:wrong()").unwrap_err().code, "XPTY0004");
}

#[test]
fn compile_rejects_bodies_nested_beyond_the_limit() {
    let compile = |body: FunctionBody| {
        let ctx = StaticContext::new().namespace("u", U);

        FunctionLibrary::compile(vec![definition("f", body)], &ctx).map(|_| ())
    };

    assert_eq!(compile(nested(100)), Ok(()));
    assert_eq!(compile(variables(100)), Ok(()));
    assert_eq!(
        compile(nested(300)),
        Err(FunctionError::TooDeep { function: 0 })
    );
    assert_eq!(
        compile(variables(300)),
        Err(FunctionError::TooDeep { function: 0 })
    );
}

#[test]
fn compile_rejects() {
    let compile = |definitions: Vec<FunctionDefinition>| {
        let ctx = StaticContext::new().namespace("u", U);

        FunctionLibrary::compile(definitions, &ctx).unwrap_err()
    };
    let focus = CompileError::Unsupported {
        construct: "focus in a function body",
    };

    for body in [".", "@x", "a/b", "/", "string()", "position()"] {
        assert_eq!(
            compile(vec![definition("f", select(body))]),
            FunctionError::Compile {
                function: 0,
                error: focus.clone()
            },
            "{body}"
        );
    }
    assert_eq!(
        compile(vec![definition("f", select("$nope"))]),
        FunctionError::Compile {
            function: 0,
            error: CompileError::UndeclaredVariable {
                name: QName::local("nope")
            }
        }
    );
    assert_eq!(
        compile(vec![
            definition("f", select("1")),
            definition("g", select("1")),
            definition("f", select("2")),
        ]),
        FunctionError::Duplicate { function: 2 }
    );

    let ctx = StaticContext::new().namespace("u", U);
    let navigating = FunctionDefinition {
        params: vec![(QName::local("n"), None)],
        ..definition("f", select("$n/@x[. = 1]"))
    };
    let same_name_other_arity = FunctionDefinition {
        params: vec![(QName::local("n"), None)],
        ..definition("f", select("$n"))
    };
    assert!(FunctionLibrary::compile(vec![definition("f", select("1")), navigating], &ctx).is_ok());
    assert!(FunctionLibrary::compile(
        vec![definition("f", select("1")), same_name_other_arity],
        &ctx
    )
    .is_ok());
}

/// `u:sum($n) = if ($n le 0) then 0 else $n + u:sum($n - 1)`
fn sum_to() -> FunctionDefinition {
    FunctionDefinition {
        params: vec![(QName::local("n"), None)],
        ..definition("sum", select("if ($n le 0) then 0 else $n + u:sum($n - 1)"))
    }
}

fn u(local: &str) -> QName {
    QName::new(U, local)
}

/// A body whose one variable holds a body, `depth` times.
fn nested(depth: usize) -> FunctionBody {
    (0..depth).fold(select("1"), |inner, level| FunctionBody {
        variables: vec![FunctionVariable {
            name: QName::local(format!("v{level}")),
            type_: None,
            value: FunctionValue::Body(Box::new(inner)),
        }],
        result: FunctionResult::Sequence { select: "1".into() },
    })
}

/// A body with `count` variables.
fn variables(count: usize) -> FunctionBody {
    FunctionBody {
        variables: (0..count)
            .map(|index| variable(&format!("v{index}"), None, "1"))
            .collect(),
        result: FunctionResult::Sequence { select: "1".into() },
    }
}

fn definition(name: &str, body: FunctionBody) -> FunctionDefinition {
    FunctionDefinition {
        name: u(name),
        params: Vec::new(),
        result: None,
        body,
        namespaces: Vec::new(),
    }
}

fn select(expr: &str) -> FunctionBody {
    FunctionBody {
        variables: Vec::new(),
        result: FunctionResult::Sequence {
            select: expr.into(),
        },
    }
}

fn variable(name: &str, type_: Option<&str>, select: &str) -> FunctionVariable {
    FunctionVariable {
        name: QName::local(name),
        type_: type_.map(str::to_owned),
        value: FunctionValue::Select(select.into()),
    }
}

/// Evaluates `expr` with the user functions `definitions` on an empty document.
fn run(definitions: Vec<FunctionDefinition>, expr: &str) -> Result<Vec<V>, EvalError> {
    run_bound(definitions, expr, &[], &[])
}

/// Like `run` with the global variables `globals` and the variables `variables` bound; both are
/// declared to the compiler, the functions see the globals only.
fn run_bound(
    definitions: Vec<FunctionDefinition>,
    expr: &str,
    globals: &[(&str, V)],
    variables: &[(&str, V)],
) -> Result<Vec<V>, EvalError> {
    let declared = globals.iter().chain(variables);
    let ctx = declared.fold(StaticContext::new().namespace("u", U), |ctx, (name, _)| {
        ctx.variable(QName::local(*name))
    });
    let library = FunctionLibrary::compile(definitions, &ctx).unwrap();
    let program = Program::compile(&Expr::parse(expr).unwrap(), &ctx.library(library)).unwrap();
    let doc = roxmltree::Document::parse("<r/>").unwrap();
    let mut dynamic = DynamicContext::new(RoxNode::root(&doc));
    for (name, value) in globals {
        dynamic = dynamic.global(QName::local(*name), Sequence::from(value.clone()));
    }
    for (name, value) in variables {
        dynamic = dynamic.variable(QName::local(*name), Sequence::from(value.clone()));
    }

    program
        .evaluate(&dynamic)
        .map(|sequence| sequence.atomize())
}

fn int(i: i64) -> V {
    V::Integer(i)
}
