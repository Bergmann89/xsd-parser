//! The query evaluator of the `stream` module on roxmltree, against a reference that evaluates
//! every query with the plain evaluator on the full tree.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::error::Error;

use roxmltree::{Document, NodeId as RoxId};
use xsd_parser_xpath::stream::{
    evaluate_rox, Content, Hold, Need, NodeOf, NodeStore, NodeType, Outcome as Detailed, Pattern,
    PinScope, Query, QueryExpression, QueryId, QueryPlan, QuerySink, RoxStore,
};
use xsd_parser_xpath::{
    AtomicValue, CompileError, DynamicContext, EvalError, Expr, FunctionDefinition,
    FunctionLibrary, FunctionResolver, FunctionSignatures, NodeKind, Program, QName, RoxNode,
    Sequence, StaticContext, XNode,
};

use crate::utils;

const NS: &str = "urn:test:h";

const TICKING: &str = "//b[h:tick() = true()]";

const XML: &str = r#"<r y="1"><a n="1"><b x="1" keep="yes">10</b><b x="2">20</b></a><a n="x"><b keep="yes">30</b><c/></a><e><b>40</b></e></r>"#;

const SPECS: &[Spec] = &[
    // a group of two rules: the second excludes the context of the first
    Spec::new(
        Some("//b[@keep = 'yes']"),
        &[],
        &[],
        &["string(.)", "count(../b)"],
    ),
    Spec::new(
        Some("//b"),
        &["//b[@keep = 'yes']"],
        &[],
        &["xs:integer(.) * 2"],
    ),
    // a decision that waits for the parent
    Spec::new(Some("//b"), &["//b[../@n = '1']"], &[], &["name(..)"]),
    // an excluding predicate that fails does not exclude
    Spec::new(
        Some("//a"),
        &["//a[xs:integer(@n) > 0]"],
        &[],
        &["string(@n)"],
    ),
    // a context predicate that fails does not match
    Spec::new(Some("//a[xs:integer(@n) > 0]"), &[], &[], &["count(b)"]),
    // eager lets: the first let error is the outcome of every expression
    Spec::new(
        Some("//a"),
        &[],
        &[("n", "xs:integer(@n)"), ("m", "$n + 1")],
        &["$m", "1"],
    ),
    // lets over an attribute, a node sequence and an aggregate
    Spec::new(
        Some("//a"),
        &[],
        &[],
        &[
            "let $v := @n return $v > 1",
            "let $s := b return count($s)",
            "let $c := count(b) return $c > 1",
            "let $c := count(b) return let $c := 0 return $c",
        ],
    ),
    // document-wide expressions without context: one evaluation, reported per context
    Spec::new(Some("//b"), &[], &[], &["count(//b) > 3", "sum(//b)"]),
    // the document node as context, with a relative path an accumulator reads from it
    Spec::new(None, &[], &[], &["string(/)", "count(//a)", "count(r/a)"]),
    // string concatenation of paths, an empty operand and an operand with several items
    Spec::new(
        Some("//a"),
        &[],
        &[],
        &[
            "@n || '-' || b[1]",
            "name(..) || ':' || @missing || string(c)",
            "b || '!'",
        ],
    ),
];

const DECIDED_AT_END_XML: &str = "<r><a/><b/><b/><a/></r>";

// a candidate decided at the document end whose expression fans out
const DECIDED_AT_END_SPECS: &[Spec] = &[
    Spec::new(Some("//a[count(//b) > 0]"), &[], &[], &["count(//b)"]),
    Spec::new(Some("//a"), &["//a[count(//b) > 5]"], &[], &["count(//b)"]),
];

const ACCUMULATED_XML: &str = r#"<r><l t="a"><v>1</v><v>2</v><c>B</c></l><l t="b"><v>x</v><c>S</c><d/><d/><d/></l><l t="a"><v>3.5</v><k>19</k><k>19.00</k></l><s><l t="a"><v>4</v></l></s><rate>19</rate></r>"#;

const MAP_XML: &str = r#"<r id="0"><a x="1" n="2"><b x="1"><c>1</c><c>2</c></b><b x="2"/></a><a x="3"><b><c>3</c></b></a><e><b x="9"/></e></r>"#;

// simple maps of paths, atomic items, the inner focus, upward steps and errors
const MAP_SPECS: &[Spec] = &[
    Spec::new(
        Some("/r"),
        &[],
        &[],
        &[
            "//a ! @x",
            "a ! b ! c",
            "a ! (b, @x)",
            "a ! (@x, b) ! name(.)",
            "a ! position()",
            "a ! last()",
            "a ! ../@id",
            "a/b ! ../@x",
            "a ! (., ..) ! name()",
            "a ! (b ! (c ! string(.)))",
            "string-join(a[b ! @x = 1]/@n, ',')",
            "string-join(a[b ! c = 3]/@x, ',')",
            "count(a ! b)",
            "count(a ! b ! c)",
            "count(a[b ! @x = 1])",
            "exists(a[b ! c = 3])",
            "count(a[count(b ! c) > 1]/b)",
            "count(for $i in a return $i ! b)",
            "sum(for $i in a return $i ! xs:integer(@x))",
            "every $i in a satisfies $i ! @x > 0",
            "count(a/b ! ../@x)",
            "sum(a ! xs:integer(@x))",
            "string-join(a ! b ! string(@x), ',')",
            "for $i in a return $i ! b ! @x",
            "some $i in a satisfies $i ! b ! c = 3",
            "(1, 2) ! (. + 1)",
            "(1, 2, 3) ! position()",
            "() ! 1",
            "a ! ()",
            "a ! xs:integer(@n) ! (. + 1)",
            "a ! (xs:integer(@x) idiv 0)",
            "(1, 2) ! xs:integer('x')",
            "'s' ! b",
            "1 ! ..",
        ],
    ),
    Spec::new(
        Some("//a"),
        &[],
        &[],
        &[
            "b ! @x",
            "b ! position()",
            "b ! last()",
            "../b ! @x",
            ". ! b ! c",
            "count(b ! c)",
            "count(b) + count(b ! c)",
            "string-join(b ! string(@x), ',')",
        ],
    ),
    Spec::new(Some("//b"), &[], &[], &["(., ..) ! name()", ".. ! @x"]),
    Spec::new(
        None,
        &[],
        &[],
        &["//a ! @x", "count(//a ! b ! c)", "/r ! a ! @n"],
    ),
];

const NESTED_XML: &str = "<r><i><a>1</a><i><a>2</a></i><a>3</a></i></r>";

// tests whose accumulators the plan folds while the document streams by
const ACCUMULATED: &[(Spec, &str)] = &[
    (
        Spec::new(Some("/r"), &[], &[], &["count(l) = 3"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("/r"), &[], &[], &["count(//l) = 4"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("/r"), &[], &[], &["count(l/v) = 4"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("/r"), &[], &[], &["count(l/@t) = 3"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("/r"), &[], &[], &["exists(s/l/v)"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("/r"), &[], &[], &["empty(l/e)"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("/r"), &[], &[], &["not(l/d)"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("/r"), &[], &[], &["boolean(//d)"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("/r"), &[], &[], &["l/c and not(//q)"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("//v"), &[], &[], &["count(../v) = 2"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("//i"), &[], &[], &["count(.//a) = 3"]),
        NESTED_XML,
    ),
    // a simple map is kept as a rest program, an aggregate beside it streams
    (
        Spec::new(Some("/r"), &[], &[], &["count(l) + count(l ! v) = 7"]),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(
            Some("/r"),
            &[],
            &[],
            &["count(l) || '-' || count(//l) || '-' || sum(l/v[. = 4]) = '3-4-0'"],
        ),
        ACCUMULATED_XML,
    ),
    (
        Spec::new(Some("/r"), &[], &[], &["count(../../x) = 0"]),
        ACCUMULATED_XML,
    ),
];

type Outcome = Result<Vec<AtomicValue>, &'static str>;

type Row = (usize, usize, RoxId, Outcome);

type Compiler<'c> = dyn Fn(&Spec) -> Result<Compiled, Box<dyn Error>> + 'c;

#[test]
fn queries_equal_the_reference_with_and_without_accumulators() -> Result<(), Box<dyn Error>> {
    for (xml, specs) in [(XML, SPECS), (DECIDED_AT_END_XML, DECIDED_AT_END_SPECS)] {
        let doc = Document::parse(xml)?;
        let expected = reference(specs, &doc)?;

        for accumulators in [false, true] {
            let mut store = TestStore::new(&doc);
            let rows = run(&plan(specs, accumulators)?, &doc, &mut store, None);

            assert_eq!(rows.rows, expected, "accumulators: {accumulators}");
        }
    }

    Ok(())
}

#[test]
fn accumulated_tests_equal_the_reference() -> Result<(), Box<dyn Error>> {
    for (spec, xml) in ACCUMULATED {
        let doc = Document::parse(xml)?;
        let specs = [*spec];
        let expected = reference(&specs, &doc)?;

        for accumulators in [false, true] {
            let plan = plan(&specs, accumulators)?;
            let mut store = TestStore::new(&doc);
            let rows = run(&plan, &doc, &mut store, None);

            assert_eq!(
                plan.is_streamed(QueryId(0), 0),
                Some(accumulators),
                "{:?}, accumulators: {accumulators}",
                spec.expressions
            );
            assert!(!rows.rows.is_empty(), "{:?}", spec.expressions);
            assert_eq!(
                rows.rows, expected,
                "{:?}, accumulators: {accumulators}",
                spec.expressions
            );
        }
    }

    Ok(())
}

#[test]
fn simple_map_queries_equal_the_reference_with_and_without_accumulators(
) -> Result<(), Box<dyn Error>> {
    let doc = Document::parse(MAP_XML)?;
    let expected = reference(MAP_SPECS, &doc)?;

    assert!(expected.iter().any(|row| row.3 == Err("FOAR0001")));
    assert!(expected.iter().any(|row| row.3 == Err("FORG0001")));
    assert!(expected.iter().any(|row| row.3 == Err("XPTY0020")));
    assert!(expected.iter().filter(|row| row.3.is_ok()).count() > 40);
    for accumulators in [false, true] {
        let mut store = TestStore::new(&doc);
        let rows = run(&plan(MAP_SPECS, accumulators)?, &doc, &mut store, None);

        assert_eq!(rows.rows, expected, "accumulators: {accumulators}");
        assert!(store.balanced());
    }

    Ok(())
}

#[test]
fn a_simple_map_is_kept_as_a_rest_program() -> Result<(), Box<dyn Error>> {
    let specs = [Spec::new(
        Some("/r"),
        &[],
        &[],
        &["count(l ! v)", "count(l/v)", "count(l) + count(l ! v)"],
    )];

    assert_eq!(plan(&specs, true)?.is_streamed(QueryId(0), 0), Some(false));
    assert_eq!(plan(&specs, true)?.is_streamed(QueryId(0), 1), Some(true));
    assert_eq!(plan(&specs, true)?.is_streamed(QueryId(0), 2), Some(true));

    Ok(())
}

#[test]
fn a_function_body_may_map() -> Result<(), Box<dyn Error>> {
    const VARIABLES: Variables = Variables {
        values: &[],
        functions: map_functions,
    };
    const SPECS: &[Spec] = &[Spec::new(
        Some("//a"),
        &[],
        &[],
        &[
            "h:texts(v)",
            "h:texts(@n)",
            "h:texts(.//v)",
            "sum(h:plus(v/xs:integer(.)))",
            "h:texts(a)",
        ],
    )];
    let doc = Document::parse(r#"<r><a n="1"><v>3</v><a n="2"><v>4</v><a/></a></a></r>"#)?;
    let expected = VARIABLES.reference(SPECS, &doc)?;

    assert_eq!(expected.len(), 3 * 5);
    assert!(expected
        .iter()
        .any(|row| row.3 == Ok(vec![AtomicValue::from("3".to_owned())])));
    for accumulators in [false, true] {
        let mut store = TestStore::new(&doc);
        let plan = VARIABLES.plan(SPECS, accumulators)?;

        assert_eq!(
            run(&plan, &doc, &mut store, None).rows,
            expected,
            "accumulators: {accumulators}"
        );
    }

    Ok(())
}

#[test]
fn a_detail_equals_its_standalone_evaluation() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse(r#"<r><a n="1" x="1" y="p"><c/><c/></a><a n="2" x="2"/></r>"#)?;
    let spec = Spec::new(Some("//a"), &[], &[("l", "@n")], &["@x = 1"]);
    let detailed = WithDetails::new(spec, &["string(@y)", "$l + 1", "count(c)"])?;
    let mut expected = Vec::new();
    for node in RoxNode::root(&doc)
        .descendants()
        .filter(|node| node.node().tag_name().name() == "a")
    {
        for (index, outcome) in detailed.standalone(node).into_iter().enumerate() {
            expected.push((node.node().id(), Some(index), outcome));
        }
    }
    expected.sort_by_key(|row| (row.0.get_usize(), row.1));

    for accumulators in [false, true] {
        let mut sink = ask(&detailed.plan(accumulators), &doc, 3, None);
        sink.rows.retain(|row| row.1.is_some());
        sink.rows.sort_by_key(|row| (row.0.get_usize(), row.1));

        assert_eq!(sink.rows, expected, "accumulators: {accumulators}");
        assert_eq!(sink.unknown, [true, true], "accumulators: {accumulators}");
    }

    Ok(())
}

#[test]
fn a_failed_let_fails_owner_and_details() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse(r#"<r><a n="1"/><a n="2"/></r>"#)?;
    let spec = Spec::new(Some("//a"), &[], &[("l", "xs:integer('x')")], &["1"]);
    let detailed = WithDetails::new(spec, &["string(@n)", "$l"])?;

    for accumulators in [false, true] {
        let sink = ask(&detailed.plan(accumulators), &doc, 2, None);
        let outcomes: Vec<Outcome> = sink.rows.into_iter().map(|row| row.2).collect();

        assert_eq!(
            outcomes,
            vec![Err("FORG0001"); 6],
            "accumulators: {accumulators}"
        );
    }

    Ok(())
}

#[test]
fn an_unasked_detail_is_never_evaluated() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse("<r><a/><a/></r>")?;
    let detailed = WithDetails::new(Spec::new(Some("//a"), &[], &[], &["true()"]), &["h:tick()"])?;

    for accumulators in [false, true] {
        let plan = detailed.plan(accumulators);
        let ticks = Ticks::default();
        let none = ask(&plan, &doc, 0, Some(&ticks));

        assert_eq!(none.rows.len(), 2, "accumulators: {accumulators}");
        assert_eq!(ticks.0.get(), 0, "accumulators: {accumulators}");

        let once = ask(&plan, &doc, 1, Some(&ticks));

        assert_eq!(once.rows.len(), 4, "accumulators: {accumulators}");
        assert_eq!(ticks.0.get(), 2, "accumulators: {accumulators}");
    }

    Ok(())
}

#[test]
fn every_pin_is_released() -> Result<(), Box<dyn Error>> {
    for (xml, specs) in [(XML, SPECS), (DECIDED_AT_END_XML, DECIDED_AT_END_SPECS)] {
        let doc = Document::parse(xml)?;
        for accumulators in [false, true] {
            let mut store = TestStore::new(&doc);
            run(&plan(specs, accumulators)?, &doc, &mut store, None);

            assert!(!store.pins.is_empty(), "nothing was pinned");
            assert!(store.balanced(), "pins left: {:?}", store.pins);
        }
    }

    Ok(())
}

#[test]
fn a_dropped_subtree_is_not_walked() -> Result<(), Box<dyn Error>> {
    // `z` is dropped; a walk that entered it would show its `a` to the evaluator as `/r/a`
    let doc = Document::parse("<r><z><a><b/></a></z><a><b/><b/></a></r>")?;
    let specs = &[Spec::new(Some("/r/a"), &[], &[], &["count(b)"])];
    let expected = reference(specs, &doc)?;

    for accumulators in [false, true] {
        let mut store = TestStore::new(&doc);
        let rows = run(&plan(specs, accumulators)?, &doc, &mut store, None);

        assert_eq!(rows.rows, expected, "accumulators: {accumulators}");
        assert_eq!(rows.candidates.len(), 1, "accumulators: {accumulators}");
    }

    Ok(())
}

#[test]
fn a_boolean_key_reads_the_entry_of_its_lookup_value() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse(concat!(
        "<r><w>true</w><w>false</w>",
        "<l><f>true</f><v>1</v></l><l><f>false</f><v>10</v></l><l><f>true</f><v>100</v></l></r>",
    ))?;
    let specs = &[Spec::new(
        Some("/r"),
        &[],
        &[],
        &[
            "some $w in w[. = 'true'] satisfies sum(l[xs:boolean(f) = $w]/xs:integer(v)) = 101",
            "some $w in w[. = 'false'] satisfies sum(l[xs:boolean(f) = $w]/xs:integer(v)) = 10",
        ],
    )];
    let plan = plan(specs, true)?;
    let mut store = TestStore::new(&doc);
    let rows = run(&plan, &doc, &mut store, None);
    let found: Vec<_> = rows.rows.iter().map(|row| row.3.clone()).collect();

    assert_eq!(plan.is_streamed(QueryId(0), 0), Some(true));
    assert_eq!(plan.is_streamed(QueryId(0), 1), Some(true));
    assert_eq!(
        found,
        [
            Ok(vec![AtomicValue::from(true)]),
            Ok(vec![AtomicValue::from(true)])
        ]
    );
    assert_eq!(rows.rows, reference(specs, &doc)?);

    Ok(())
}

#[test]
fn an_exact_key_reads_the_entry_of_its_lookup_value() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse(concat!(
        "<r><l><k>100000000000000000000000000000000</k><d>7.50</d><v>1</v></l>",
        "<l><k>7</k><d>7</d><v>10</v></l><l><k>100000000000000000000000000000000</k><d>0.5</d><v>100</v></l></r>",
    ))?;
    let specs = &[Spec::new(
        Some("/r"),
        &[],
        &[],
        &[
            "some $w in 100000000000000000000000000000000 satisfies sum(l[xs:integer(k) = $w]/xs:integer(v)) = 101",
            "some $w in 7.0 satisfies sum(l[xs:integer(k) = $w]/xs:integer(v)) = 10",
            "some $w in 7 satisfies sum(l[xs:decimal(d) = $w]/xs:integer(v)) = 10",
            "some $w in 7.5 satisfies sum(l[xs:decimal(d) = $w]/xs:integer(v)) = 1",
            "some $w in 8 satisfies sum(l[xs:integer(k) = $w]/xs:integer(v)) = 0",
        ],
    )];
    let plan = plan(specs, true)?;
    let mut store = TestStore::new(&doc);
    let rows = run(&plan, &doc, &mut store, None);
    let found: Vec<_> = rows.rows.iter().map(|row| row.3.clone()).collect();

    for expression in 0..5 {
        assert_eq!(plan.is_streamed(QueryId(0), expression), Some(true));
    }
    assert_eq!(found, vec![Ok(vec![AtomicValue::from(true)]); 5]);
    assert_eq!(rows.rows, reference(specs, &doc)?);

    Ok(())
}

#[test]
fn a_losing_candidate_releases_its_pin_at_its_own_decision() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse(r#"<r y="1"><b x="1"/></r>"#)?;
    let plan = plan(
        &[
            Spec::new(Some("//b[@x = '1']"), &[], &[], &["string(@x)"]),
            Spec::new(Some("//b[../@y = '1']"), &["//b[@x = '1']"], &[], &["1"]),
            Spec::new(
                Some("//b"),
                &["//b[@x = '1']", "//b[../@y = '1']"],
                &[],
                &["2"],
            ),
        ],
        false,
    )?;
    let root = RoxNode::root(&doc);
    let r = root.children().next().ok_or("no r")?;
    let b = r.children().next().ok_or("no b")?;
    let mut store = TestStore::new(&doc);
    let mut sink = Rows::default();
    let mut evaluator = plan.evaluator();

    assert_ne!(evaluator.open(&QName::local("r")), Need::Drop);
    evaluator.start(r, &mut store, &mut sink, None);
    assert_ne!(evaluator.open(&QName::local("b")), Need::Drop);
    evaluator.start(b, &mut store, &mut sink, None);
    assert_eq!(store.pinned_now(b), 1, "the pending decision pins b");
    evaluator.end(b, &mut store, &mut sink, None);
    // the first rule wins at b's end, the others lose there without waiting for r
    assert_eq!(store.pinned_now(b), 0);
    evaluator.end(r, &mut store, &mut sink, None);
    evaluator.finish(root, &mut store, &mut sink, None);

    assert_eq!(
        sink.rows,
        [(
            0,
            0,
            b.node().id(),
            Ok(vec![AtomicValue::from("1".to_owned())])
        )]
    );
    assert!(store.balanced());

    Ok(())
}

#[test]
fn a_store_that_loses_the_context_node_yields_xpdy0002() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse("<r><lost a='1'/><kept a='2'/></r>")?;
    let plan = plan(&[Spec::new(Some("//*"), &[], &[], &["string(@a)"])], false)?;
    let mut store = TestStore::losing(&doc, "lost");
    let rows = run(&plan, &doc, &mut store, None);
    let outcomes: Vec<_> = rows.rows.into_iter().map(|row| row.3).collect();

    assert_eq!(
        outcomes,
        [
            Ok(vec![AtomicValue::from(String::new())]),
            Err("XPDY0002"),
            Ok(vec![AtomicValue::from("2".to_owned())]),
        ]
    );

    Ok(())
}

#[test]
fn candidates_follow_the_cost_guards() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse("<r><b x='1'/><b/><c/></r>")?;
    let plan = plan(
        &[
            Spec::new(Some("//b"), &[], &[], &["1"]),
            // excluded by a pattern without predicates: never a candidate
            Spec::new(Some("//b[@x]"), &["//b"], &[], &["2"]),
            // one pattern, three users: evaluated once per element
            Spec::new(Some(TICKING), &[], &[], &["3"]),
            Spec::new(Some("//b"), &[TICKING], &[], &["4"]),
            Spec::new(Some("//b | //c"), &[TICKING], &[], &["5"]),
            // the document node: one candidate, in `finish`
            Spec::new(None, &[], &[], &["6"]),
        ],
        false,
    )?;
    let ticks = Ticks::default();
    let mut store = TestStore::new(&doc);
    let rows = run(&plan, &doc, &mut store, Some(&ticks));
    let results: Vec<(usize, RoxId)> = rows.rows.iter().map(|row| (row.0, row.2)).collect();

    assert_eq!(ticks.0.get(), 2);
    assert_eq!(
        rows_per_query(&rows.candidates),
        BTreeMap::from([(0, 2), (2, 2), (3, 2), (4, 3), (5, 1)])
    );
    assert_eq!(
        rows_per_query(&results),
        BTreeMap::from([(0, 2), (2, 2), (4, 1), (5, 1)])
    );
    assert!(rows.candidates.contains(&(5, doc.root().id())));

    Ok(())
}

#[test]
fn open_answers_what_the_queries_need() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse("<r><x><y/></x><skip/><l/></r>")?;
    let root = RoxNode::root(&doc);
    let r = root.children().next().ok_or("no r")?;
    let x = r.children().next().ok_or("no x")?;
    let skip = r.children().nth(1).ok_or("no skip")?;
    let mut store = TestStore::new(&doc);
    let mut sink = Rows::default();

    // `string(/)` needs every text: the need of the document node is folded into the root
    // element, and an element inside a subtree kept as a whole is kept as a whole
    let whole = plan(&[Spec::new(None, &[], &[], &["string(/)"])], false)?;
    let mut evaluator = whole.evaluator();
    let all = Need::Keep {
        content: Content::Subtree,
        hold: Some(Hold::DocumentEnd),
    };
    assert_eq!(evaluator.open(&QName::local("r")), all);
    evaluator.start(r, &mut store, &mut sink, None);
    assert_eq!(evaluator.open(&QName::local("x")), all);
    evaluator.start(x, &mut store, &mut sink, None);
    assert_eq!(evaluator.open(&QName::local("y")), all);

    // nothing runs below `skip`: dropped; the context `l` is kept until its own end
    let rooted = plan(&[Spec::new(Some("/r/l"), &[], &[], &["1"])], false)?;
    let mut evaluator = rooted.evaluator::<RoxNode<'_, '_>, RoxId>();
    assert_ne!(evaluator.open(&QName::local("r")), Need::Drop);
    evaluator.start(r, &mut store, &mut sink, None);
    assert_eq!(evaluator.open(&QName::local("skip")), Need::Drop);
    let own = Need::Keep {
        content: Content::Element,
        hold: Some(Hold::Up(0)),
    };
    assert_eq!(evaluator.open(&QName::local("l")), own);

    // projection keeps `l` to the end; accumulators count it while it passes and keep nothing
    // of it, but `skip` is not dropped: an `l` could be below it
    for (accumulators, hold) in [(false, Some(Hold::DocumentEnd)), (true, None)] {
        let count = plan(&[Spec::new(None, &[], &[], &["count(//l)"])], accumulators)?;
        let mut evaluator = count.evaluator::<RoxNode<'_, '_>, RoxId>();
        assert_ne!(evaluator.open(&QName::local("r")), Need::Drop);
        evaluator.start(r, &mut store, &mut sink, None);
        assert_ne!(evaluator.open(&QName::local("skip")), Need::Drop);
        evaluator.start(skip, &mut store, &mut sink, None);
        evaluator.end(skip, &mut store, &mut sink, None);
        assert_eq!(
            evaluator.open(&QName::local("l")),
            Need::Keep {
                content: Content::Element,
                hold
            }
        );
    }

    Ok(())
}

#[test]
fn string_concatenation_needs_what_concat_needs() -> Result<(), Box<dyn Error>> {
    let concatenated = open_all(&[Spec::new(Some("/r"), &[], &[], &["a/b || d"])])?;
    let called = open_all(&[Spec::new(Some("/r"), &[], &[], &["concat(a/b, d)"])])?;

    assert_eq!(concatenated, called);
    assert_eq!(concatenated[3], Need::Drop, "{concatenated:?}");
    assert_ne!(concatenated[2], Need::Drop, "{concatenated:?}");
    assert_ne!(concatenated[4], Need::Drop, "{concatenated:?}");

    Ok(())
}

#[test]
fn a_simple_map_keeps_the_nodes_of_every_operand() -> Result<(), Box<dyn Error>> {
    const fn at_root(expression: &'static [&'static str]) -> Spec {
        Spec::new(Some("/r"), &[], &[], expression)
    }

    const CASES: &[(Spec, Spec)] = &[
        (at_root(&["string(a ! b)"]), at_root(&["string(a/b)"])),
        (at_root(&["a ! b = 'x'"]), at_root(&["a/b = 'x'"])),
        (
            at_root(&["count(a ! b ! ../c)"]),
            at_root(&["count(a/b/../c)"]),
        ),
        (at_root(&["a ! (b, c) = 'x'"]), at_root(&["a/(b, c) = 'x'"])),
        (
            at_root(&["a ! position() = 1"]),
            at_root(&["a/position() = 1"]),
        ),
        (at_root(&["d ! (a/b) = 'x'"]), at_root(&["d/(a/b) = 'x'"])),
    ];

    for (mapped, walked) in CASES {
        assert_eq!(
            open_all(&[*mapped])?,
            open_all(&[*walked])?,
            "{:?}",
            mapped.expressions
        );
    }

    let kept = open_all(&[at_root(&["a ! b = 'x'"])])?;

    assert_ne!(kept[2], Need::Drop, "{kept:?}");
    assert_eq!(kept[3], Need::Drop, "{kept:?}");
    assert_eq!(kept[4], Need::Drop, "{kept:?}");

    Ok(())
}

#[test]
fn a_leaf_guard_keeps_own_text_and_the_first_child_as_a_shell() -> Result<(), Box<dyn Error>> {
    let guard = Spec::new(
        Some("/r/*[not(*) and not(normalize-space())]"),
        &[],
        &[],
        &["true()"],
    );
    let element_only = Spec::new(Some("/r/a"), &[], &[], &["@x = 1"]);
    let subtree = Spec::new(Some("/r/a"), &[], &[], &["string(.) = ''"]);
    let own = keep_up(Content::OwnText, Hold::Up(0));
    let shell = keep_up(Content::Element, Hold::Up(1));
    let whole = keep_up(Content::Subtree, Hold::Up(0));
    let inner = keep_up(Content::Subtree, Hold::Up(1));
    let root = keep_up(Content::Element, Hold::Up(0));

    assert_eq!(open_all(&[guard])?, [root, own, shell, Need::Drop, own]);
    assert_eq!(
        open_all(&[guard, element_only])?,
        [root, own, shell, Need::Drop, own]
    );
    assert_eq!(
        open_all(&[guard, subtree])?,
        [root, whole, inner, inner, own]
    );

    Ok(())
}

#[test]
fn the_shell_is_held_as_long_as_another_rule_holds_it() -> Result<(), Box<dyn Error>> {
    let guard = Spec::new(Some("/r/a[not(*)]"), &[], &[], &["true()"]);
    let later = Spec::new(Some("/r/a/b"), &[], &[], &["/r/d"]);

    // `b` is needed until the document ends, after `a` has closed
    assert_eq!(
        open_all(&[guard, later])?.get(2),
        Some(&Need::Keep {
            content: Content::Element,
            hold: Some(Hold::DocumentEnd)
        })
    );

    Ok(())
}

const UNION_XML: &str = r#"<r><a x="1" y="1"><c y="1"/></a><b x="2"><c/></b><b><c y="1"/></b><d y="1"/><a><c/></a></r>"#;

const UNION_PAIRS: &[(&str, &str)] = &[
    ("(/r/a | /r/b)[@x]", "/r/a[@x] | /r/b[@x]"),
    ("(/r/a[@x] | /r/b[@x])/c", "/r/a[@x]/c | /r/b[@x]/c"),
    (
        "((/r/a | /r/b)/c | /r/d)[@y]",
        "/r/a/c[@y] | /r/b/c[@y] | /r/d[@y]",
    ),
];

#[test]
fn parenthesized_unions_match_like_their_distributed_form() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse(UNION_XML)?;
    for &(source, distributed) in UNION_PAIRS {
        let compiled = pattern(source, &StaticContext::new());
        assert!(compiled.is_ok(), "{source}: {compiled:?}");
        let union = [Spec::new(Some(source), &[], &[], &["name()"])];
        let distributed = [Spec::new(Some(distributed), &[], &[], &["name()"])];
        let expected = reference(&distributed, &doc)?;

        assert!(!expected.is_empty(), "{source} matches nothing");
        assert_eq!(reference(&union, &doc)?, expected);
        for accumulators in [false, true] {
            let mut store = TestStore::new(&doc);
            let rows = run(&plan(&union, accumulators)?, &doc, &mut store, None);

            assert_eq!(rows.rows, expected, "accumulators: {accumulators}");
        }
    }

    Ok(())
}

#[test]
fn a_positional_predicate_on_a_union_is_rejected() -> Result<(), Box<dyn Error>> {
    let result = Pattern::compile(&Expr::parse("(/r/a | /r/b)[1]")?, &StaticContext::new());

    assert!(
        matches!(
            result,
            Err(CompileError::Unsupported {
                construct: "positional pattern predicate"
            })
        ),
        "{result:?}"
    );

    Ok(())
}

#[test]
fn api_edge_cases() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse("<r><a/><b/></r>")?;
    let ctx = StaticContext::new();
    let twice = Query::new()
        .with_context(pattern("//a", &ctx)?)
        .with_context(pattern("//b", &ctx)?)
        .with_expression(program("name()", &ctx)?);
    let unanchored = Query::new()
        .excluding(pattern("//r", &ctx)?)
        .with_expression(program("count(//*)", &ctx)?);
    let empty = Query::new().with_context(pattern("//a", &ctx)?);
    let plan = QueryPlan::new(vec![twice, unanchored, empty]);
    let b = doc
        .descendants()
        .find(|node| node.has_tag_name("b"))
        .ok_or("no b")?;
    let mut store = TestStore::new(&doc);

    assert_eq!(
        run(&plan, &doc, &mut store, None).rows,
        [
            (0, 0, b.id(), Ok(vec![AtomicValue::from("b".to_owned())])),
            (1, 0, doc.root().id(), Ok(vec![AtomicValue::from(3)])),
        ]
    );
    assert_eq!(plan.is_streamed(QueryId(0), 0), Some(false));
    assert_eq!(plan.is_streamed(QueryId(0), 1), None);
    assert_eq!(plan.is_streamed(QueryId(3), 0), None);
    assert_eq!(plan.class(QueryId(3)), None);
    let streamed = QueryPlan::with_accumulators(vec![Query::new()
        .with_context(pattern("//a", &ctx)?)
        .with_expression(program("count(//b) > 0", &ctx)?)
        .with_expression(program("following::b", &ctx)?)]);
    assert_eq!(streamed.is_streamed(QueryId(0), 0), Some(true));
    assert_eq!(streamed.is_streamed(QueryId(0), 1), Some(false));
    assert!(run(&QueryPlan::new(Vec::new()), &doc, &mut store, None)
        .rows
        .is_empty());

    Ok(())
}

#[test]
fn document_variables_match_the_tree_evaluation() -> Result<(), Box<dyn Error>> {
    const VARIABLES: Variables = Variables {
        values: &[
            Variable::new("c", "3"),
            Variable::new("e", "count(/r/a)"),
            Variable::new("d", "$e + $c"),
        ],
        functions: no_functions,
    };
    const SPECS: &[Spec] = &[
        Spec::new(Some("//a"), &[], &[], &["$d", "$c + 1", "@n = $e"]),
        Spec::new(Some("//a"), &[], &[("l", "$e + 1")], &["$l * 2"]),
        Spec::new(Some("/r/a[@n = $e]"), &[], &[], &["name()"]),
        Spec::new(None, &[], &[], &["$e", "$d"]),
    ];
    let doc = Document::parse(r#"<r><a n="1"/><a n="2"/><b/></r>"#)?;
    let expected = VARIABLES.reference(SPECS, &doc)?;

    assert_eq!(expected.len(), 2 * 3 + 2 + 1 + 2);
    for accumulators in [false, true] {
        let mut store = TestStore::new(&doc);
        let plan = VARIABLES.plan(SPECS, accumulators)?;

        assert_eq!(
            run(&plan, &doc, &mut store, None).rows,
            expected,
            "accumulators: {accumulators}"
        );
    }

    Ok(())
}

#[test]
fn a_failing_document_variable_fails_its_readers() -> Result<(), Box<dyn Error>> {
    const VARIABLES: Variables = Variables {
        values: &[
            Variable::new("f", "xs:integer('x')"),
            Variable::new("g", "xs:integer(string(/r))"),
        ],
        functions: no_functions,
    };
    const SPECS: &[Spec] = &[
        Spec::new(Some("//a"), &[], &[], &["$f", "$f + 1"]),
        Spec::new(Some("//a"), &[], &[], &["$g"]),
        Spec::new(Some("//a[$f = 1]"), &[], &[], &["1"]),
        Spec::new(Some("//a[$g = 1]"), &[], &[], &["1"]),
        Spec::new(Some("//a"), &[], &[], &["2"]),
    ];
    let doc = Document::parse("<r><a/><a/></r>")?;

    for accumulators in [false, true] {
        let mut store = TestStore::new(&doc);
        let plan = VARIABLES.plan(SPECS, accumulators)?;
        let rows = run(&plan, &doc, &mut store, None).rows;

        assert_eq!(
            query_outcomes(&rows, 0),
            vec![Err("FORG0001"); 4],
            "{accumulators}"
        );
        assert_eq!(
            query_outcomes(&rows, 1),
            vec![Err("FORG0001"); 2],
            "{accumulators}"
        );
        assert_eq!(query_outcomes(&rows, 2), []);
        assert_eq!(query_outcomes(&rows, 3), []);
        assert_eq!(
            query_outcomes(&rows, 4),
            vec![Ok(vec![AtomicValue::from(2)]); 2],
            "{accumulators}"
        );
    }

    Ok(())
}

#[test]
fn a_failing_document_variable_fails_only_the_expressions_reading_it() -> Result<(), Box<dyn Error>>
{
    const VARIABLES: Variables = Variables {
        values: &[
            Variable::new("f", "xs:integer('x')"),
            Variable::new("c", "3"),
        ],
        functions: no_functions,
    };
    const SPECS: &[Spec] = &[Spec::new(
        Some("//a"),
        &[],
        &[],
        &["$f + 1", "$c + 1", "count(//a)"],
    )];
    let doc = Document::parse("<r><a/><a/></r>")?;
    let expected = ok_rows(&VARIABLES.reference(SPECS, &doc)?);

    for accumulators in [false, true] {
        let mut store = TestStore::new(&doc);
        let plan = VARIABLES.plan(SPECS, accumulators)?;
        let rows = run(&plan, &doc, &mut store, None).rows;

        // The tree reference leaves the failed variable unbound, so its error code differs.
        assert_eq!(ok_rows(&rows), expected, "{accumulators}");

        assert_eq!(
            expression_outcomes(&rows, 0),
            vec![Err("FORG0001"); 2],
            "{accumulators}"
        );
        assert_eq!(
            expression_outcomes(&rows, 1),
            vec![Ok(vec![AtomicValue::from(4)]); 2],
            "{accumulators}"
        );
        assert_eq!(
            expression_outcomes(&rows, 2),
            vec![Ok(vec![AtomicValue::from(2)]); 2],
            "{accumulators}"
        );
    }

    Ok(())
}

#[test]
fn a_variable_binding_wins_over_a_global() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse("<r/>")?;
    let name = QName::local("g");
    let ctx = StaticContext::new().variable(name.clone());
    let read = program("$g", &ctx)?;
    let global = DynamicContext::new(RoxNode::root(&doc)).global(name.clone(), integer(1));

    assert_eq!(read.evaluate(&global)?, integer(1));
    assert_eq!(
        read.evaluate(&global.variable(name.clone(), integer(2)))?,
        integer(2)
    );
    let variable_first = DynamicContext::new(RoxNode::root(&doc))
        .variable(name.clone(), integer(2))
        .global(name, integer(1));

    assert_eq!(read.evaluate(&variable_first)?, integer(2));

    Ok(())
}

#[test]
fn each_variable_is_evaluated_once_per_document() -> Result<(), Box<dyn Error>> {
    const VARIABLES: Variables = Variables {
        values: &[
            Variable::new("e", "(h:tick(), count(/r/a))[2]"),
            Variable::new("k", "h:tick()"),
        ],
        functions: no_functions,
    };
    const SPECS: &[Spec] = &[
        Spec::new(Some("//a"), &[], &[], &["$e"]),
        Spec::new(Some("//a"), &[], &[("l", "$e + 1")], &["$l"]),
        Spec::new(None, &[], &[], &["$e * 2"]),
        Spec::new(Some("//a"), &[], &[], &["$k"]),
    ];
    let first = Document::parse("<r><a/><a/></r>")?;
    let second = Document::parse("<r><a/></r>")?;

    for accumulators in [false, true] {
        let plan = VARIABLES.plan(SPECS, accumulators)?;
        let ticks = Ticks::default();

        assert_eq!(run_rows(&plan, &first, &ticks).len(), 7, "{accumulators}");
        assert_eq!(ticks.0.get(), 2, "{accumulators}");
        assert_eq!(run_rows(&plan, &second, &ticks).len(), 4, "{accumulators}");
        assert_eq!(ticks.0.get(), 4, "{accumulators}");
    }

    Ok(())
}

#[test]
fn bare_boolean_variable_predicates_filter() -> Result<(), Box<dyn Error>> {
    const TRUE: Variables = Variables {
        values: &[Variable::boolean("flag", "true()")],
        functions: no_functions,
    };
    const FALSE: Variables = Variables {
        values: &[Variable::boolean("flag", "false()")],
        ..TRUE
    };
    const SPECS: &[Spec] = &[
        Spec::new(Some("/r/a[$flag]"), &[], &[], &["name()"]),
        Spec::new(Some("(/r/a | /r/b)[$flag]"), &[], &[], &["name()"]),
    ];
    let doc = Document::parse("<r><a/><a/><b/></r>")?;

    let ctx = StaticContext::new().boolean_variable(QName::local("flag"));
    for spec in SPECS {
        let result = Pattern::compile(&Expr::parse(spec.context.unwrap_or_default())?, &ctx);

        assert!(result.is_ok(), "{:?}: {result:?}", spec.context);
    }

    for (variables, rows) in [(TRUE, 3 + 2), (FALSE, 0)] {
        let expected = variables.reference(SPECS, &doc)?;

        assert_eq!(expected.len(), rows);
        for accumulators in [false, true] {
            let mut store = TestStore::new(&doc);
            let plan = variables.plan(SPECS, accumulators)?;

            assert_eq!(
                run(&plan, &doc, &mut store, None).rows,
                expected,
                "{rows} rows, accumulators: {accumulators}"
            );
        }
    }

    Ok(())
}

#[test]
fn bare_plain_variable_predicates_stay_positional() -> Result<(), Box<dyn Error>> {
    let flag = QName::local("flag");
    let declared = StaticContext::new().variable(flag.clone());
    let redeclared = StaticContext::new()
        .boolean_variable(flag.clone())
        .variable(flag);

    for ctx in [declared, redeclared] {
        for source in ["/r/a[$flag]", "(/r/a | /r/b)[$flag]"] {
            let result = Pattern::compile(&Expr::parse(source)?, &ctx);

            assert!(
                matches!(
                    result,
                    Err(CompileError::Unsupported {
                        construct: "positional pattern predicate"
                    })
                ),
                "{source}: {result:?}"
            );
        }
    }

    Ok(())
}

#[test]
fn a_document_end_global_in_a_pattern_predicate_streams_in_hybrid() -> Result<(), Box<dyn Error>> {
    const VARIABLES: Variables = Variables {
        values: &[Variable::boolean("flag", "exists(/r/b)")],
        functions: no_functions,
    };
    const SPECS: &[Spec] = &[Spec::new(
        Some("/r/a[$flag]"),
        &[],
        &[],
        &["name()", "count(../b)"],
    )];

    for (xml, rows) in [("<r><a/><a/><b/></r>", 4), ("<r><a/><a/></r>", 0)] {
        let doc = Document::parse(xml)?;
        let expected = VARIABLES.reference(SPECS, &doc)?;

        assert_eq!(expected.len(), rows, "{xml}");
        for accumulators in [false, true] {
            let mut store = TestStore::new(&doc);
            let plan = VARIABLES.plan(SPECS, accumulators)?;

            assert_eq!(
                run(&plan, &doc, &mut store, None).rows,
                expected,
                "{xml}, accumulators: {accumulators}"
            );
        }
    }

    Ok(())
}

#[test]
fn false_document_variable_filters_every_candidate() -> Result<(), Box<dyn Error>> {
    const VARIABLES: Variables = Variables {
        values: &[Variable::boolean("flag", "exists(/r/missing)")],
        functions: no_functions,
    };
    const SPECS: &[Spec] = &[
        Spec::new(Some("/r/a[$flag]"), &[], &[], &["name()"]),
        Spec::new(Some("/r/a"), &["/r/a[$flag]"], &[], &["name()"]),
    ];

    for (xml, rows) in [("<r><a/><a/></r>", 2), ("<r/>", 0)] {
        let doc = Document::parse(xml)?;

        for accumulators in [false, true] {
            let mut store = TestStore::new(&doc);
            let plan = VARIABLES.plan(SPECS, accumulators)?;
            let found = run(&plan, &doc, &mut store, None).rows;

            assert_eq!(found.len(), rows, "{xml}, accumulators: {accumulators}");
            assert!(found.iter().all(|row| row.0 == 1 && row.3.is_ok()));
            assert!(store.balanced());
        }
    }

    Ok(())
}

#[test]
fn user_functions_match_the_tree_evaluation() -> Result<(), Box<dyn Error>> {
    const VARIABLES: Variables = Variables {
        values: &[Variable::new("e", "count(/r//a)")],
        functions: user_functions,
    };
    // Every group is planned alone, so what one needs does not hide what another misses.
    const GROUPS: &[&[Spec]] = &[
        // a call that atomizes its argument streams the argument
        &[Spec::new(
            Some("//a[v]"),
            &[],
            &[],
            &["h:double(v)", "h:double(count(a)) + 1"],
        )],
        // calls that navigate from their argument, one of them recursively
        &[Spec::new(
            Some("//a"),
            &[],
            &[],
            &["h:attribute(.)", "string(h:attribute(.))", "h:chain(.)"],
        )],
        // a call that navigates away from its argument
        &[Spec::new(Some("//a"), &[], &[], &["h:cousin-v(.)"])],
        // a function that tests its argument for existence: no node, one node, two nodes
        &[Spec::new(
            Some("//a"),
            &[],
            &[],
            &[
                "h:decimal-or-zero(@missing)",
                "h:decimal-or-zero(v)",
                "h:decimal-or-zero(.//v)",
            ],
        )],
        // a document variable that is read only inside the function
        &[Spec::new(
            Some("//a"),
            &[],
            &[],
            &["h:total()", "h:total() + count(a)"],
        )],
    ];
    let doc = Document::parse(r#"<r><a n="1"><v>3</v><a n="2"><v>4</v><a/></a></a></r>"#)?;
    let mut rows = Vec::new();

    for specs in GROUPS {
        let expected = VARIABLES.reference(specs, &doc)?;

        for accumulators in [false, true] {
            let mut store = TestStore::new(&doc);
            let plan = VARIABLES.plan(specs, accumulators)?;

            assert_eq!(
                run(&plan, &doc, &mut store, None).rows,
                expected,
                "{:?}, accumulators: {accumulators}",
                specs[0].expressions
            );
        }

        rows.extend(expected);
    }

    assert_eq!(rows.len(), 2 * 2 + 3 * 3 + 3 + 3 * 3 + 3 * 2);
    assert!(rows.iter().any(|row| row.3 == Err("XPTY0004")));
    assert!(rows.iter().any(|row| row.3.is_ok()));

    Ok(())
}

#[test]
fn a_rule_let_does_not_hide_the_global_a_called_function_reads() -> Result<(), Box<dyn Error>> {
    const VARIABLES: Variables = Variables {
        values: &[Variable::new("e", "count(/r//a)")],
        functions: user_functions,
    };
    const SPECS: &[Spec] = &[Spec::new(
        Some("//a"),
        &[],
        &[("e", "7")],
        &["h:total()", "$e"],
    )];
    let doc = Document::parse("<r><a/><a/></r>")?;
    let expected = VARIABLES.reference(SPECS, &doc)?;

    assert_eq!(expected.len(), 4);
    assert!(expected.iter().all(|row| row.3.is_ok()));
    for accumulators in [false, true] {
        let mut store = TestStore::new(&doc);
        let plan = VARIABLES.plan(SPECS, accumulators)?;

        assert_eq!(
            run(&plan, &doc, &mut store, None).rows,
            expected,
            "accumulators: {accumulators}"
        );
    }

    Ok(())
}

#[test]
fn a_navigating_call_keeps_the_document_an_atomizing_one_does_not() -> Result<(), Box<dyn Error>> {
    const ATOMIZING: &[Spec] = &[Spec::new(Some("/r/a"), &[], &[], &["h:double(.)"])];
    const NAVIGATING: &[Spec] = &[Spec::new(Some("/r/a"), &[], &[], &["h:cousin-v(.)"])];
    const VARIABLES: Variables = Variables {
        values: &[Variable::new("e", "count(/r/a)")],
        functions: user_functions,
    };

    assert_eq!(skip_need(&VARIABLES, ATOMIZING)?, Need::Drop);
    assert_ne!(skip_need(&VARIABLES, NAVIGATING)?, Need::Drop);

    Ok(())
}

#[test]
fn the_class_of_a_function_does_not_depend_on_the_order_of_the_definitions(
) -> Result<(), Box<dyn Error>> {
    const SPECS: &[Spec] = &[Spec::new(Some("/r/a"), &[], &[], &["h:outer(.)"])];
    const INNER_FIRST: Variables = Variables {
        values: &[],
        functions: inner_first,
    };
    const OUTER_FIRST: Variables = Variables {
        values: &[],
        functions: outer_first,
    };

    assert_eq!(skip_need(&INNER_FIRST, SPECS)?, Need::Drop);
    assert_eq!(skip_need(&OUTER_FIRST, SPECS)?, Need::Drop);

    Ok(())
}

/// What the evaluator needs of `<skip/>`, a child of the root element, once `specs` are planned.
fn skip_need(variables: &Variables, specs: &[Spec]) -> Result<Need, Box<dyn Error>> {
    let doc = Document::parse("<r><a>t</a><skip/></r>")?;
    let root = RoxNode::root(&doc).children().next().ok_or("no r")?;
    let plan = variables.plan(specs, true)?;
    let mut evaluator = plan.evaluator::<RoxNode<'_, '_>, RoxId>();
    let mut store = TestStore::new(&doc);
    let mut sink = Rows::default();
    if evaluator.open(&QName::local("r")) == Need::Drop {
        return Err("the root element is dropped".into());
    }

    evaluator.start(root, &mut store, &mut sink, None);

    Ok(evaluator.open(&QName::local("skip")))
}

/// The source of one query: patterns, lets and expressions as `XPath` text.
#[derive(Clone, Copy)]
struct Spec {
    context: Option<&'static str>,
    excluding: &'static [&'static str],
    lets: &'static [(&'static str, &'static str)],
    expressions: &'static [&'static str],
}

impl Spec {
    const fn new(
        context: Option<&'static str>,
        excluding: &'static [&'static str],
        lets: &'static [(&'static str, &'static str)],
        expressions: &'static [&'static str],
    ) -> Self {
        Self {
            context,
            excluding,
            lets,
            expressions,
        }
    }

    /// The static context its programs compile in: the lets are declared.
    fn static_context(&self) -> StaticContext<'static> {
        self.lets.iter().fold(
            StaticContext::new()
                .namespace("h", NS)
                .resolver(&TickSignature),
            |ctx, (name, _)| ctx.variable(QName::local(*name)),
        )
    }

    fn compile(&self) -> Result<Compiled, Box<dyn Error>> {
        self.compile_in(&self.static_context())
    }

    /// Compiles the programs in `ctx`, which has to declare what `static_context` does.
    fn compile_in(&self, ctx: &StaticContext<'_>) -> Result<Compiled, Box<dyn Error>> {
        Ok(Compiled {
            context: self
                .context
                .map(|source| pattern(source, ctx))
                .transpose()?,
            excluding: self
                .excluding
                .iter()
                .map(|source| pattern(source, ctx))
                .collect::<Result<_, _>>()?,
            lets: self
                .lets
                .iter()
                .map(|(name, source)| Ok((QName::local(*name), program(source, ctx)?)))
                .collect::<Result<_, Box<dyn Error>>>()?,
            expressions: self
                .expressions
                .iter()
                .map(|source| program(source, ctx))
                .collect::<Result<_, _>>()?,
        })
    }
}

/// A [`Spec`] compiled, the parts the reference evaluates.
struct Compiled {
    context: Option<Pattern>,
    excluding: Vec<Pattern>,
    lets: Vec<(QName, Program)>,
    expressions: Vec<Program>,
}

impl Compiled {
    fn query(&self) -> Query {
        let query = Query::new();
        let query = match &self.context {
            Some(context) => query.with_context(context.clone()),
            None => query,
        };

        let query = self
            .excluding
            .iter()
            .fold(query, |query, pattern| query.excluding(pattern.clone()));
        let query = self.lets.iter().fold(query, |query, (name, value)| {
            query.with_let(name.clone(), value.clone())
        });

        self.expressions.iter().fold(query, |query, expression| {
            query.with_expression(expression.clone())
        })
    }

    /// The outcome of every expression with `node` as context, lets first.
    fn outcomes(&self, node: RoxNode<'_, '_>) -> Vec<Outcome> {
        self.outcomes_with(node, &[])
    }

    /// Like [`outcomes`](Self::outcomes) with the document variables `globals` bound.
    fn outcomes_with<'n, 'i>(
        &self,
        node: RoxNode<'n, 'i>,
        globals: &[(QName, Sequence<RoxNode<'n, 'i>>)],
    ) -> Vec<Outcome> {
        let mut ctx = bind(globals, node);
        let mut failed = None;
        for (name, value) in &self.lets {
            match value.evaluate(&ctx) {
                Ok(value) => ctx = ctx.variable(name.clone(), value),
                Err(error) => {
                    failed = Some(error);
                    break;
                }
            }
        }

        self.expressions
            .iter()
            .map(|expression| match &failed {
                Some(error) => Err(error.code),
                None => expression
                    .evaluate(&ctx)
                    .map(|sequence| sequence.atomize())
                    .map_err(|error| error.code),
            })
            .collect()
    }
}

/// A query with one expression and details of it, and what the details are standalone.
struct WithDetails {
    query: Query,
    lets: Vec<(QName, Program)>,
    details: Vec<Program>,
}

impl WithDetails {
    /// Compiles `spec`, which has one expression, and adds `details` to it.
    fn new(spec: Spec, details: &[&str]) -> Result<Self, Box<dyn Error>> {
        let ctx = spec.static_context();
        let compiled = spec.compile()?;
        let details: Vec<Program> = details
            .iter()
            .map(|source| program(source, &ctx))
            .collect::<Result<_, _>>()?;
        let Compiled {
            context,
            excluding,
            lets,
            expressions,
        } = compiled;
        let [expression] = expressions.as_slice() else {
            return Err("the spec has not exactly one expression".into());
        };

        let owner = details
            .iter()
            .fold(QueryExpression::new(expression.clone()), |owner, detail| {
                owner.with_detail(detail.clone())
            });
        let query = Compiled {
            context,
            excluding,
            lets: lets.clone(),
            expressions: Vec::new(),
        }
        .query()
        .with_expression(owner);

        Ok(Self {
            query,
            lets,
            details,
        })
    }

    fn plan(&self, accumulators: bool) -> QueryPlan {
        query_plan(vec![self.query.clone()], accumulators)
    }

    /// The outcome of every detail with `node` as context, lets first.
    fn standalone(&self, node: RoxNode<'_, '_>) -> Vec<Outcome> {
        Compiled {
            context: None,
            excluding: Vec::new(),
            lets: self.lets.clone(),
            expressions: self.details.clone(),
        }
        .outcomes(node)
    }
}

/// Asks for the first `asked` details of every result, `None` for the result itself.
#[derive(Default)]
struct Asking {
    asked: usize,
    rows: Vec<(RoxId, Option<usize>, Outcome)>,
    /// Whether a detail index no expression has was unknown, per result.
    unknown: Vec<bool>,
}

impl<'d, 'i: 'd, TStore> QuerySink<TStore> for Asking
where
    TStore: NodeStore<Handle = RoxNode<'d, 'i>>,
{
    type Tag = RoxId;

    fn candidate(&mut self, _: QueryId, handle: TStore::Handle, _: NodeType<'_, TStore>) -> RoxId {
        handle.node().id()
    }

    fn result<'n, TNode: XNode<'n>>(
        &mut self,
        _: QueryId,
        _: usize,
        tag: &RoxId,
        outcome: Detailed<'_, 'n, TNode>,
    ) {
        for index in 0..self.asked {
            if let Some(detail) = outcome.detail(index) {
                self.rows.push((*tag, Some(index), atomized(detail)));
            }
        }

        self.unknown.push(outcome.detail(usize::MAX).is_none());
        self.rows.push((*tag, None, atomized(outcome.into_value())));
    }
}

/// Runs `plan` on `doc`, asking for the first `asked` details of every result.
fn ask(plan: &QueryPlan, doc: &Document<'_>, asked: usize, ticks: Option<&Ticks>) -> Asking {
    let mut sink = Asking {
        asked,
        ..Asking::default()
    };
    evaluate_rox(
        plan,
        RoxNode::root(doc),
        &mut TestStore::new(doc),
        &mut sink,
        ticks.map(|ticks| ticks as _),
    );

    sink
}

fn plan(specs: &[Spec], accumulators: bool) -> Result<QueryPlan, Box<dyn Error>> {
    let queries = specs
        .iter()
        .map(|spec| Ok(spec.compile()?.query()))
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    Ok(query_plan(queries, accumulators))
}

/// The plan of `queries` with or without accumulators.
fn query_plan(queries: Vec<Query>, accumulators: bool) -> QueryPlan {
    if accumulators {
        QueryPlan::with_accumulators(queries)
    } else {
        QueryPlan::new(queries)
    }
}

/// The dynamic context for `node` with the document variables `globals` bound.
fn bind<'n, 'i>(
    globals: &[(QName, Sequence<RoxNode<'n, 'i>>)],
    node: RoxNode<'n, 'i>,
) -> DynamicContext<'n, RoxNode<'n, 'i>> {
    globals
        .iter()
        .fold(DynamicContext::new(node), |ctx, (name, value)| {
            ctx.global(name.clone(), value.clone())
        })
}

/// A document variable as `XPath` text.
#[derive(Clone, Copy)]
struct Variable {
    name: &'static str,
    source: &'static str,
    /// Whether the variable is declared boolean.
    boolean: bool,
}

impl Variable {
    const fn new(name: &'static str, source: &'static str) -> Self {
        Self {
            name,
            source,
            boolean: false,
        }
    }

    const fn boolean(name: &'static str, source: &'static str) -> Self {
        Self {
            boolean: true,
            ..Self::new(name, source)
        }
    }
}

/// Document variables, in evaluation order.
#[derive(Clone, Copy)]
struct Variables {
    values: &'static [Variable],
    /// The user functions the variables and the specs may call.
    functions: fn() -> Vec<FunctionDefinition>,
}

impl Variables {
    /// Plans `specs` with the variables, which are declared in the programs of the specs.
    fn plan(&self, specs: &[Spec], accumulators: bool) -> Result<QueryPlan, Box<dyn Error>> {
        let queries = specs
            .iter()
            .map(|spec| Ok(spec.compile_in(&self.declared(spec)?)?.query()))
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

        Ok(QueryPlan::with_variables(
            self.compile()?,
            queries,
            accumulators,
        ))
    }

    /// Like [`reference`] with the variables evaluated at the document node, each reading the
    /// ones before it, and bound with `global`. A failed variable is not bound.
    fn reference(&self, specs: &[Spec], doc: &Document<'_>) -> Result<Vec<Row>, Box<dyn Error>> {
        let root = RoxNode::root(doc);
        let mut globals: Vec<(QName, Sequence<RoxNode<'_, '_>>)> = Vec::new();
        for (name, value) in self.compile()? {
            if let Ok(value) = value.evaluate(&bind(&globals, root)) {
                globals.push((name, value));
            }
        }

        reference_with(
            specs,
            doc,
            &|spec| spec.compile_in(&self.declared(spec)?),
            &globals,
        )
    }

    /// The static context of `spec` that also declares the variables and the functions.
    fn declared(&self, spec: &Spec) -> Result<StaticContext<'static>, Box<dyn Error>> {
        let ctx = self.variables(spec.static_context());
        let library = FunctionLibrary::compile((self.functions)(), &ctx)?;

        Ok(self
            .values
            .iter()
            .filter(|variable| variable.boolean)
            .fold(ctx.library(library), |ctx, variable| {
                ctx.boolean_variable(QName::local(variable.name))
            }))
    }

    /// `ctx` with the variables declared.
    fn variables(&self, ctx: StaticContext<'static>) -> StaticContext<'static> {
        self.values.iter().fold(ctx, |ctx, variable| {
            ctx.variable(QName::local(variable.name))
        })
    }

    /// The programs of the variables, each declaring the ones before it.
    fn compile(&self) -> Result<Vec<(QName, Program)>, Box<dyn Error>> {
        let base = StaticContext::new()
            .namespace("h", NS)
            .resolver(&TickSignature);
        let library = FunctionLibrary::compile((self.functions)(), &self.variables(base.clone()))?;
        let mut ctx = base.library(library);
        let mut programs = Vec::new();
        for variable in self.values {
            programs.push((QName::local(variable.name), program(variable.source, &ctx)?));
            ctx = ctx.variable(QName::local(variable.name));
        }

        Ok(programs)
    }
}

fn no_functions() -> Vec<FunctionDefinition> {
    Vec::new()
}

/// The functions `h:texts` and `h:plus`, which map over their argument.
fn map_functions() -> Vec<FunctionDefinition> {
    vec![
        utils::function(NS, "texts", &["n"], None, "$n ! string(.)"),
        utils::function(NS, "plus", &["n"], None, "$n ! (. + 1)"),
    ]
}

/// The functions `h:double`, `h:attribute`, `h:chain`, `h:cousin-v`, `h:decimal-or-zero` and
/// `h:total`.
fn user_functions() -> Vec<FunctionDefinition> {
    vec![
        utils::function(
            NS,
            "double",
            &["n"],
            Some("xs:integer"),
            "xs:integer($n) * 2",
        ),
        utils::function(NS, "attribute", &["n"], None, "$n/@n"),
        utils::function(
            NS,
            "chain",
            &["n"],
            None,
            "if (exists($n/a)) then 1 + h:chain($n/a) else 0",
        ),
        utils::function(NS, "cousin-v", &["n"], None, "string($n/../v)"),
        utils::function(
            NS,
            "decimal-or-zero",
            &["e"],
            Some("xs:decimal"),
            "if (boolean($e)) then xs:decimal($e) else 0",
        ),
        utils::function(NS, "total", &[], None, "$e + 1"),
    ]
}

fn inner_first() -> Vec<FunctionDefinition> {
    let mut functions = outer_first();
    functions.reverse();

    functions
}

/// `h:outer` calls `h:inner`, which atomizes its argument.
fn outer_first() -> Vec<FunctionDefinition> {
    vec![
        utils::function(NS, "outer", &["n"], None, "h:inner($n) + 1"),
        utils::function(NS, "inner", &["n"], None, "xs:integer($n) * 2"),
    ]
}

fn pattern(source: &str, ctx: &StaticContext<'_>) -> Result<Pattern, Box<dyn Error>> {
    Ok(Pattern::compile(&Expr::parse(source)?, ctx)?)
}

fn program(source: &str, ctx: &StaticContext<'_>) -> Result<Program, Box<dyn Error>> {
    Ok(Program::compile(&Expr::parse(source)?, ctx)?)
}

/// What the evaluator reported, rows and candidates.
#[derive(Default)]
struct Rows {
    rows: Vec<Row>,
    candidates: Vec<(usize, RoxId)>,
}

impl<'d, 'i: 'd, TStore> QuerySink<TStore> for Rows
where
    TStore: NodeStore<Handle = RoxNode<'d, 'i>>,
{
    type Tag = RoxId;

    fn candidate(
        &mut self,
        query: QueryId,
        handle: TStore::Handle,
        _: NodeType<'_, TStore>,
    ) -> RoxId {
        let id = handle.node().id();
        self.candidates.push((query.0, id));

        id
    }

    fn result<'n, TNode: XNode<'n>>(
        &mut self,
        query: QueryId,
        expression: usize,
        tag: &RoxId,
        outcome: Detailed<'_, 'n, TNode>,
    ) {
        let outcome = outcome
            .into_value()
            .map(|sequence| sequence.atomize())
            .map_err(|error| error.code);
        self.rows.push((query.0, expression, *tag, outcome));
    }
}

fn run<'d, 'i>(
    plan: &QueryPlan,
    doc: &'d Document<'i>,
    store: &mut TestStore<'d, 'i>,
    ticks: Option<&Ticks>,
) -> Rows {
    let mut sink = Rows::default();
    evaluate_rox(
        plan,
        RoxNode::root(doc),
        store,
        &mut sink,
        ticks.map(|ticks| ticks as _),
    );
    sink.rows
        .sort_by_key(|row| (row.0, row.1, row.2.get_usize()));

    sink
}

fn reference(specs: &[Spec], doc: &Document<'_>) -> Result<Vec<Row>, Box<dyn Error>> {
    reference_with(specs, doc, &Spec::compile, &[])
}

/// The rows the plain evaluator gives on the full tree, with the specs compiled by `compile`
/// and the document variables `globals` bound.
fn reference_with<'n, 'i>(
    specs: &[Spec],
    doc: &'n Document<'i>,
    compile: &Compiler<'_>,
    globals: &[(QName, Sequence<RoxNode<'n, 'i>>)],
) -> Result<Vec<Row>, Box<dyn Error>> {
    let root = RoxNode::root(doc);
    let mut rows = Vec::new();
    for (query, spec) in specs.iter().enumerate() {
        let compiled = compile(spec)?;
        let contexts: Vec<RoxNode<'_, '_>> = match &compiled.context {
            None => vec![root],
            Some(context) => root
                .descendants()
                .filter(|node| node.kind() == NodeKind::Element)
                .filter(|&node| {
                    let ctx = bind(globals, node);

                    context.evaluate(&ctx) == Ok(true)
                        && compiled
                            .excluding
                            .iter()
                            .all(|excluding| excluding.evaluate(&ctx) != Ok(true))
                })
                .collect(),
        };

        for node in contexts {
            for (expression, outcome) in compiled
                .outcomes_with(node, globals)
                .into_iter()
                .enumerate()
            {
                rows.push((query, expression, node.node().id(), outcome));
            }
        }
    }

    rows.sort_by_key(|row| (row.0, row.1, row.2.get_usize()));

    Ok(rows)
}

/// A roxmltree store that counts pins and can lose a node after its first pin.
struct TestStore<'d, 'i> {
    inner: RoxStore<'d, 'i>,
    lose: Option<&'static str>,
    pins: BTreeMap<(usize, bool), isize>,
}

impl<'d, 'i> TestStore<'d, 'i> {
    fn new(doc: &'d Document<'i>) -> Self {
        Self {
            inner: RoxStore::new(doc),
            lose: None,
            pins: BTreeMap::new(),
        }
    }

    fn losing(doc: &'d Document<'i>, name: &'static str) -> Self {
        Self {
            lose: Some(name),
            ..Self::new(doc)
        }
    }

    fn balanced(&self) -> bool {
        self.pins.values().all(|&count| count == 0)
    }

    fn pinned_now(&self, handle: RoxNode<'_, '_>) -> isize {
        let id = handle.node().id().get_usize();

        [false, true]
            .iter()
            .filter_map(|&subtree| self.pins.get(&(id, subtree)))
            .sum()
    }

    /// Whether `handle` is a node to lose that has been pinned once, whatever the pins are now.
    fn is_lost(&self, handle: RoxNode<'_, '_>) -> bool {
        let id = handle.node().id().get_usize();

        self.lose
            .is_some_and(|name| handle.node().has_tag_name(name))
            && [false, true]
                .iter()
                .any(|&subtree| self.pins.contains_key(&(id, subtree)))
    }
}

impl<'n, 'i> NodeOf<'n> for TestStore<'_, 'i> {
    type Node = RoxNode<'n, 'i>;
}

impl<'d, 'i> NodeStore for TestStore<'d, 'i> {
    type Handle = RoxNode<'d, 'i>;

    fn node(&self, handle: Self::Handle) -> Option<RoxNode<'_, 'i>> {
        if self.is_lost(handle) {
            None
        } else {
            self.inner.node(handle)
        }
    }

    fn pin(&mut self, handle: Self::Handle, scope: PinScope) {
        let id = handle.node().id().get_usize();

        *self
            .pins
            .entry((id, scope == PinScope::Subtree))
            .or_default() += 1;
    }

    fn unpin(&mut self, handle: Self::Handle, scope: PinScope) {
        *self
            .pins
            .entry((handle.node().id().get_usize(), scope == PinScope::Subtree))
            .or_default() -= 1;
    }
}

/// Declares `h:tick#0`.
struct TickSignature;

impl FunctionSignatures for TickSignature {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(NS, "tick") && arity == 0
    }
}

/// Counts how often `h:tick()` is called, it returns `true`.
#[derive(Default)]
struct Ticks(Cell<usize>);

impl FunctionSignatures for Ticks {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        TickSignature.has_function(name, arity)
    }
}

impl<'a, TNode> FunctionResolver<'a, TNode> for Ticks {
    fn call(
        &'a self,
        _: &QName,
        _: &[Sequence<TNode>],
        _: &DynamicContext<'a, TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        self.0.set(self.0.get() + 1);

        Ok(Sequence::from(true))
    }
}

/// The answers of `open` for `r`, `a`, `b`, `c` and `d` of `<r><a>t<b/><c/></a><d/></r>`, with
/// the elements built and ended the way a source does.
fn open_all(specs: &[Spec]) -> Result<Vec<Need>, Box<dyn Error>> {
    let doc = Document::parse("<r><a>t<b/><c/></a><d/></r>")?;
    let root = RoxNode::root(&doc).children().next().ok_or("no r")?;
    let outer = root.children().next().ok_or("no a")?;
    let first = outer.children().nth(1).ok_or("no b")?;
    let second = outer.children().nth(2).ok_or("no c")?;
    let last = root.children().nth(1).ok_or("no d")?;
    let plan = plan(specs, false)?;
    let mut evaluator = plan.evaluator::<RoxNode<'_, '_>, RoxId>();
    let mut store = TestStore::new(&doc);
    let mut sink = Rows::default();
    let mut answers = vec![evaluator.open(&QName::local("r"))];
    evaluator.start(root, &mut store, &mut sink, None);
    answers.push(evaluator.open(&QName::local("a")));
    evaluator.start(outer, &mut store, &mut sink, None);
    for (name, node) in [("b", first), ("c", second)] {
        let need = evaluator.open(&QName::local(name));
        if need != Need::Drop {
            evaluator.start(node, &mut store, &mut sink, None);
            evaluator.end(node, &mut store, &mut sink, None);
        }

        answers.push(need);
    }

    evaluator.end(outer, &mut store, &mut sink, None);
    let need = evaluator.open(&QName::local("d"));
    evaluator.start(last, &mut store, &mut sink, None);
    evaluator.end(last, &mut store, &mut sink, None);
    answers.push(need);

    Ok(answers)
}

/// How many of `rows` each query has.
fn rows_per_query(rows: &[(usize, RoxId)]) -> BTreeMap<usize, usize> {
    rows.iter().fold(BTreeMap::new(), |mut counts, (query, _)| {
        *counts.entry(*query).or_insert(0) += 1;
        counts
    })
}

/// What an element needs that is kept until `hold` ends.
fn keep_up(content: Content, hold: Hold) -> Need {
    Need::Keep {
        content,
        hold: Some(hold),
    }
}

/// The outcomes of the rows of `query`.
fn query_outcomes(rows: &[Row], query: usize) -> Vec<Outcome> {
    rows.iter()
        .filter(|row| row.0 == query)
        .map(|row| row.3.clone())
        .collect()
}

/// The outcomes of the rows of `expression`.
fn expression_outcomes(rows: &[Row], expression: usize) -> Vec<Outcome> {
    rows.iter()
        .filter(|row| row.1 == expression)
        .map(|row| row.3.clone())
        .collect()
}

/// The rows that are values.
fn ok_rows(rows: &[Row]) -> Vec<Row> {
    rows.iter().filter(|row| row.3.is_ok()).cloned().collect()
}

fn integer(number: i64) -> Sequence<RoxNode<'static, 'static>> {
    Sequence::from(AtomicValue::from(number))
}

/// The rows of `plan` on `doc`.
fn run_rows(plan: &QueryPlan, doc: &Document<'_>, ticks: &Ticks) -> Vec<Row> {
    run(plan, doc, &mut TestStore::new(doc), Some(ticks)).rows
}

/// `outcome` as its values or its error code.
fn atomized<'n, TNode>(
    outcome: Result<Sequence<TNode>, EvalError>,
) -> Result<Vec<AtomicValue>, &'static str>
where
    TNode: XNode<'n>,
{
    outcome
        .map(|sequence| sequence.atomize())
        .map_err(|error| error.code)
}
