use xsd_parser_xpath::{
    AtomicValue as V, DynamicContext, EvalError, Expr, FunctionResolver, FunctionSignatures, Item,
    Program, QName, RoxNode, Sequence, StaticContext, XNode, FN_NAMESPACE,
};

use crate::utils::{b, dec, err, eval, one, s, value};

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
        *name == QName::new(FN_NAMESPACE, "document") && arity == 1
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

fn int(i: i64) -> V {
    V::Integer(i)
}
