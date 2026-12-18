use std::error::Error;
use std::thread::Builder;

use roxmltree::Document;
use xsd_parser_types::misc::Namespace;
use xsd_parser_types::xml::{BuiltInType, SimpleValue, TypedValue};
use xsd_parser_xpath::{
    AtomicValue, CompileError, DynamicContext, EvalError, Expr, FunctionBody, FunctionDefinition,
    FunctionError, FunctionLibrary, FunctionResolver, FunctionResult, FunctionSignatures,
    FunctionValue, FunctionVariable, Item, Program, QName, RoxNode, Sequence, StaticContext, XNode,
};

use crate::utils::{boolean, dec, err, eval, everywhere, one, string, value, DocumentFunction};

const XML: &str = r#"<r xmlns:p="urn:p"><a id="1">x</a><a id="2"><b>y</b><b>z</b></a><p:c n=" 12.50 ">3</p:c><d>10</d><d>20</d><d>abc</d><u>&#228;&#246;&#252;</u></r>"#;

#[test]
fn aggregates() {
    assert_eq!(one!("count(/r/d)"), int(3));
    assert_eq!(one!("sum((1, 2, 3))"), int(6));
    assert_eq!(one!("sum(())"), int(0));
    assert_eq!(one!("sum(/r/d[position() < 3])"), AtomicValue::from(30.0));
    assert_eq!(one!("sum((1, 2.5))"), dec!("3.5"));
    assert_eq!(err!("sum(('a'))"), "FORG0006");
    assert_eq!(one!("avg((1, 2))"), dec!("1.5"));
    assert!(value!("avg(())").is_empty());
    assert_eq!(one!("min((3, 1, 2))"), int(1));
    assert_eq!(one!("max(('a', 'b'))"), AtomicValue::from("b".to_owned()));
    assert_eq!(one!("max(/r/d[position() < 3])"), AtomicValue::from(20.0));
    assert!(value!("min(())").is_empty());
    assert_eq!(err!("max((1, 'a'))"), "FORG0006");
}

#[test]
fn numeric_functions() {
    assert_eq!(one!("abs(-2)"), int(2));
    assert_eq!(one!("abs(-1.5)"), dec!("1.5"));
    assert_eq!(one!("abs(/r/d[1])"), AtomicValue::from(10.0));
    assert_eq!(one!("round(2.5)"), dec!("3"));
    assert_eq!(one!("round(-2.5)"), dec!("-2"));
    assert_eq!(one!("round(-2.5e0)"), AtomicValue::from(-2.0));
    assert_eq!(one!("round(2.4999)"), dec!("2"));
    assert_eq!(one!("round(1)"), int(1));
    assert_eq!(string!("string(round(-0.5e0))"), "-0");
    assert!(value!("round(())").is_empty());
    assert_eq!(one!("floor(-1.5)"), dec!("-2"));
    assert_eq!(one!("ceiling(1.2)"), dec!("2"));
    assert_eq!(one!("floor(1.5e0)"), AtomicValue::from(1.0));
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
    assert_eq!(string!("normalize-space('  a \n b ')"), "a b");
    assert_eq!(string!("upper-case('\u{e4}b')"), "\u{c4}B");
    assert_eq!(string!("lower-case('\u{c4}B')"), "\u{e4}b");
    assert!(boolean!("contains('abc', 'b')"));
    assert!(boolean!("contains((), '')"));
    assert!(boolean!("starts-with('abc', 'ab')"));
    assert!(boolean!("ends-with('abc', 'bc')"));
    assert_eq!(string!("substring('12345', 1.5, 2.6)"), "234");
    assert_eq!(string!("substring('12345', 0, 3)"), "12");
    assert_eq!(string!("substring('motor car', 6)"), " car");
    assert_eq!(string!("substring(/r/u, 2, 1)"), "\u{f6}");
    assert_eq!(string!("substring('12345', 0e0 div 0, 3)"), "");
    assert_eq!(string!("substring-before('a.b', '.')"), "a");
    assert_eq!(string!("substring-after('198.00', '.')"), "00");
    assert_eq!(string!("substring-after('198', '.')"), "");
    assert_eq!(string!("concat('a', 1, ())"), "a1");
    assert_eq!(string!("string-join(('a', 'b'), '-')"), "a-b");
    assert_eq!(err!("concat('a', (1, 2))"), "XPTY0004");
}

#[test]
fn string_to_codepoints() {
    assert_eq!(
        value!("string-to-codepoints('abc')"),
        [int(97), int(98), int(99)]
    );
    assert!(value!("string-to-codepoints('')").is_empty());
    assert!(value!("string-to-codepoints(())").is_empty());
    assert_eq!(value!("string-to-codepoints('\u{1F600}')"), [int(128_512)]);
    assert_eq!(
        value!("string-to-codepoints('a\u{e4}\u{1F600}')"),
        [int(97), int(228), int(128_512)]
    );
    assert_eq!(err!("string-to-codepoints(('a', 'b'))"), "XPTY0004");
}

#[test]
fn conversions() {
    assert_eq!(string!("string(1.0)"), "1");
    assert_eq!(string!("string(1e7)"), "1.0E7");
    assert_eq!(string!("string(0.1e0)"), "0.1");
    assert_eq!(string!("string(/r/a[2])"), "yz");
    assert_eq!(string!("/r/a[1]/string()"), "x");
    assert_eq!(one!("number('12')"), AtomicValue::from(12.0));
    assert_eq!(string!("string(number('abc'))"), "NaN");
    assert_eq!(string!("string(number(()))"), "NaN");
    assert!(!boolean!("boolean('')"));
    assert!(boolean!("boolean(/r/a)"));
    assert_eq!(err!("boolean((1, 2))"), "FORG0006");
    assert!(boolean!("not(())"));
    assert!(boolean!("true()") && !boolean!("false()"));
    assert!(boolean!("exists(/r/a)") && !boolean!("empty(/r/a)"));
}

#[test]
fn node_functions() {
    assert_eq!(string!("name(/r/p:c)"), "p:c");
    assert_eq!(string!("local-name(/r/p:c)"), "c");
    assert_eq!(
        one!("namespace-uri(/r/p:c)"),
        AtomicValue::from("urn:p".to_owned())
    );
    assert_eq!(string!("name(/r/a[1]/@id)"), "id");
    assert_eq!(string!("name(())"), "");
    assert_eq!(string!("/r/a[1]/name()"), "a");
    assert_eq!(err!("name(1)"), "XPTY0004");
    assert!(boolean!("root(/r/a[1]) is /"));
    assert_eq!(one!("data(/r/d[1])"), AtomicValue::Untyped("10".to_owned()));
    assert_eq!(one!("count(/r/a[position() = last()])"), int(1));
}

#[test]
fn distinct_values() {
    assert_eq!(
        value!("distinct-values((1, 1.0, '1', 2))"),
        [int(1), AtomicValue::from("1".to_owned()), int(2)]
    );
    assert_eq!(
        value!("distinct-values((/r/d[1], '10'))"),
        [AtomicValue::Untyped("10".to_owned())]
    );
    assert_eq!(
        value!("count(distinct-values((0e0 div 0, 0e0 div 0)))"),
        [int(1)]
    );
}

#[test]
fn constructors() {
    assert_eq!(one!("xs:integer('5')"), int(5));
    assert_eq!(
        one!("xs:untypedAtomic(5)"),
        AtomicValue::Untyped("5".to_owned())
    );
    assert_eq!(one!("xs:decimal('1.50')"), dec!("1.50"));
    assert_eq!(string!("string(xs:decimal('1.50'))"), "1.5");
    assert_eq!(one!("xs:double('INF')"), AtomicValue::from(f64::INFINITY));
    assert_eq!(err!("xs:double('inf')"), "FORG0001");
    assert!(boolean!("xs:boolean('1')"));
    assert_eq!(string!("xs:string(5)"), "5");
    assert!(value!("xs:decimal(())").is_empty());
    assert_eq!(one!("xs:decimal(' 1 ')"), dec!("1"));
    assert_eq!(one!("fn:count((1, 2))"), int(2));
}

#[test]
fn host_functions_and_builtin_precedence() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse("<a/>")?;
    let ctx = StaticContext::new()
        .namespace("t", "urn:test")
        .resolver(&Twice);

    assert_eq!(
        evaluate_twice(&compile_in(&ctx, "t:twice(21)")?, &doc)?,
        Sequence::from(AtomicValue::from(42))
    );
    assert_eq!(
        evaluate_twice(&compile_in(&ctx, "count((1, 2))")?, &doc)?,
        Sequence::from(AtomicValue::from(2))
    );
    assert_eq!(
        evaluate_twice(&compile_in(&ctx, "t:twice('x')")?, &doc)
            .unwrap_err()
            .code,
        "XPTY0004"
    );

    let program = compile_in(&ctx, "t:twice(1)")?;
    assert_eq!(
        program
            .evaluate(&DynamicContext::new(RoxNode::root(&doc)))
            .unwrap_err()
            .code,
        "XPST0017"
    );

    Ok(())
}

#[test]
fn values_of_unknown_types_are_distinct_by_equality_and_rejected_elsewhere() {
    // `xs:NOTATION` is no type of the evaluator, a host function can still return one.
    let table = [
        (
            "count(distinct-values((t:f('a'), t:f('a'), t:f('b'))))",
            Ok("2"),
        ),
        ("count(distinct-values((t:f('a'), 1.5e0)))", Ok("2")),
        ("xs:string(t:f('a'))", Ok("t:a")),
        ("t:f('a') + 1", Err("XPTY0004")),
        ("t:f('a') = t:f('a')", Err("XPTY0004")),
        ("t:f('a') cast as xs:integer", Err("XPTY0004")),
        ("boolean(t:f('a'))", Err("FORG0006")),
        ("min((t:f('a'), t:f('b')))", Err("FORG0006")),
    ];

    for (expr, expected) in table {
        assert_eq!(
            evaluate_notations(expr),
            expected.map(str::to_owned).map_err(str::to_owned),
            "{expr}"
        );
    }
}

#[test]
fn host_documents_mix_with_the_context_document() -> Result<(), Box<dyn Error>> {
    let case = Case::new()?;

    // Factur-X code list rule shape: variable + document() + predicates on the code list.
    let rule = "string-length($codeValue1)=0 or document('codedb.xml')/codedb/cl[@id=1]/enumeration[@value=$codeValue1]";
    assert_eq!(case.run(&format!("boolean({rule})"), "FR")?, ["true"]);
    assert_eq!(case.run(&format!("boolean({rule})"), "XX")?, ["false"]);

    // Navigation inside the host document and predicates across both documents.
    assert_eq!(
        case.run("document('x')//enumeration[1]/../@id = 1", "")?,
        ["true"]
    );
    assert_eq!(
        case.run(
            "string(document('x')//enumeration[@value = $country]/@value)",
            ""
        )?,
        ["FR"]
    );
    assert_eq!(
        case.run("root(document('x')//enumeration[1]) is /", "")?,
        ["false"]
    );

    // One sequence with nodes of both documents: deduplicated, each document in its own order,
    // documents in a stable order.
    let mixed = "document('x')//enumeration | /inv/country | document('x')//enumeration";
    let names = case.run(mixed, "")?;
    assert_eq!(names.len(), 3);
    assert!(
        names == ["enumeration", "enumeration", "country"]
            || names == ["country", "enumeration", "enumeration"],
        "{names:?}"
    );
    assert_eq!(case.run(mixed, "")?, names);

    Ok(())
}

#[test]
fn round_half_towards_positive_infinity() {
    const XML: &str = "<r><n>10</n><m>9</m><d>abc</d><d>x</d></r>";

    assert_eq!(one!("round(0.5)"), dec!("1"));
    assert_eq!(one!("round(-1.5)"), dec!("-1"));
    assert_eq!(one!("round(-0.4)"), dec!("0"));
    assert_eq!(one!("round(2.5e0)"), AtomicValue::from(3.0));
    assert_eq!(one!("round(-3.5e0)"), AtomicValue::from(-3.0));
    assert_eq!(one!("round(/r/n)"), AtomicValue::from(10.0));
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
    assert_eq!(one!("max((1, 0.5e0))"), AtomicValue::from(1.0));
    assert_eq!(one!("min((2, 0.5e0))"), AtomicValue::from(0.5));
    assert_eq!(one!("max((1, 0.5))"), dec!("1"));
    assert_eq!(one!("min((1, 2.5, 3))"), dec!("1"));
    assert_eq!(one!("max((1, 2))"), int(2));
}

#[test]
fn min_and_max_of_a_nan_are_a_nan_of_the_promoted_type() {
    const XML: &str = "<r><f>1</f><f>NaN</f><f>3</f></r>";

    let table = [
        ("min(/r/f/xs:float(.))", AtomicValue::from(f32::NAN)),
        ("max(/r/f/xs:float(.))", AtomicValue::from(f32::NAN)),
        ("min((/r/f/xs:float(.), 1))", AtomicValue::from(f32::NAN)),
        ("min(/r/f/xs:double(.))", AtomicValue::from(f64::NAN)),
        ("max((/r/f/xs:float(.), 1e0))", AtomicValue::from(f64::NAN)),
    ];

    for (expr, expected) in table {
        assert_eq!(everywhere!(XML, expr), Ok(vec![expected]), "{expr}");
    }
}

#[test]
fn rounding_a_derived_integer_gives_an_integer() {
    for expr in [
        "abs(xs:int(5))",
        "abs(xs:int(-5))",
        "round(xs:byte(5))",
        "floor(xs:byte(5))",
        "ceiling(xs:unsignedShort(5))",
    ] {
        assert_eq!(one!(expr), int(5), "{expr}");
    }
}

#[test]
fn strings_count_unicode_scalars_not_bytes() {
    assert_eq!(one!("string-length('\u{1F600}ab')"), int(3));
    assert_eq!(string!("substring('\u{1F600}ab', 2)"), "ab");
    assert_eq!(string!("substring('\u{1F600}ab', 1, 1)"), "\u{1F600}");
    assert_eq!(string!("concat('it''s', 'x')"), "it'sx");
}

#[test]
fn typed_params_variables_and_nested_choose() -> Result<(), Box<dyn Error>> {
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

    assert_eq!(
        run(
            vec![classify.clone(), optional.clone()],
            "u:classify(6, 'x')"
        )?,
        [AtomicValue::from("tx".to_owned())]
    );
    assert_eq!(
        run(
            vec![classify.clone(), optional.clone()],
            "u:classify(2, 'x')"
        )?,
        [AtomicValue::from("small".to_owned())]
    );
    assert_eq!(
        run(vec![classify.clone(), optional.clone()], "u:optional(1)")?,
        [int(1)]
    );
    assert!(run(vec![classify.clone(), optional.clone()], "u:optional(0)")?.is_empty());

    Ok(())
}

#[test]
fn a_text_variable() -> Result<(), Box<dyn Error>> {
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
        run(vec![text], "u:text()")?,
        [AtomicValue::from("hello".to_owned())]
    );

    Ok(())
}

#[test]
fn arguments_are_evaluated_in_the_caller_scope() -> Result<(), Box<dyn Error>> {
    let swap = FunctionDefinition {
        params: vec![(QName::local("a"), None), (QName::local("b"), None)],
        ..definition("swap", select("($a, $b)"))
    };

    assert_eq!(
        run(vec![swap], "for $a in 1, $b in 2 return u:swap($b, $a)")?,
        [int(2), int(1)]
    );

    Ok(())
}

#[test]
fn a_global_in_the_body() -> Result<(), Box<dyn Error>> {
    let plus_one = definition("plus-one", select("$g + 1"));

    assert_eq!(
        run_bound(vec![plus_one], "u:plus-one()", &[("g", int(41))], &[])?,
        [int(42)]
    );

    Ok(())
}

#[test]
fn the_global_bound_at_the_call_is_not_seen() -> Result<(), Box<dyn Error>> {
    let plus_one = definition("plus-one", select("$g + 1"));
    let globals = [("g", int(10))];
    let variables = [("g", int(99))];

    assert_eq!(
        run_bound(vec![plus_one.clone()], "$g", &globals, &variables)?,
        [int(99)]
    );
    assert_eq!(
        run_bound(vec![plus_one.clone()], "u:plus-one()", &globals, &variables)?,
        [int(11)]
    );
    assert_eq!(
        run_bound(
            vec![plus_one.clone()],
            "for $g in 1 return u:plus-one()",
            &globals,
            &variables
        )?,
        [int(11)]
    );

    Ok(())
}

#[test]
fn a_param_named_like_a_global_hides_it_in_the_body_only() -> Result<(), Box<dyn Error>> {
    let double = FunctionDefinition {
        params: vec![(QName::local("g"), None)],
        ..definition("double", select("$g * 2"))
    };

    assert_eq!(
        run_bound(vec![double], "(u:double(5), $g)", &[("g", int(7))], &[])?,
        [int(10), int(7)]
    );

    Ok(())
}

#[test]
fn recursion() -> Result<(), Box<dyn Error>> {
    assert_eq!(run(vec![sum_to()], "u:sum(10)")?, [int(55)]);

    Ok(())
}

#[test]
fn mutual_recursion() -> Result<(), Box<dyn Error>> {
    assert_eq!(run(parities(), "u:even(10)")?, [AtomicValue::from(true)]);
    assert_eq!(run(parities(), "u:odd(10)")?, [AtomicValue::from(false)]);
    assert_eq!(run(parities(), "u:odd(11)")?, [AtomicValue::from(true)]);

    Ok(())
}

#[test]
fn the_call_depth_is_limited() -> Result<(), Box<dyn Error>> {
    let sum = |depth: i64| on_small_stack(vec![sum_to()], format!("u:sum({depth})"));

    assert_eq!(sum(64)?, Ok(vec![int(64 * 65 / 2)]));
    assert_eq!(sum(1_000_000)?.unwrap_err().code, "FOER0000");

    Ok(())
}

#[test]
fn plain_recursions_reach_64_calls() -> Result<(), Box<dyn Error>> {
    let recursion = |body: &str| FunctionDefinition {
        params: vec![(QName::local("p"), None)],
        ..definition("f", select(body))
    };
    let digits = "7".repeat(63);
    let number = "98765432101234567890".repeat(26) + "1";
    let modulo = number
        .bytes()
        .fold(0, |rest, digit| (rest * 10 + u32::from(digit - b'0')) % 97);

    let sum = recursion("if ($p = 0) then 0 else $p + u:f($p - 1)");
    let digit_sum = recursion(
        "if (string-length($p) = 0) then 0 else number(substring($p, 1, 1)) + u:f(substring($p, 2))",
    );
    let mod97 = recursion(
        "if (string-length($p) < 9) then number($p) mod 97 else u:f(concat(string(number(substring($p, 1, 9)) mod 97), substring($p, 10)))",
    );

    assert_eq!(
        on_small_stack(vec![sum], "u:f(63)".into())?,
        Ok(vec![int(2016)])
    );
    assert_eq!(
        on_small_stack(vec![digit_sum], format!("u:f('{digits}')"))?,
        Ok(vec![AtomicValue::from(441.0)])
    );
    assert_eq!(
        on_small_stack(vec![mod97], format!("u:f('{number}')"))?,
        Ok(vec![AtomicValue::from(f64::from(modulo))])
    );

    Ok(())
}

#[test]
fn recursions_with_variables_reach_64_calls() -> Result<(), Box<dyn Error>> {
    for count in [1, 3, 8] {
        let body = FunctionBody {
            variables: (0..count)
                .map(|n| variable(&format!("v{n}"), None, "$p"))
                .collect(),
            result: FunctionResult::Choose {
                when: vec![("$v0 = 0".into(), select("0"))],
                otherwise: Some(Box::new(select("$v0 + u:f($p - 1)"))),
            },
        };
        let definition = FunctionDefinition {
            params: vec![(QName::local("p"), None)],
            ..definition("f", body)
        };

        assert_eq!(
            on_small_stack(vec![definition.clone()], "u:f(63)".into())?,
            Ok(vec![int(2016)]),
            "{count} variables"
        );
        assert_eq!(
            on_small_stack(vec![definition], "u:f(1000000)".into())?
                .unwrap_err()
                .code,
            "FOER0000",
            "{count} variables"
        );
    }

    Ok(())
}

#[test]
fn failing_conversions() -> Result<(), Box<dyn Error>> {
    let typed = FunctionDefinition {
        params: vec![(QName::local("n"), Some("xs:integer".into()))],
        result: Some("xs:integer".into()),
        ..definition("typed", select("$n"))
    };
    let wrong_result = FunctionDefinition {
        result: Some("xs:integer".into()),
        ..definition("wrong", select("'x'"))
    };

    assert_eq!(
        run(vec![typed.clone(), wrong_result.clone()], "u:typed(3)")?,
        [int(3)]
    );
    assert_eq!(
        run(vec![typed.clone(), wrong_result.clone()], "u:typed('x')")
            .unwrap_err()
            .code,
        "XPTY0004"
    );
    assert_eq!(
        run(vec![typed.clone(), wrong_result.clone()], "u:typed(1.5)")
            .unwrap_err()
            .code,
        "XPTY0004"
    );
    assert_eq!(
        run(vec![typed.clone(), wrong_result.clone()], "u:typed((1, 2))")
            .unwrap_err()
            .code,
        "XPTY0004"
    );
    assert_eq!(
        run(vec![typed.clone(), wrong_result.clone()], "u:wrong()")
            .unwrap_err()
            .code,
        "XPTY0004"
    );

    Ok(())
}

#[test]
fn parameters_and_results_take_the_new_types() {
    let typed = |name: &str, param: &str| FunctionDefinition {
        params: vec![(QName::local("n"), Some(param.into()))],
        result: Some(param.into()),
        ..definition(name, select("$n"))
    };
    let definitions = vec![
        typed("int", "xs:int"),
        typed("float", "xs:float"),
        typed("string", "xs:string"),
        typed("double", "xs:double"),
    ];

    for (expr, expected) in [
        ("u:int(xs:byte(5))", Ok("5")),
        ("u:int(5)", Err("XPTY0004")),
        ("u:float(5)", Ok("5")),
        ("u:float(xs:decimal('1.5'))", Ok("1.5")),
        ("u:float(1e0)", Err("XPTY0004")),
        ("u:string(xs:anyURI('a'))", Ok("a")),
        ("u:string(xs:token('a'))", Ok("a")),
        ("u:double(xs:float('1.5'))", Ok("1.5")),
        ("u:double(xs:anyURI('a'))", Err("XPTY0004")),
    ] {
        let result = run(definitions.clone(), expr)
            .map(|values| values[0].to_string())
            .map_err(|error| error.code);
        assert_eq!(result.as_deref().map_err(|code| *code), expected, "{expr}");
    }
}

#[test]
fn compile_rejects_bodies_nested_beyond_the_limit() {
    assert_eq!(compile_body(nested(100)), Ok(()));
    assert_eq!(compile_body(variables(100)), Ok(()));
    assert_eq!(
        compile_body(nested(300)),
        Err(FunctionError::TooDeep { function: 0 })
    );
    assert_eq!(
        compile_body(variables(300)),
        Err(FunctionError::TooDeep { function: 0 })
    );
}

#[test]
fn compile_rejects() {
    let focus = CompileError::Unsupported {
        construct: "focus in a function body",
    };

    for body in [
        ".",
        "@x",
        "a/b",
        "/",
        "string()",
        "position()",
        ". ! 1",
        "(., 1) ! 2",
        "@x ! (. + 1)",
    ] {
        assert_eq!(
            compile_error(vec![definition("f", select(body))]),
            FunctionError::Compile {
                function: 0,
                error: focus.clone()
            },
            "{body}"
        );
    }

    for body in ["(1, 2) ! (. + position())", "1 ! string(.) ! (. || 'x')"] {
        assert_eq!(compile_body(select(body)), Ok(()), "{body}");
    }

    assert_eq!(
        compile_error(vec![definition("f", select("$nope"))]),
        FunctionError::Compile {
            function: 0,
            error: CompileError::UndeclaredVariable {
                name: QName::local("nope")
            }
        }
    );
    assert_eq!(
        compile_error(vec![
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

struct Twice;

impl FunctionSignatures for Twice {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        // `count` tries to shadow the built-in
        (name.namespace.as_deref() == Some("urn:test") || name.local == "count") && arity == 1
    }
}

impl<'a, TNode> FunctionResolver<'a, TNode> for Twice {
    fn call(
        &'a self,
        name: &QName,
        args: &[Sequence<TNode>],
        _ctx: &DynamicContext<'a, TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        if name.local == "count" {
            return Ok(Sequence::from(AtomicValue::from(-1)));
        }

        let doubled = match args[0].items() {
            [Item::Atomic(AtomicValue::Typed(typed))] => match typed.value() {
                SimpleValue::Integer(i) => i.to_i64().map(|i| i * 2),
                _ => None,
            },
            _ => None,
        };

        doubled
            .map(|i| Sequence::from(AtomicValue::from(i)))
            .ok_or_else(|| EvalError::new("XPTY0004", "integer expected"))
    }
}

/// `t:f('a')` is `t:a` and `t:f('b')` is `t:b`, both as `xs:NOTATION`.
struct Notations;

impl FunctionSignatures for Notations {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        name.namespace.as_deref() == Some("urn:test") && name.local == "f" && arity == 1
    }
}

impl<'a, TNode> FunctionResolver<'a, TNode> for Notations
where
    TNode: XNode<'a>,
{
    fn call(
        &'a self,
        _name: &QName,
        args: &[Sequence<TNode>],
        _ctx: &DynamicContext<'a, TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let name = match args[0]
            .atomize()
            .first()
            .map(ToString::to_string)
            .as_deref()
        {
            Some("a") => "t:a",
            _ => "t:b",
        };
        let value = TypedValue::parse(BuiltInType::Notation, name, |_| {
            Some(Namespace::new(&b"urn:test"[..]))
        })
        .map_err(|error| EvalError::new("FORG0001", error.to_string()))?;

        Ok(Sequence::from(AtomicValue::from(value)))
    }
}

/// The first value of `expr` as text with the host function of [`Notations`], or the error code.
fn evaluate_notations(expr: &str) -> Result<String, String> {
    let doc = Document::parse("<a/>").map_err(|error| error.to_string())?;
    let ctx = StaticContext::new()
        .namespace("t", "urn:test")
        .resolver(&Notations);
    let program = compile_in(&ctx, expr).map_err(|error| error.to_string())?;
    let result = program
        .evaluate(&DynamicContext::new(RoxNode::root(&doc)).resolver(&Notations))
        .map_err(|error| error.code.to_owned())?;

    Ok(result
        .atomize()
        .first()
        .map(ToString::to_string)
        .unwrap_or_default())
}

/// A `document()` like host function: the resolver owns its code list document.
struct CodeLists {
    codedb: Document<'static>,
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

/// The error of compiling the function `f` with `body`, if there is one.
fn compile_body(body: FunctionBody) -> Result<(), FunctionError> {
    let ctx = StaticContext::new().namespace("u", U);

    FunctionLibrary::compile(vec![definition("f", body)], &ctx).map(|_| ())
}

/// The error compiling `definitions` gives.
fn compile_error(definitions: Vec<FunctionDefinition>) -> FunctionError {
    let ctx = StaticContext::new().namespace("u", U);

    FunctionLibrary::compile(definitions, &ctx).unwrap_err()
}

/// The functions `u:even` and `u:odd`, calling each other.
fn parities() -> Vec<FunctionDefinition> {
    vec![
        parity("even", "true()", "odd"),
        parity("odd", "false()", "even"),
    ]
}

fn parity(name: &str, base: &str, other: &str) -> FunctionDefinition {
    FunctionDefinition {
        params: vec![(QName::local("n"), None)],
        ..definition(
            name,
            select(&format!("if ($n eq 0) then {base} else u:{other}($n - 1)")),
        )
    }
}

/// `run` on a thread with a small stack: the result of the thread, then the evaluation.
fn on_small_stack(
    definitions: Vec<FunctionDefinition>,
    expr: String,
) -> Result<Result<Vec<AtomicValue>, EvalError>, Box<dyn Error>> {
    let handle = Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || run(definitions, &expr))?;

    Ok(handle.join().map_err(|_| "the thread panicked")?)
}

/// `u:sum($n) = if ($n le 0) then 0 else $n + u:sum($n - 1)`
fn sum_to() -> FunctionDefinition {
    FunctionDefinition {
        params: vec![(QName::local("n"), None)],
        ..definition("sum", select("if ($n le 0) then 0 else $n + u:sum($n - 1)"))
    }
}

fn user_name(local: &str) -> QName {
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
        name: user_name(name),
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
fn run(definitions: Vec<FunctionDefinition>, expr: &str) -> Result<Vec<AtomicValue>, EvalError> {
    run_bound(definitions, expr, &[], &[])
}

/// Like `run` with the global variables `globals` and the variables `variables` bound; both are
/// declared to the compiler, the functions see the globals only.
fn run_bound(
    definitions: Vec<FunctionDefinition>,
    expr: &str,
    globals: &[(&str, AtomicValue)],
    variables: &[(&str, AtomicValue)],
) -> Result<Vec<AtomicValue>, EvalError> {
    let declared = globals.iter().chain(variables);
    let ctx = declared.fold(StaticContext::new().namespace("u", U), |ctx, (name, _)| {
        ctx.variable(QName::local(*name))
    });
    let library = FunctionLibrary::compile(definitions, &ctx).unwrap();
    let program = Program::compile(&Expr::parse(expr).unwrap(), &ctx.library(library)).unwrap();
    let doc = Document::parse("<r/>").unwrap();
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

fn int(i: i64) -> AtomicValue {
    AtomicValue::from(i)
}

/// `program` on `doc` with [`Twice`] as host functions.
fn evaluate_twice<'a>(
    program: &Program,
    doc: &'a Document<'a>,
) -> Result<Sequence<RoxNode<'a, 'a>>, EvalError> {
    program.evaluate(&DynamicContext::new(RoxNode::root(doc)).resolver(&Twice))
}

fn compile_in(ctx: &StaticContext<'_>, expr: &str) -> Result<Program, Box<dyn Error>> {
    Ok(Program::compile(&Expr::parse(expr)?, ctx)?)
}

/// A code list resolver and an invoice document with a country and a code value.
struct Case {
    resolver: CodeLists,
    doc: Document<'static>,
}

impl Case {
    const CODEDB: &str =
        r#"<codedb><cl id="1"><enumeration value="DE"/><enumeration value="FR"/></cl></codedb>"#;

    fn new() -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            resolver: CodeLists {
                codedb: Document::parse(Self::CODEDB)?,
            },
            doc: Document::parse("<inv><country>FR</country></inv>")?,
        })
    }

    /// The atomized values of `expr` with `$codeValue1` bound to `value` and `$country` to the
    /// country of the invoice, the names of the nodes if it selects some.
    fn run(&self, expr: &str, value: &str) -> Result<Vec<String>, Box<dyn Error>> {
        let country_value = RoxNode::root(&self.doc)
            .children()
            .next()
            .and_then(|inv| inv.children().next())
            .map(XNode::string_value)
            .ok_or("no country")?;
        let ctx = StaticContext::new()
            .resolver(&self.resolver)
            .variable(QName::local("codeValue1"))
            .variable(QName::local("country"));
        let dynamic = DynamicContext::new(RoxNode::root(&self.doc))
            .resolver(&self.resolver)
            .variable(
                QName::local("codeValue1"),
                Sequence::from(AtomicValue::from(value.to_owned())),
            )
            .variable(
                QName::local("country"),
                Sequence::from(AtomicValue::from(country_value)),
            );
        let result = compile_in(&ctx, expr)?.evaluate(&dynamic)?;
        if result.nodes().next().is_some() {
            return Ok(result
                .nodes()
                .map(|node| {
                    node.name()
                        .map_or_else(String::new, |name| name.local.to_owned())
                })
                .collect());
        }

        Ok(result.atomize().iter().map(ToString::to_string).collect())
    }
}

const U: &str = "urn:test:u";
