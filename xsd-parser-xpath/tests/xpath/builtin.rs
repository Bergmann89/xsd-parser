//! The built-in types after the dates: `xs:float`, `xs:anyURI`, `xs:QName`, the binary types and
//! the derived types, each on the tree and while streaming with and without accumulators, with
//! the implicit time zone -05:00.

use xsd_parser_xpath::{CompileError, Expr, Program, StaticContext};

use crate::utils::{ok, text, texts, Runs};

const XML: &str =
    r#"<r><n v=" 5 "/><u>http://a/b</u><f>1.5</f><f>2.5</f><f>-0.5</f><h>0a0B</h></r>"#;

const LOOKUP_XML: &str = r#"<r><a k=" 5 " h=" 0a " n="1"/><a k="5" h="0A" n="2"/><a k="6" h="0b" n="4"/><a k="+7" h="0c" n="8"/></r>"#;

#[test]
fn floats_have_32_bits() {
    for (expr, expected) in [
        ("xs:float('1.5')", "1.5"),
        ("xs:float(' 2.5e0 ')", "2.5"),
        ("xs:float('16777217')", "1.6777216E7"),
        ("xs:float('INF')", "INF"),
        ("xs:float('-INF')", "-INF"),
        ("xs:float('NaN')", "NaN"),
        ("xs:float('-0')", "-0"),
        ("xs:float(1e300)", "INF"),
        ("xs:float(0.1e0)", "0.1"),
        ("xs:float(0.1)", "0.1"),
        ("xs:float(1)", "1"),
        ("xs:float(true())", "1"),
        ("xs:double(xs:float('0.1'))", "0.10000000149011612"),
        ("xs:decimal(xs:float('1.5'))", "1.5"),
        ("xs:integer(xs:float('-1.9'))", "-1"),
        ("xs:boolean(xs:float('0'))", "false"),
        ("xs:boolean(xs:float('NaN'))", "false"),
        ("xs:string(xs:float('1e-7'))", "1.0E-7"),
        ("xs:float('1.5') + xs:float('2.25')", "3.75"),
        ("xs:float('16777216') + xs:float('1')", "1.6777216E7"),
        ("xs:float('1.5') + 1", "2.5"),
        ("xs:float('1.5') * 2.0", "3"),
        ("xs:float('1') div xs:float('0')", "INF"),
        ("xs:float('7') idiv xs:float('2')", "3"),
        ("xs:float('7.5') mod xs:float('2')", "1.5"),
        ("-xs:float('1.5')", "-1.5"),
        ("abs(xs:float('-1.5'))", "1.5"),
        ("round(xs:float('2.5'))", "3"),
        ("round(xs:float('-2.5'))", "-2"),
        ("floor(xs:float('2.5'))", "2"),
        ("ceiling(xs:float('2.5'))", "3"),
        ("sum((xs:float('1.5'), xs:float('2.5')))", "4"),
        ("avg((xs:float('1.5'), xs:float('2.5')))", "2"),
        ("max((xs:float('1.5'), 2))", "2"),
        ("max((xs:float('1.5'), 1e0))", "1.5"),
        ("min((xs:float('1.5'), 1e0))", "1"),
        ("min((xs:float('1.5'), xs:float('NaN')))", "NaN"),
        ("number(xs:float('1.5'))", "1.5"),
        ("(xs:float('1.5') + 1) instance of xs:float", "true"),
        ("(xs:float('1.5') + 1e0) instance of xs:double", "true"),
        ("(xs:float('1.5') + 1.0) instance of xs:float", "true"),
        ("xs:float('1.5') instance of xs:decimal", "false"),
        ("max((xs:float('1.5'), 2)) instance of xs:float", "true"),
        ("xs:float('0.1') = 0.1", "true"),
        ("xs:float('0.1') = 0.1e0", "false"),
        ("xs:float('1.5') lt xs:float('2.5')", "true"),
        ("xs:float('2') eq 2", "true"),
        ("xs:float('2') eq xs:double('2')", "true"),
        ("xs:float('NaN') = xs:float('NaN')", "false"),
        ("xs:float('NaN') != xs:float('NaN')", "true"),
        ("boolean(xs:float('-0'))", "false"),
        ("/r/f[1] = xs:float('1.5')", "true"),
        ("/r/f[1] < xs:float('2')", "true"),
        ("sum(/r/f/xs:float(.))", "3.5"),
        ("max(/r/f/xs:float(.))", "2.5"),
        ("count(/r/f[xs:float(.) > xs:float('0')])", "2"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    for (expr, code) in [
        ("xs:float('x')", "FORG0001"),
        ("xs:float('1,5')", "FORG0001"),
        ("xs:float('inf')", "FORG0001"),
        ("xs:float(xs:date('2024-03-01'))", "XPTY0004"),
        ("xs:float(xs:hexBinary('0A'))", "XPTY0004"),
        ("xs:float('1.5') cast as xs:dateTime", "XPTY0004"),
        ("xs:float('NaN') cast as xs:integer", "FOCA0002"),
        ("xs:float('INF') cast as xs:decimal", "FOCA0002"),
        ("xs:float('1.5') + 'a'", "XPTY0004"),
        ("xs:float('1') idiv xs:float('0')", "FOAR0001"),
        ("xs:float('1.5') + xs:date('2024-03-01')", "XPTY0004"),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }

    let runs = Runs::of(XML, "sum(/r/f/xs:float(.))");
    assert!(runs.streamed);
}

#[test]
fn uris_compare_and_work_as_strings() {
    for (expr, expected) in [
        ("xs:anyURI(' http://a/b ')", "http://a/b"),
        ("xs:anyURI('')", ""),
        ("xs:anyURI('a') = 'a'", "true"),
        ("'a' = xs:anyURI('a')", "true"),
        ("xs:anyURI('a') eq xs:anyURI('a')", "true"),
        ("xs:anyURI('a') lt xs:anyURI('b')", "true"),
        ("xs:anyURI('a') ne 'b'", "true"),
        ("concat(xs:anyURI('a'), 'b')", "ab"),
        ("string-length(xs:anyURI('abc'))", "3"),
        ("xs:string(xs:anyURI('x'))", "x"),
        ("xs:anyURI('x') cast as xs:string", "x"),
        (
            "(xs:anyURI('x') cast as xs:string) instance of xs:string",
            "true",
        ),
        ("xs:anyURI('x') instance of xs:anyURI", "true"),
        ("xs:anyURI('x') instance of xs:string", "false"),
        ("'x' instance of xs:anyURI", "false"),
        ("boolean(xs:anyURI(''))", "false"),
        ("boolean(xs:anyURI('a'))", "true"),
        ("min((xs:anyURI('b'), 'a'))", "a"),
        ("max((xs:anyURI('b'), xs:anyURI('a')))", "b"),
        ("/r/u = xs:anyURI('http://a/b')", "true"),
        ("xs:anyURI(/r/u) = xs:anyURI('http://a/b')", "true"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    for (expr, code) in [
        ("xs:anyURI('a') < 1", "XPTY0004"),
        ("xs:anyURI('a') + 1", "XPTY0004"),
        ("xs:anyURI('a') cast as xs:integer", "XPTY0004"),
        ("xs:anyURI(xs:date('2024-03-01'))", "XPTY0004"),
        ("xs:anyURI(1)", "XPTY0004"),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }
}

#[test]
fn names_come_from_string_literals_with_a_bound_prefix() {
    for (expr, expected) in [
        ("string(xs:QName('p:x'))", "p:x"),
        ("string(xs:QName('x'))", "x"),
        ("string(xs:QName(' p:x '))", "p:x"),
        ("string('p:y' cast as xs:QName)", "p:y"),
        ("string(xs:QName('p:x') cast as xs:string)", "p:x"),
        ("string(xs:QName(xs:QName('p:x')))", "p:x"),
        ("string(xs:QName('p:x') cast as xs:QName)", "p:x"),
        ("xs:QName('p:x') eq xs:QName('p:x')", "true"),
        ("xs:QName('p:x') = xs:QName('q:x')", "true"),
        ("xs:QName('p:x') eq xs:QName('p:y')", "false"),
        ("xs:QName('x') eq xs:QName('p:x')", "false"),
        ("xs:QName('p:x') ne xs:QName('p:y')", "true"),
        ("xs:QName('p:x') instance of xs:QName", "true"),
        ("xs:QName('p:x') instance of xs:string", "false"),
        ("'p:x' castable as xs:QName", "true"),
        ("'x' castable as xs:QName", "true"),
        ("'z:x' castable as xs:QName", "false"),
        ("'1x' castable as xs:QName", "false"),
        ("xs:QName('p:x') castable as xs:QName", "true"),
        ("() castable as xs:QName?", "true"),
        ("() castable as xs:QName", "false"),
        ("count(() cast as xs:QName?)", "0"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    for (expr, code) in [
        ("xs:QName('p:x') lt xs:QName('p:y')", "XPTY0004"),
        ("xs:QName('p:x') = 'p:x'", "XPTY0004"),
        ("xs:QName('p:x') cast as xs:integer", "XPTY0004"),
        ("xs:QName('p:x') + 1", "XPTY0004"),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }
}

#[test]
fn a_name_that_is_no_string_literal_is_a_compile_error() {
    let ctx = StaticContext::new().namespace("p", "urn:p");
    let compile = |source: &str| Program::compile(&Expr::parse(source).unwrap(), &ctx);

    for source in [
        "xs:QName(string(/r))",
        "xs:QName(/r/@a)",
        "xs:QName(1)",
        "xs:QName(('p:x', 'p:y'))",
        "xs:QName(())",
        "xs:QName('p:x', 'p:y')",
        "string(/r) cast as xs:QName",
        "xs:anyURI('a') cast as xs:QName",
        "/r cast as xs:QName",
        "string(/r) castable as xs:QName",
        "(/r, 1) cast as xs:QName?",
        "xs:QName('1x')",
        "xs:QName('p:x:y')",
    ] {
        let result = compile(source);

        assert!(
            matches!(
                result,
                Err(CompileError::Unsupported { .. } | CompileError::UnknownFunction { .. })
            ) || Expr::parse(source).is_err(),
            "{source}: {result:?}"
        );
    }

    assert!(matches!(
        compile("xs:QName('z:x')"),
        Err(CompileError::UnknownPrefix { prefix }) if prefix == "z"
    ));
    assert!(matches!(
        compile("'z:x' cast as xs:QName"),
        Err(CompileError::UnknownPrefix { prefix }) if prefix == "z"
    ));
}

#[test]
fn the_cast_targets_without_values_are_compile_errors() {
    let ctx = StaticContext::new();
    let compile = |source: &str| Program::compile(&Expr::parse(source).unwrap(), &ctx);

    for source in [
        "1 cast as xs:NOTATION",
        "1 castable as xs:NOTATION",
        "'a' cast as xs:anyAtomicType",
        "'a' castable as xs:anyAtomicType",
        "'a' cast as xs:anySimpleType",
        "'a' cast as xs:NMTOKENS",
        "'a' cast as xs:IDREFS",
        "'a' castable as xs:ENTITIES",
        "1 instance of xs:NOTATION",
        "1 instance of xs:NMTOKENS",
    ] {
        assert!(
            matches!(compile(source), Err(CompileError::Unsupported { .. })),
            "{source}"
        );
    }

    for source in [
        "xs:NOTATION('a')",
        "xs:anyAtomicType(1)",
        "xs:anySimpleType(1)",
        "xs:NMTOKENS('a')",
    ] {
        assert!(
            matches!(compile(source), Err(CompileError::UnknownFunction { .. })),
            "{source}"
        );
    }

    assert!(compile("1 instance of xs:anyAtomicType").is_ok());
}

#[test]
fn binary_values_cast_into_each_other() {
    for (expr, expected) in [
        ("xs:hexBinary('0a0B')", "0A0B"),
        ("xs:hexBinary(' 0A ')", "0A"),
        ("xs:hexBinary('')", ""),
        ("xs:base64Binary('AQID')", "AQID"),
        ("xs:base64Binary(' AQ ID ')", "AQID"),
        ("xs:base64Binary(xs:hexBinary('010203'))", "AQID"),
        ("xs:hexBinary(xs:base64Binary('AQID'))", "010203"),
        ("xs:string(xs:hexBinary('0a'))", "0A"),
        ("xs:hexBinary('0a') cast as xs:string", "0A"),
        ("xs:hexBinary(/r/h)", "0A0B"),
        ("xs:hexBinary('0a') eq xs:hexBinary('0A')", "true"),
        ("xs:hexBinary('0a') != xs:hexBinary('0B')", "true"),
        ("xs:base64Binary('AQID') = xs:base64Binary('AQID')", "true"),
        ("/r/h = xs:hexBinary('0A0B')", "true"),
        ("xs:hexBinary('0a') instance of xs:hexBinary", "true"),
        ("xs:hexBinary('0a') instance of xs:base64Binary", "false"),
        ("xs:hexBinary('0a') castable as xs:base64Binary", "true"),
        ("xs:hexBinary('0a') castable as xs:integer", "false"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    for (expr, code) in [
        ("xs:hexBinary('0')", "FORG0001"),
        ("xs:hexBinary('zz')", "FORG0001"),
        ("xs:base64Binary('A')", "FORG0001"),
        ("xs:base64Binary('!!!!')", "FORG0001"),
        ("xs:hexBinary(1)", "XPTY0004"),
        ("boolean(xs:hexBinary('0a'))", "FORG0006"),
        ("xs:hexBinary('0a') lt xs:hexBinary('0b')", "XPTY0004"),
        ("xs:hexBinary('0a') = xs:base64Binary('Cg==')", "XPTY0004"),
        ("xs:hexBinary('0a') = 'a'", "XPTY0004"),
        ("xs:hexBinary('0a') cast as xs:integer", "XPTY0004"),
        ("xs:hexBinary('0a') + 1", "XPTY0004"),
        ("max((xs:hexBinary('0a'), xs:hexBinary('0b')))", "FORG0006"),
        ("/r/u = xs:hexBinary('0A')", "FORG0001"),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }
}

#[test]
fn derived_types_check_their_facets() {
    for (expr, expected) in [
        ("xs:byte('127')", "127"),
        ("xs:byte(' -128 ')", "-128"),
        ("xs:byte(5.9e0)", "5"),
        ("xs:byte(xs:float('5.9'))", "5"),
        ("xs:short(300)", "300"),
        ("xs:int('2147483647')", "2147483647"),
        ("xs:long('9223372036854775807')", "9223372036854775807"),
        ("xs:unsignedByte('255')", "255"),
        ("xs:unsignedShort('65535')", "65535"),
        ("xs:unsignedInt('4294967295')", "4294967295"),
        (
            "xs:unsignedLong('18446744073709551615')",
            "18446744073709551615",
        ),
        ("xs:nonNegativeInteger(0)", "0"),
        ("xs:nonPositiveInteger('-0')", "0"),
        ("xs:positiveInteger('1')", "1"),
        ("xs:negativeInteger(-1)", "-1"),
        ("xs:byte(true())", "1"),
        ("xs:int(xs:byte('5'))", "5"),
        ("xs:integer(xs:byte('5'))", "5"),
        ("xs:string(xs:byte('5'))", "5"),
        ("xs:token('  a   b ')", "a b"),
        ("xs:normalizedString('a  b')", "a  b"),
        ("xs:NCName('abc')", "abc"),
        ("xs:Name('a:b')", "a:b"),
        ("xs:NMTOKEN(' a-b ')", "a-b"),
        ("xs:language('en-US')", "en-US"),
        ("xs:ID('x')", "x"),
        ("xs:IDREF('x')", "x"),
        ("xs:ENTITY('x')", "x"),
        ("xs:token(xs:anyURI(' a '))", "a"),
        ("xs:token(5)", "5"),
        ("xs:token(xs:QName('p:x'))", "p:x"),
        (
            "xs:dateTimeStamp('2024-03-01T10:00:00Z')",
            "2024-03-01T10:00:00Z",
        ),
        (
            "xs:dateTimeStamp(xs:dateTime('2024-03-01T10:00:00+01:00'))",
            "2024-03-01T10:00:00+01:00",
        ),
        (
            "xs:dateTime(xs:dateTimeStamp('2024-03-01T10:00:00Z'))",
            "2024-03-01T10:00:00Z",
        ),
        (
            "xs:date(xs:dateTimeStamp('2024-03-01T10:00:00Z'))",
            "2024-03-01Z",
        ),
        (
            "xs:dateTimeStamp(xs:date('2024-03-01Z'))",
            "2024-03-01T00:00:00Z",
        ),
        (
            "xs:dateTimeStamp('2024-03-01T10:00:00Z') = xs:dateTime('2024-03-01T10:00:00Z')",
            "true",
        ),
        (
            "xs:dateTimeStamp('2024-03-01T10:00:00Z') - xs:dateTime('2024-03-01T09:00:00Z')",
            "PT1H",
        ),
        (
            "xs:dateTimeStamp('2024-03-01T10:00:00Z') + xs:dayTimeDuration('P1D')",
            "2024-03-02T10:00:00Z",
        ),
        (
            "year-from-dateTime(xs:dateTimeStamp('2024-03-01T10:00:00Z'))",
            "2024",
        ),
        ("/r/n/xs:byte(@v)", "5"),
        ("xs:int(/r/n/@v) + 1", "6"),
        ("/r/n/@v = xs:short(5)", "true"),
        ("xs:byte('5') + xs:byte('6')", "11"),
        ("xs:byte('5') eq 5", "true"),
        ("xs:byte('5') lt xs:long('6')", "true"),
        ("max((xs:byte('5'), xs:long('6')))", "6"),
        ("sum((xs:byte('5'), xs:byte('6')))", "11"),
        ("abs(xs:byte('-5'))", "5"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn derived_types_reject_what_breaks_their_facets() {
    for (expr, code) in [
        ("xs:byte('128')", "FORG0001"),
        ("xs:byte(300)", "FORG0001"),
        ("xs:byte(300.5)", "FORG0001"),
        ("xs:unsignedByte('-1')", "FORG0001"),
        ("xs:unsignedLong('18446744073709551616')", "FORG0001"),
        ("xs:positiveInteger('0')", "FORG0001"),
        ("xs:positiveInteger(-1)", "FORG0001"),
        ("xs:negativeInteger(0)", "FORG0001"),
        ("xs:nonNegativeInteger(-1)", "FORG0001"),
        ("xs:nonPositiveInteger(1)", "FORG0001"),
        ("xs:int('x')", "FORG0001"),
        ("xs:int(xs:float('NaN'))", "FOCA0002"),
        ("xs:NCName('a:b')", "FORG0001"),
        ("xs:NCName('')", "FORG0001"),
        ("xs:Name('1a')", "FORG0001"),
        ("xs:NMTOKEN('a b')", "FORG0001"),
        ("xs:language('x y')", "FORG0001"),
        ("xs:ID('a b')", "FORG0001"),
        ("xs:dateTimeStamp('2024-03-01T10:00:00')", "FORG0001"),
        (
            "xs:dateTimeStamp(xs:dateTime('2024-03-01T10:00:00'))",
            "FORG0001",
        ),
        ("xs:dateTimeStamp(xs:date('2024-03-01'))", "FORG0001"),
        ("xs:byte(xs:date('2024-03-01'))", "XPTY0004"),
        ("xs:int(xs:hexBinary('0A'))", "XPTY0004"),
        ("/r/u/xs:byte(.)", "FORG0001"),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }
}

#[test]
fn derived_types_are_instances_of_their_bases() {
    for (expr, expected) in [
        ("xs:byte('1') instance of xs:byte", "true"),
        ("xs:byte('1') instance of xs:short", "true"),
        ("xs:byte('1') instance of xs:int", "true"),
        ("xs:byte('1') instance of xs:long", "true"),
        ("xs:byte('1') instance of xs:integer", "true"),
        ("xs:byte('1') instance of xs:decimal", "true"),
        ("xs:byte('1') instance of xs:unsignedByte", "false"),
        ("xs:byte('1') instance of xs:string", "false"),
        ("xs:int('1') instance of xs:byte", "false"),
        ("5 instance of xs:byte", "false"),
        ("5 instance of xs:integer", "true"),
        (
            "xs:unsignedByte('1') instance of xs:nonNegativeInteger",
            "true",
        ),
        ("xs:unsignedByte('1') instance of xs:unsignedLong", "true"),
        (
            "xs:positiveInteger('1') instance of xs:nonNegativeInteger",
            "true",
        ),
        (
            "xs:negativeInteger('-1') instance of xs:nonPositiveInteger",
            "true",
        ),
        ("xs:token('a') instance of xs:normalizedString", "true"),
        ("xs:token('a') instance of xs:string", "true"),
        ("xs:NCName('a') instance of xs:Name", "true"),
        ("xs:NCName('a') instance of xs:token", "true"),
        ("xs:ID('a') instance of xs:NCName", "true"),
        ("xs:NMTOKEN('a') instance of xs:token", "true"),
        ("xs:language('en') instance of xs:token", "true"),
        ("xs:string('a') instance of xs:token", "false"),
        (
            "xs:dateTimeStamp('2024-03-01T10:00:00Z') instance of xs:dateTime",
            "true",
        ),
        (
            "xs:dateTime('2024-03-01T10:00:00Z') instance of xs:dateTimeStamp",
            "false",
        ),
        (
            "(xs:byte('1'), xs:short('2')) instance of xs:short+",
            "true",
        ),
        (
            "(xs:byte('1'), xs:short('2')) instance of xs:byte+",
            "false",
        ),
        ("xs:byte('1') treat as xs:integer", "1"),
        ("(xs:byte('5') + xs:byte('6')) instance of xs:byte", "false"),
        (
            "(xs:byte('5') cast as xs:integer) instance of xs:byte",
            "false",
        ),
        (
            "(xs:byte('5') cast as xs:short) instance of xs:short",
            "true",
        ),
        (
            "(xs:token('a') cast as xs:string) instance of xs:token",
            "false",
        ),
        ("xs:byte('1') castable as xs:unsignedByte", "true"),
        ("xs:byte('-1') castable as xs:unsignedByte", "false"),
        ("300 castable as xs:byte", "false"),
        ("'a b' castable as xs:NCName", "false"),
        ("'ab' castable as xs:NCName", "true"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    assert_eq!(texts!("xs:byte('1') treat as xs:string"), Err("XPDY0050"));
}

#[test]
fn distinct_values_know_every_new_type() {
    for (expr, expected) in [
        ("count(distinct-values((xs:float('1.5'), xs:float('1.5'), xs:float('2.5'))))", "2"),
        ("count(distinct-values((xs:float('NaN'), xs:float('NaN'))))", "1"),
        ("count(distinct-values((xs:float('1.5'), 1.5e0, 1.5)))", "1"),
        ("count(distinct-values(('a', xs:anyURI('a'), xs:anyURI('b'))))", "2"),
        ("count(distinct-values((xs:QName('p:x'), xs:QName('q:x'), xs:QName('p:y'))))", "2"),
        ("count(distinct-values((xs:hexBinary('0A'), xs:hexBinary('0a'), xs:hexBinary('0B'))))", "2"),
        ("count(distinct-values((xs:base64Binary('AQID'), xs:base64Binary('AQID'), xs:base64Binary('AQIE'))))", "2"),
        ("count(distinct-values((xs:hexBinary('0A'), xs:base64Binary('Cg=='))))", "2"),
        ("count(distinct-values((xs:byte('1'), 1, xs:long('1'), 1.0)))", "1"),
        ("count(distinct-values((xs:token('a'), 'a', xs:NCName('a'))))", "1"),
        ("count(distinct-values((xs:dateTimeStamp('2024-03-01T10:00:00Z'), xs:dateTime('2024-03-01T10:00:00Z'))))", "1"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn a_lookup_by_a_value_of_a_new_type_keeps_the_index_of_its_base_or_none() {
    for (source, expected, streamed) in [
        ("xs:int(5)", Ok("3"), true),
        ("xs:byte('7')", Ok("8"), true),
        ("xs:unsignedLong('6')", Ok("4"), true),
        ("xs:positiveInteger('9')", Ok("0"), true),
        ("xs:token('5')", Ok("2"), true),
        ("xs:NCName('x')", Ok("0"), true),
        ("xs:float('5')", Ok("3"), false),
        ("xs:float('6.5')", Ok("0"), false),
        ("xs:anyURI('5')", Ok("2"), false),
        ("xs:QName('p:x')", Err("XPTY0004"), false),
    ] {
        let expr = format!("for $x in {source} return sum(/r/a[@k = $x]/@n)");
        let runs = Runs::of(LOOKUP_XML, &expr);

        assert_eq!(runs.stream, runs.tree, "{expr}");
        assert_eq!(runs.accumulated, runs.tree, "{expr}");
        assert_eq!(
            runs.tree
                .map(|values| values.iter().map(ToString::to_string).collect::<Vec<_>>()),
            expected.map(|text| vec![text.to_owned()]),
            "{expr}"
        );
        assert_eq!(runs.streamed, streamed, "{expr}");
    }

    for (source, expected) in [
        ("xs:hexBinary('0A')", Ok("3")),
        ("xs:hexBinary('0C')", Ok("8")),
        ("xs:hexBinary('FF')", Ok("0")),
        ("xs:base64Binary('Cg==')", Err("FORG0001")),
    ] {
        let expr = format!("for $x in {source} return sum(/r/a[@h = $x]/@n)");
        let runs = Runs::of(LOOKUP_XML, &expr);

        assert_eq!(runs.stream, runs.tree, "{expr}");
        assert_eq!(runs.accumulated, runs.tree, "{expr}");
        assert_eq!(
            runs.tree
                .map(|values| values.iter().map(ToString::to_string).collect::<Vec<_>>()),
            expected.map(|text| vec![text.to_owned()]),
            "{expr}"
        );
        assert!(!runs.streamed, "{expr}");
    }
}

#[test]
fn a_lookup_by_a_key_of_a_derived_type_has_an_index() {
    for (key, source, expected) in [
        ("xs:int(@k)", "5", Ok("3")),
        ("xs:token(@k)", "'5'", Ok("3")),
        ("xs:token(@k)", "5", Err("XPTY0004")),
        ("xs:float(@k)", "5", Ok("3")),
    ] {
        let expr = format!("for $x in {source} return sum(/r/a[{key} = $x]/@n)");
        let runs = Runs::of(LOOKUP_XML, &expr);

        assert_eq!(runs.stream, runs.tree, "{expr}");
        assert_eq!(runs.accumulated, runs.tree, "{expr}");
        assert_eq!(
            runs.tree
                .map(|values| values.iter().map(ToString::to_string).collect::<Vec<_>>()),
            expected.map(|text| vec![text.to_owned()]),
            "{expr}"
        );
    }

    let derived = Runs::of(
        LOOKUP_XML,
        "for $x in 5 return sum(/r/a[xs:int(@k) = $x]/@n)",
    );
    assert!(derived.streamed);
    let float = Runs::of(
        LOOKUP_XML,
        "for $x in 5 return sum(/r/a[xs:float(@k) = $x]/@n)",
    );
    assert!(!float.streamed);
}
