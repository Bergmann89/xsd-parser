use std::error::Error;

use roxmltree::Document;
use xsd_parser_types::xml::Integer;
use xsd_parser_xpath::{
    AtomicValue, DynamicContext, EvalError, Expr, Item, NodeKind, Program, QName, RoxNode,
    Sequence, XNode, MAX_RANGE_ITEMS,
};

use crate::utils::{boolean, dec, err, eval, eval_with, factur_x_context, one, value};

const ATTRIBUTES: &str = r#"<r xmlns:p="urn:p"><e v="x" id="1"/><e v="y" id="2"/><e id="3"/><e p:v="x" id="4"/><e v="x" id="5"/><e v="12.5" id="6"/></r>"#;

const NAMES: &str = r#"<r xmlns:p="urn:p" xmlns:q="urn:q"><p:a q:k="1" k="2"/><q:a/><a/>t<b/></r>"#;

const XML: &str = r#"<r xmlns:p="urn:p"><a id="1">x</a><a id="2"><b>y</b><b>z</b></a><p:c n=" 12.50 ">3</p:c><d>10</d><d>20</d><d>abc</d></r>"#;

#[test]
fn forward_axes() {
    assert_eq!(names("/r/*"), ["a", "a", "c", "d", "d", "d"]);
    assert_eq!(names("/r/a/@id"), ["@id", "@id"]);
    assert_eq!(names("/r/a/self::a"), ["a", "a"]);
    assert!(names("/r/a/self::b").is_empty());
    assert_eq!(names("//b"), ["b", "b"]);
    assert_eq!(
        names("/r/a[2]/descendant::node()"),
        ["b", "#text", "b", "#text"]
    );
    assert_eq!(names("/r/a[2]/descendant-or-self::*"), ["a", "b", "b"]);
    assert_eq!(
        names("/r/a[1]/following-sibling::*"),
        ["a", "c", "d", "d", "d"]
    );
    assert_eq!(
        names("/r/a[2]/b[1]/following::node()"),
        ["b", "#text", "c", "#text", "d", "#text", "d", "#text", "d", "#text"]
    );
    assert_eq!(names("/r/a[1]/@id/following::*[1]"), ["a"]);
}

#[test]
fn reverse_axes() {
    assert_eq!(names("//b[1]/.."), ["a"]);
    assert_eq!(names("//@n/parent::*"), ["c"]);
    assert_eq!(names("//b[1]/ancestor::*"), ["r", "a"]);
    assert_eq!(names("//b[1]/ancestor::*[1]"), ["a"]);
    assert_eq!(names("//b[1]/ancestor-or-self::*"), ["r", "a", "b"]);
    assert_eq!(names("/r/d[1]/preceding-sibling::*"), ["a", "a", "c"]);
    assert_eq!(names("/r/d[1]/preceding-sibling::*[1]"), ["c"]);
    assert_eq!(
        names("//b[2]/preceding::node()"),
        ["a", "#text", "b", "#text"]
    );
    assert_eq!(names("//b[2]/preceding::*[1]"), ["b"]);
    assert!(names("/r/a[1]/@id/preceding-sibling::node()").is_empty());
}

#[test]
fn node_tests() {
    assert_eq!(names("/r/a[1]/text()"), ["#text"]);
    assert_eq!(one!("count(/r/node())"), int(6));
    assert_eq!(one!("count(/r/element())"), int(6));
    assert_eq!(names("/r/element(a)"), ["a", "a"]);
    assert_eq!(names("/r/a/attribute(id)"), ["@id", "@id"]);
    assert_eq!(names("/r/a/attribute()"), ["@id", "@id"]);
    assert_eq!(names("/r/p:c"), ["c"]);
    assert_eq!(names("/r/p:*"), ["c"]);
    assert_eq!(names("/r/*:c"), ["c"]);
    assert!(names("/r/c").is_empty());
    assert_eq!(names("/self::document-node()"), ["/"]);
    assert_eq!(names("/"), ["/"]);
}

#[test]
fn default_namespace_does_not_match_unprefixed_names() -> Result<(), Box<dyn Error>> {
    let xml = r#"<x xmlns="urn:d"><a/></x>"#;
    assert_eq!(eval!(xml, "count(/x/a)")?, [int(0)]);
    assert_eq!(eval!(xml, "count(/*:x/*:a)")?, [int(1)]);

    Ok(())
}

#[test]
fn predicates_and_filters() {
    assert_eq!(
        value!("string(/r/d[2])"),
        [AtomicValue::from("20".to_owned())]
    );
    assert_eq!(
        value!("string(/r/d[last()])"),
        [AtomicValue::from("abc".to_owned())]
    );
    assert_eq!(one!("count(/r/d[position() > 1])"), int(2));
    assert_eq!(one!("count(/r/a[@id = '2']/b)"), int(2));
    assert_eq!(one!("count(/r/a[b])"), int(1));
    assert_eq!(value!("(1, 2, 3)[. > 1]"), [int(2), int(3)]);
    assert_eq!(value!("(4, 5, 6)[2]"), [int(5)]);
    assert_eq!(value!("(4, 5, 6)[2.5]"), Vec::<AtomicValue>::new());
    assert_eq!(err!("(1, 2)[a]"), "XPTY0020");
}

#[test]
fn paths() {
    assert_eq!(
        value!("/r/a/string(@id)"),
        [
            AtomicValue::from("1".to_owned()),
            AtomicValue::from("2".to_owned())
        ]
    );
    assert_eq!(one!("count(/r/a/../a)"), int(2)); // deduplicated
    assert_eq!(err!("(1)/a"), "XPTY0019");
    assert_eq!(err!("/r/(a, 1)"), "XPTY0018");
    assert_eq!(one!("count(.)"), int(1));
}

#[test]
fn general_comparisons() {
    assert!(boolean!("/r/d = 20"));
    assert_eq!(err!("/r/d = 30"), "FORG0001"); // reaches 'abc'
    assert!(boolean!("/r/p:c/@n = 12.5"));
    assert!(!boolean!("/r/p:c/@n = '12.5'"));
    assert!(boolean!("'abc' < 'abd'"));
    assert!(!boolean!("1 != 1"));
    assert!(boolean!("(1, 2) = (2, 3)"));
    assert!(!boolean!("() = 1"));
    assert!(!boolean!("/r/a/@id = /r/d"));
    assert!(boolean!("/r/d[1] = '10'"));
    assert_eq!(err!("'1' = 1"), "XPTY0004");
    assert!(boolean!("1 = 1.0"));
    assert!(boolean!("1 < 1.5e0"));
    assert!(boolean!("/r/a/@id = /r/a/@id"));
    assert!(boolean!("/r/d[1] > /r/p:c/@n")); // untyped against untyped is a string comparison
    assert!(boolean!("/r/d[1] < '9'"));
    assert!(!boolean!("/r/d[3] != 'abc'"));
    assert!(boolean!("/r/d != 'abc'"));
    assert!(boolean!("/r/d = ('x', 'abc')"));
    assert!(boolean!("('x', 10) = /r/d[1]"));
    assert_eq!(err!("/r/d[1] = true()"), "FORG0001");
    assert!(boolean!("/r/d[1] = 10.0")); // untyped against a number is numeric
    assert!(!boolean!("/r/d[1] < 9"));
    assert_eq!(err!("/r/d[3] = 1"), "FORG0001");
    assert_eq!(err!("'a' = 1"), "XPTY0004");
}

#[test]
fn value_comparisons() {
    assert!(boolean!("1 eq 1.0"));
    assert!(boolean!("/r/d[1] eq '10'"));
    assert_eq!(err!("/r/d[1] eq 10"), "XPTY0004");
    assert!(value!("() eq 1").is_empty());
    assert_eq!(err!("(1, 2) eq 1"), "XPTY0004");
    assert!(boolean!("'b' gt 'a'"));
    assert!(boolean!("/r/d[1] eq /r/d[1]"));
    assert!(boolean!("/r/d[1] lt /r/d[3]"));
    assert!(boolean!("/r/d[2] gt /r/d[1]"));
    assert!(boolean!("/r/a[1] ne 'y'"));
    assert!(boolean!("0e0 div 0 ne 0e0 div 0")); // NaN ne NaN
}

#[test]
fn node_comparisons() {
    assert!(boolean!("/r/a[1] is /r/a[1]"));
    assert!(boolean!("/r/a[1] << /r/a[2]"));
    assert!(!boolean!("/r/a[1] >> /r/a[2]"));
    assert!(value!("() is /r").is_empty());
    assert_eq!(err!("1 is /r"), "XPTY0004");
}

#[test]
fn arithmetic() {
    assert_eq!(one!("1 + 2"), int(3));
    assert_eq!(one!("5 div 2"), dec!("2.5"));
    assert_eq!(one!("5 idiv 2"), int(2));
    assert_eq!(one!("5 mod 2"), int(1));
    assert_eq!(one!("-5 mod 2"), int(-1));
    assert_eq!(one!("1.5 * 2"), dec!("3.0"));
    assert_eq!(one!("1e0 + 1"), AtomicValue::from(2.0));
    assert_eq!(one!("/r/d[1] + 1"), AtomicValue::from(11.0));
    assert_eq!(one!("1 div 3"), dec!("0.3333333333333333333333333333"));
    assert_eq!(err!("1 div 0"), "FOAR0001");
    assert_eq!(err!("1.0 div 0"), "FOAR0001");
    assert_eq!(err!("1 idiv 0"), "FOAR0001");
    assert_eq!(err!("1 mod 0"), "FOAR0001");
    assert_eq!(one!("1e0 div 0"), AtomicValue::from(f64::INFINITY));
    assert_eq!(one!("9223372036854775807 + 1"), big("9223372036854775808"));
    assert_eq!(
        err!("xs:decimal('79228162514264337593543950335') * 10"),
        "FOAR0002"
    );
    assert!(value!("() + 1").is_empty());
    assert_eq!(err!("'a' + 1"), "XPTY0004");
    assert_eq!(err!("(1, 2) + 1"), "XPTY0004");
    assert_eq!(one!("-(1)"), int(-1));
    assert_eq!(one!("--1"), int(1));
    assert_eq!(one!("+5"), int(5));
    assert_eq!(one!("+/r/d[1]"), AtomicValue::from(10.0));
    assert_eq!(err!("+'1'"), "XPTY0004");
    assert_eq!(err!("(1e0 div 0) idiv 1e0"), "FOAR0002");
    assert_eq!(err!("1e0 idiv (0e0 div 0)"), "FOAR0002");
    assert_eq!(err!("1e0 idiv 0e0"), "FOAR0001");
    assert_eq!(one!("1e0 idiv (1e0 div 0)"), int(0));
    assert_eq!(one!("-/r/d[1]"), AtomicValue::from(-10.0));
    assert_eq!(err!("-'1'"), "XPTY0004");
}

#[test]
fn sequences_ranges_and_sets() {
    assert_eq!(value!("(1, (2, 3), ())"), [int(1), int(2), int(3)]);
    assert_eq!(value!("1 to 3"), [int(1), int(2), int(3)]);
    assert!(value!("3 to 1").is_empty());
    assert!(value!("() to 3").is_empty());
    assert_eq!(value!("count(/r/a | /r/d)"), [int(5)]);
    assert_eq!(names("/r/d[1] | /r/a"), ["a", "a", "d"]);
    assert_eq!(names("/r/* intersect /r/a"), ["a", "a"]);
    assert_eq!(names("/r/* except /r/a"), ["c", "d", "d", "d"]);
    assert_eq!(err!("1 | /r"), "XPTY0004");
}

#[test]
fn logic_and_control_flow() {
    assert!(!boolean!("1 and 0"));
    assert!(boolean!("() or 1"));
    assert_eq!(one!("if (/r/a) then 1 else 2"), int(1));
    assert_eq!(err!("if ((1, 2)) then 1 else 0"), "FORG0006");
    assert_eq!(
        value!("for $x in (1, 2, 3) return $x * 2"),
        [int(2), int(4), int(6)]
    );
    assert_eq!(
        value!("for $x in (1, 2), $y in (10, 20) return $x + $y"),
        [int(11), int(21), int(12), int(22)]
    );
    assert_eq!(one!("let $x := 1 return $x + 1"), int(2));
    assert_eq!(
        one!("let $x := 1 return let $y := $x + 1 return $y * 2"),
        int(4)
    );
    assert_eq!(
        one!("let $x := 1 return (let $x := 2 return $x) + $x"),
        int(3)
    );
    assert_eq!(
        value!("let $x := 1, $y := $x + 1 return ($x, $y)"),
        [int(1), int(2)]
    );
    assert_eq!(one!("let $s := /r/a return count($s)"), int(2));
    assert!(boolean!("some $x in (1, 2) satisfies $x > 1"));
    assert!(!boolean!("every $x in (1, 2) satisfies $x > 1"));
    assert!(boolean!("every $x in () satisfies false()"));
    assert!(boolean!("every $x in (1, 2), $y in ($x) satisfies $x = $y"));
}

#[test]
fn types() {
    assert_eq!(one!("'12' cast as xs:integer"), int(12));
    assert_eq!(err!("'abc' cast as xs:decimal"), "FORG0001");
    assert!(value!("() cast as xs:integer?").is_empty());
    assert_eq!(err!("() cast as xs:integer"), "XPTY0004");
    assert_eq!(err!("(1, 2) cast as xs:integer"), "XPTY0004");
    assert_eq!(one!("/r/d[1] cast as xs:double"), AtomicValue::from(10.0));
    assert!(boolean!("'1' castable as xs:double"));
    assert!(!boolean!("'x' castable as xs:double"));
    assert!(boolean!("5 instance of xs:integer"));
    assert!(boolean!("5 instance of xs:decimal"));
    assert!(!boolean!("5 instance of xs:string"));
    assert!(!boolean!("/r/d[1] instance of xs:string"));
    assert!(boolean!("(1, 2) instance of xs:integer+"));
    assert!(!boolean!("(1, 2) instance of xs:integer?"));
    assert!(boolean!("() instance of empty-sequence()"));
    assert!(boolean!("/r/a instance of element()*"));
    assert!(boolean!("/r/a[1]/@id instance of attribute(id)"));
    assert_eq!(one!("count(/r/a[1] treat as element())"), int(1));
    assert_eq!(err!("1 treat as xs:string"), "XPDY0050");
}

#[test]
fn variables() -> Result<(), Box<dyn Error>> {
    let result = eval_with!(XML, "$v + 1", ctx => {
        ctx.variable(QName::local("v"), Sequence::from(int(41)))
    });
    assert_eq!(result?, [int(42)]);
    assert_eq!(eval!(XML, "$v").unwrap_err().code, "XPDY0002"); // declared, not supplied

    Ok(())
}

#[test]
fn attribute_predicates() -> Result<(), Box<dyn Error>> {
    let xy = [text("x"), text("y")];

    assert_eq!(first_value("count(/r/e[@v = 'x'])", None)?, int(2));
    assert_eq!(first_value("count(/r/e[@p:v = 'x'])", None)?, int(1));
    assert_eq!(first_value("count(/r/e[@*:v = 'x'])", None)?, int(3));
    assert_eq!(first_value("count(/r/e[@* = 'x'])", None)?, int(3));
    assert_eq!(
        first_value("count(/r/e[attribute(v) = 'x'])", None)?,
        int(2)
    );
    assert_eq!(first_value("count(/r/e[@* = '1'])", None)?, int(1));
    assert_eq!(first_value("count(/r/e[@v = $v])", Some(&xy))?, int(3));
    assert_eq!(first_value("count(/r/e[@v = $v])", Some(&[]))?, int(0));
    let untyped = "count(for $w in /r/e[1]/@v return /r/e[@v = $w])";
    assert_eq!(first_value(untyped, None)?, int(2));
    assert_eq!(error_code("count(/r/e[@v = 12.5])", None)?, "FORG0001");
    assert_eq!(first_value("count(/r/e[@id = 3])", None)?, int(1));
    assert_eq!(
        error_code("count(/r/e[@v = $v])", Some(&[text("x"), int(1)]))?,
        "FORG0001"
    );
    assert_eq!(first_value("count(/r/e[@v = '12.50'])", None)?, int(0));
    assert_eq!(first_value("count(/r/e[@v = '12.5'])", None)?, int(1));
    assert_eq!(first_value("count(/r/e[@v = ('x', 'y')])", None)?, int(3));
    assert_eq!(first_value("count(/r/e[@v != $v])", Some(&xy))?, int(4));
    assert_eq!(first_value("count(/r/e[@v != 'x'])", None)?, int(2));
    assert_eq!(
        first_value("string(/r/e[@v = $v][2]/@id)", Some(&xy))?,
        text("2")
    );
    assert_eq!(
        first_value("string(/r/e[@v = 'x'][last()]/@id)", None)?,
        text("5")
    );
    let ids = "string-join(/r/e[@v = $v]/@id, ',')";
    assert_eq!(first_value(ids, Some(&xy))?, text("1,2,5"));
    assert_eq!(first_value("count((/r/e)[@v = 'x'])", None)?, int(2));
    assert_eq!(error_code("count(/r/e[@v = $v])", None)?, "XPDY0002");
    assert_eq!(first_value("count(/r/none[@v = $v])", None)?, int(0));
    assert_eq!(error_code("count((1, 2)[@v = $v])", None)?, "XPTY0020");
    assert_eq!(
        error_code("count((/r/e[1], 1)[@v = 'x'])", None)?,
        "XPTY0020"
    );

    Ok(())
}

#[test]
fn name_tests_compare_namespace_and_local_name() -> Result<(), Box<dyn Error>> {
    assert_eq!(count_in_names("/r/p:a")?, int(1));
    assert_eq!(count_in_names("/r/q:a")?, int(1));
    assert_eq!(count_in_names("/r/a")?, int(1));
    assert_eq!(count_in_names("/r/*:a")?, int(3));
    assert_eq!(count_in_names("/r/p:*")?, int(1));
    assert_eq!(count_in_names("/r/*")?, int(4));
    assert_eq!(count_in_names("/r/node()")?, int(5));
    assert_eq!(
        eval!(NAMES, "string(/r/node()[4])")?,
        [AtomicValue::from("t".to_owned())]
    );
    assert_eq!(count_in_names("/r/p:a/@q:k")?, int(1));
    assert_eq!(count_in_names("/r/p:a/@k")?, int(1));
    assert_eq!(count_in_names("/r/p:a/@*:k")?, int(2));
    assert_eq!(
        eval!(NAMES, "string-join(/r/p:a/@*, ',')")?,
        [AtomicValue::from("1,2".to_owned())]
    );

    Ok(())
}

#[test]
fn maximal_nesting_compiles_and_evaluates() {
    let depth = xsd_parser_xpath::MAX_NESTING_DEPTH - 1;
    let expr = format!("{}1{}", "(".repeat(depth), ")".repeat(depth));
    assert_eq!(one!(&expr), int(1));
}

#[test]
fn range_limit() {
    assert_eq!(one!("count(1 to 1000)"), int(1000));
    assert_eq!(
        err!(&format!("count(1 to {})", MAX_RANGE_ITEMS + 1)),
        "XPDY0130"
    );
    assert_eq!(err!("1 to 9223372036854775807"), "XPDY0130");
    assert_eq!(
        err!("-9223372036854775807 to 9223372036854775807"),
        "XPDY0130"
    );
}

#[test]
fn unary_signs_may_be_separated_by_whitespace() {
    assert_eq!(one!("- -1"), int(1));
    assert_eq!(one!("- - - -1"), int(1));
    assert_eq!(one!("+ - 1"), int(-1));
}

#[test]
fn comments_do_not_change_the_value() {
    assert_eq!(one!("(: sum :) 1 (: a :) + (: b :) 2 (: c :)"), int(3));
    assert_eq!(one!("count((: all :) /r/(: b :) a (: c :))"), int(2));
    assert_eq!(one!("count(/r/a[(: second :) 2 (: c :)]/b)"), int(2));
    assert_eq!(
        one!("string-join(('a', (: x :) 'b'), (: sep :) '-')"),
        text("a-b")
    );
    assert_eq!(one!("'(: no :)'"), text("(: no :)"));
    assert_eq!(
        one!("concat('(:', ':)', (: c :) '(: x :)')"),
        text("(::)(: x :)")
    );
    assert_eq!(one!("(: ((: nested :)) :) 'x'"), text("x"));
}

#[test]
fn string_concatenation_joins_the_atomized_operands() {
    for (expr, expected) in [
        ("'a' || 'b'", "ab"),
        ("'a' || 'b' || 'c' || 'd'", "abcd"),
        ("1 || 2", "12"),
        ("1.50 || 2e0 || true()", "1.52true"),
        ("() || 'x'", "x"),
        ("'x' || ()", "x"),
        ("() || ()", ""),
        ("/r/d[1] || '-' || /r/d[2]", "10-20"),
        ("/r/a[1] || '!'", "x!"),
        ("/r/p:c/@n || '|'", " 12.50 |"),
        ("/r/a[3] || /r/a[4] || 'z'", "z"),
        ("'(:' || ':)'", "(::)"),
        ("(: c :) 'a' (: c :) || (: c :) 'b'", "ab"),
        ("count(/r/d) || '' || 1 + 1", "32"),
    ] {
        assert_eq!(one!(expr), text(expected), "{expr}");
        assert_eq!(
            one!(&format!("concat({})", expr.replace(" || ", ", "))),
            text(expected),
            "{expr}"
        );
    }
}

#[test]
fn string_concatenation_binds_between_comparison_and_range() {
    assert_eq!(one!("1 + 1 || 2 + 2"), text("24"));
    assert_eq!(one!("'a' || 'b' = 'ab'"), AtomicValue::from(true));
    assert_eq!(one!("'a' = 'a' || 'b'"), AtomicValue::from(false));
    assert_eq!(
        one!("'a' || 'b' eq 'ab' and 'c' || 'd' eq 'cd'"),
        AtomicValue::from(true)
    );
    assert_eq!(err!("1 to 2 || 3"), "XPTY0004");
    assert_eq!(one!("/r/a[1]/@id || 'x'"), text("1x"));
}

#[test]
fn string_concatenation_takes_one_item_per_operand() {
    for expr in [
        "(1, 2) || 'x'",
        "'x' || (1, 2)",
        "/r/d || 'x'",
        "'x' || /r/d",
        "'a' || 'b' || /r/a",
        "1 to 2 || 3",
    ] {
        assert_eq!(err!(expr), "XPTY0004", "{expr}");
        assert_eq!(
            err!(&format!("concat({})", expr.replace(" || ", ", "))),
            "XPTY0004",
            "{expr}"
        );
    }
}

#[test]
fn simple_map_evaluates_the_operand_once_per_item() {
    for (expr, expected) in [
        ("(1, 2) ! (. + 1)", vec![int(2), int(3)]),
        ("(1, 2) ! (. * 2) ! (. + 1)", vec![int(3), int(5)]),
        ("(1, 2, 3) ! position()", vec![int(1), int(2), int(3)]),
        ("(1, 2, 3) ! last()", vec![int(3), int(3), int(3)]),
        (
            "(1, 2) ! (10, 20) ! (. + 1)",
            vec![int(11), int(21), int(11), int(21)],
        ),
        (
            "(1, 2) ! ((10, 20) ! (. + 1))",
            vec![int(11), int(21), int(11), int(21)],
        ),
        (
            "(1, 2) ! ((10, 20) ! position())",
            vec![int(1), int(2), int(1), int(2)],
        ),
        ("(1, 2) ! ()", vec![]),
        ("() ! 1", vec![]),
        ("/r/zz ! string(.)", vec![]),
        ("(1, 2) ! (. || 'x')", vec![text("1x"), text("2x")]),
        (
            "/r/d ! string(.)",
            vec![text("10"), text("20"), text("abc")],
        ),
        (
            "/r/d ! (position() || '/' || last())",
            vec![text("1/3"), text("2/3"), text("3/3")],
        ),
        ("/r/a ! b ! string(.)", vec![text("y"), text("z")]),
        (
            "/r/a ! (b, @id) ! string()",
            vec![text("1"), text("y"), text("z"), text("2")],
        ),
        ("/r/a[2] ! (b ! position())", vec![int(1), int(2)]),
        ("/r/d[. = '20'] ! position()", vec![int(1)]),
        ("1 ! 2 ! .", vec![int(2)]),
        ("1 + 2 ! (. * 3)", vec![int(7)]),
        (
            "(: c :) (1, 2) (: c :) ! (: c :) (. + 1)",
            vec![int(2), int(3)],
        ),
    ] {
        assert_eq!(value!(expr), expected, "{expr}");
    }
}

#[test]
fn simple_map_neither_sorts_nor_removes_duplicates() {
    assert_eq!(
        value!("(/r/d[2], /r/d[1]) ! string(.)"),
        [text("20"), text("10")]
    );
    assert_eq!(
        value!("(/r/d[1], /r/d[1]) ! string(.)"),
        [text("10"), text("10")]
    );
    assert_eq!(one!("count(/r/a ! ..)"), int(2));
    assert_eq!(one!("count(/r/a/..)"), int(1));
    assert_eq!(
        value!("/r/a/b ! ../@id ! string(.)"),
        [text("2"), text("2")]
    );
    assert_eq!(value!("/r/a[2]/b ! string(..)"), [text("yz"), text("yz")]);
}

#[test]
fn simple_map_binds_tighter_than_the_operators_around_it() {
    assert_eq!(one!("- 2 ! (. + 1)"), int(-3));
    assert_eq!(one!("(- 2) ! (. + 1)"), int(-1));
    assert_eq!(one!("1 + 2 ! (. * 3) * 2"), int(13));
    assert_eq!(value!("/r/a ! b/string()"), [text("y"), text("z")]);
    assert_eq!(value!("/r/a ! b[2]/string()"), [text("z")]);
    assert!(boolean!("count(/r/a ! b) = 2"));
    assert!(boolean!("/r/a ! @id != '1'"));
    assert!(boolean!("1 != 2"));
    assert_eq!(
        value!("(1, 2) ! (. != 1)"),
        [AtomicValue::from(false), AtomicValue::from(true)]
    );
}

#[test]
fn simple_map_in_predicates_and_with_variables() {
    assert_eq!(one!("count(/r/a[b ! string(.) = 'z'])"), int(1));
    assert_eq!(one!("count(/r/a[b ! position() = 2])"), int(1));
    assert_eq!(one!("count(/r/a[(b ! position())[2] = 2])"), int(1));
    assert_eq!(
        value!("for $x in (1, 2) return ($x ! (. + $x))"),
        [int(2), int(4)]
    );
    assert_eq!(
        value!("let $n := /r/a[2] return $n ! b ! string(.)"),
        [text("y"), text("z")]
    );
    assert!(boolean!("some $x in /r/d satisfies $x ! number(.) = 20"));
}

#[test]
fn simple_map_errors() {
    for (expr, code) in [
        ("1 ! /", "XPTY0020"),
        ("'a' ! b", "XPTY0020"),
        ("(1, 2) ! ..", "XPTY0020"),
        ("(1, 2) ! xs:integer('x')", "FORG0001"),
        ("/r/d ! (. + 1)", "FORG0001"),
        ("(1, 0) ! (1 idiv .)", "FOAR0001"),
        ("(1, 2) ! ((1, 2) || 'x')", "XPTY0004"),
    ] {
        assert_eq!(err!(expr), code, "{expr}");
    }
}

#[test]
fn long_simple_map_chains_do_not_overflow_the_stack() {
    assert_eq!(one!(&format!("1{}", " ! .".repeat(30_000))), int(1));
    assert_eq!(
        one!(&format!("1{}", " ! (. + 1)".repeat(30_000))),
        int(30_001)
    );
}

#[test]
fn binary_operators_are_left_associative() {
    assert_eq!(one!("10 - 2 - 3"), int(5));
    assert_eq!(one!("8 div 2 div 2"), dec!("2"));
    assert_eq!(one!("100 idiv 3 idiv 2"), int(16));
    assert_eq!(one!("100 mod 7 mod 4"), int(2));
    // Left: (all except a) intersect a[1] is empty, right-associative would leave five nodes.
    assert_eq!(one!("count(/r/* except /r/a intersect /r/a[1])"), int(0));
}

#[test]
fn decimal_casts_beyond_the_significant_digits_fail() {
    let error = eval!(XML, "xs:decimal('12345678901234567890.1234567891')").unwrap_err();
    assert_eq!(error.code, "FOCA0006");
    assert_eq!(
        error.message,
        "`12345678901234567890.1234567891` has more significant digits than xs:decimal can hold"
    );
}

#[test]
fn long_flat_chains_do_not_overflow_the_stack() {
    const TERMS: usize = 30_000;

    assert_eq!(one!(&vec!["1"; TERMS].join("+")), int(30_000));
    assert_eq!(
        one!(&vec!["0"; TERMS].join(" or ")),
        AtomicValue::from(false)
    );
    assert_eq!(
        one!(&vec!["1"; TERMS].join(" and ")),
        AtomicValue::from(true)
    );
    assert_eq!(value!(&format!("/r{}", "/r".repeat(TERMS))), []);
    assert_eq!(
        one!(&format!("count(/r/a{})", " | /r/a".repeat(TERMS))),
        int(2)
    );
}

/// Untyped node values against each other and in sequences.
mod untyped {
    use super::*;

    const XML: &str = "<r><n>10</n><m>9</m><d>abc</d><d>x</d></r>";

    #[test]
    fn untyped_against_untyped_compares_as_string() {
        // "10" < "9" as strings, but 10 > 9 as numbers.
        assert_eq!(one!("/r/n < /r/m"), AtomicValue::from(true));
        assert_eq!(one!("/r/n lt /r/m"), AtomicValue::from(true));
        assert_eq!(one!("/r/n < 9"), AtomicValue::from(false));
        assert_eq!(one!("/r/m < xs:double('10')"), AtomicValue::from(true));
    }

    #[test]
    fn effective_boolean_value_of_mixed_sequences() {
        assert!(boolean!("boolean((/r/n, 1))"));
        assert_eq!(err!("boolean((1, /r/n))"), "FORG0006");
        assert!(boolean!("boolean('false')"));
        assert!(!boolean!("boolean(xs:double('NaN'))"));
        assert!(!boolean!("boolean(0.0)"));
    }

    #[test]
    fn path_results_are_in_document_order_without_duplicates() {
        assert_eq!(
            one!("string-join(/r/d[2] | /r/n | /r/d[2] | /r/n, ',')"),
            AtomicValue::from("10,x".to_owned())
        );
        assert_eq!(
            one!("count((/r/d[2], /r/d[1])/preceding-sibling::*)"),
            AtomicValue::from(3)
        );
        assert_eq!(
            one!("string-join((/r/d[2], /r/n)/following-sibling::*, ',')"),
            AtomicValue::from("9,abc,x".to_owned())
        );
    }
}

#[test]
fn program_can_be_evaluated_repeatedly_on_different_documents() -> Result<(), Box<dyn Error>> {
    let program = Program::compile(&Expr::parse("count(/r/*)")?, &factur_x_context())?;
    for (xml, expected) in [("<r/>", 0), ("<r><a/><b/></r>", 2), ("<r><a/></r>", 1)] {
        let doc = Document::parse(xml)?;
        let result = program.evaluate(&DynamicContext::new(RoxNode::root(&doc)))?;
        assert_eq!(result.atomize(), [AtomicValue::from(expected)]);
    }

    Ok(())
}

#[test]
fn doubled_quotes_collapse_to_one_quote() {
    assert_eq!(one!("'it''s'"), AtomicValue::from("it's".to_owned()));
    assert_eq!(one!(r#""a""b""#), AtomicValue::from(r#"a"b"#.to_owned()));
    assert_eq!(one!("''''"), AtomicValue::from("'".to_owned()));
}

#[test]
fn root_needs_a_node_context_item() {
    assert_eq!(err!("(1)[/]"), "XPTY0020");
    assert_eq!(one!("count((/r)[/])"), int(1));
}

#[test]
fn arithmetic_edge_cases() {
    assert_eq!(one!("(-9223372036854775807 - 1) mod -1"), int(0));
    assert_eq!(one!("1 div +(-0e0)"), AtomicValue::from(f64::NEG_INFINITY));
    assert_eq!(one!("1 div -(0e0)"), AtomicValue::from(f64::NEG_INFINITY));
}

#[test]
fn casts_report_precision_and_range() {
    assert_eq!(
        err!("xs:decimal('0.00000000000000000000000000001')"),
        "FOCA0006"
    );
    assert_eq!(
        one!("xs:decimal('0.0000000000000000000000000001')"),
        dec!("0.0000000000000000000000000001")
    );
    assert_eq!(
        err!("xs:decimal('79228162514264337593543950336')"),
        "FOAR0002"
    );
    assert_eq!(
        one!("xs:integer('9223372036854775808')"),
        big("9223372036854775808")
    );
    assert_eq!(one!("xs:integer('9223372036854775807')"), int(i64::MAX));
}

#[test]
fn integers_have_up_to_10000_digits() {
    let max = "9".repeat(Integer::MAX_DIGITS);
    let beyond = "9".repeat(Integer::MAX_DIGITS + 1);
    let below = format!("1{}", "0".repeat(Integer::MAX_DIGITS - 2));

    assert_eq!(one!(&format!("{max} + 0")), big(&max));
    assert_eq!(one!(&format!("-{max} - 0")), big(&format!("-{max}")));
    assert_eq!(one!(&format!("{max} * 1")), big(&max));
    assert_eq!(
        one!(&format!("{below} * 9")),
        big(&format!("9{}", "0".repeat(Integer::MAX_DIGITS - 2)))
    );
    assert_eq!(one!(&format!("xs:integer('{max}')")), big(&max));
    assert_eq!(
        one!(&format!("{max} idiv 3")),
        big(&"3".repeat(Integer::MAX_DIGITS))
    );
    // 10^10000 - 1 mod 7
    assert_eq!(one!(&format!("{max} mod 7")), int(3));
    assert_eq!(err!(&format!("{max} + 1")), "FOAR0002");
    assert_eq!(err!(&format!("-{max} - 1")), "FOAR0002");
    assert_eq!(err!(&format!("{max} * 10")), "FOAR0002");
    assert_eq!(err!(&format!("{max} * {max}")), "FOAR0002");
    assert_eq!(err!(&format!("sum(({max}, 1))")), "FOAR0002");
    assert_eq!(err!(&format!("sum((1, {max}, 1, -1))")), "FOAR0002");
    assert_eq!(err!(&format!("xs:integer('{beyond}')")), "FOCA0003");
    assert_eq!(
        err!(&format!("xs:integer(concat(xs:string({max}), '0'))")),
        "FOCA0003"
    );
}

#[test]
fn integers_and_decimals_are_compared_exactly() {
    assert_eq!(
        one!("123456789012345678901234567890 > 12345678901234567890.5"),
        AtomicValue::from(true)
    );
    assert_eq!(
        one!("9223372036854775807 < 9223372036854775807.5"),
        AtomicValue::from(true)
    );
    assert_eq!(
        one!("9223372036854775808 = 9223372036854775808.0"),
        AtomicValue::from(true)
    );
    assert_eq!(
        one!("79228162514264337593543950335 = xs:decimal('79228162514264337593543950335')"),
        AtomicValue::from(true)
    );
    assert_eq!(
        one!("100000000000000000000000000000000 > xs:decimal('79228162514264337593543950335')"),
        AtomicValue::from(true)
    );
}

#[test]
fn integers_beyond_a_decimal_calculate_with_integers_only() {
    assert_eq!(
        one!("100000000000000000000000000000000 + 1"),
        big("100000000000000000000000000000001")
    );
    assert_eq!(err!("100000000000000000000000000000000 div 3"), "FOAR0002");
    assert_eq!(err!("100000000000000000000000000000000 + 1.5"), "FOAR0002");
    assert_eq!(
        one!("100000000000000000000000000000000 + 1.5e0"),
        AtomicValue::from(1e32)
    );
    assert_eq!(
        one!("xs:double(100000000000000000000000000000000)"),
        AtomicValue::from(1e32)
    );
    assert_eq!(
        err!("xs:decimal(100000000000000000000000000000000)"),
        "FOCA0001"
    );
}

#[test]
fn axes_from_attributes_and_nested_nodes() {
    assert_eq!(names("/r/a[2]/@id/preceding::*"), ["a"]);
    assert_eq!(
        names("/r/a[2]/@id/following::*"),
        ["b", "b", "c", "d", "d", "d"]
    );
    assert_eq!(names("/r/a[2]/@id/following::node()[1]"), ["b"]);
    assert_eq!(
        names("/r/a[2]/b[2]/preceding::node()"),
        ["a", "#text", "b", "#text"]
    );
    assert_eq!(names("/r/d[3]/following::node()"), Vec::<String>::new());
    assert_eq!(names("/r/a[1]/text()/following::b"), ["b", "b"]);
}

/// Local names of the resulting nodes, `#text` for text nodes, `@name` for attributes.
fn names(expr: &str) -> Vec<String> {
    let doc = Document::parse(XML).unwrap();
    let ctx = factur_x_context().namespace("p", "urn:p");
    let program = Program::compile(&Expr::parse(expr).unwrap(), &ctx).unwrap();

    let result = program
        .evaluate(&DynamicContext::new(RoxNode::root(&doc)))
        .unwrap();
    result
        .nodes()
        .map(|node| match node.kind() {
            NodeKind::Text => "#text".to_owned(),
            NodeKind::Document => "/".to_owned(),
            NodeKind::Attribute => format!("@{}", node.name().unwrap().local),
            NodeKind::Element => node.name().unwrap().local.to_owned(),
        })
        .collect()
}

fn int(i: i64) -> AtomicValue {
    AtomicValue::from(i)
}

/// An `xs:integer` of any size from its digits.
fn big(digits: &str) -> AtomicValue {
    AtomicValue::from(digits.parse::<Integer>().expect("valid digits"))
}

/// `expr` against [`ATTRIBUTES`] with `$v` bound to `values`, or left unbound.
fn attributes(expr: &str, values: Option<&[AtomicValue]>) -> Result<Vec<AtomicValue>, EvalError> {
    eval_with!(ATTRIBUTES, expr, ctx => match values {
        Some(values) => ctx.variable(
            QName::local("v"),
            values.iter().cloned().map(Item::Atomic).collect(),
        ),
        None => ctx,
    })
}

fn text(value: &str) -> AtomicValue {
    AtomicValue::from(value.to_owned())
}

/// The single value of `expr` against [`ATTRIBUTES`].
fn first_value(expr: &str, values: Option<&[AtomicValue]>) -> Result<AtomicValue, Box<dyn Error>> {
    Ok(attributes(expr, values)?.remove(0))
}

/// The error code of `expr` against [`ATTRIBUTES`].
fn error_code(expr: &str, values: Option<&[AtomicValue]>) -> Result<&'static str, Box<dyn Error>> {
    Ok(attributes(expr, values)
        .err()
        .ok_or("the expression is accepted")?
        .code)
}

/// The number of nodes `path` selects in [`NAMES`].
fn count_in_names(path: &str) -> Result<AtomicValue, Box<dyn Error>> {
    Ok(eval!(NAMES, &format!("count({path})"))?.remove(0))
}
