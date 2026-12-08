use std::error::Error;

use xsd_parser_types::quick_xml::validator::{RuleGroup, RuleId, RuleSet};
use xsd_parser_xpath::stream::ProjectionClass;

use crate::utils::validator::backend::{check, err, ok, Backend};
use crate::utils::validator::schematron::{schema, SchRule, RAM, RSM};
use crate::utils::validator::{rule, run};

use super::differential::D1;

#[test]
fn rule_classes_are_the_worst_class_of_their_parts() {
    let set = RuleSet::new(vec![RuleGroup::new(vec![
        rule("//ram:A", &["ram:B"]),
        rule("//ram:A[*]", &["ram:B"]),
        rule("//ram:A", &["following::ram:B"]),
    ])]);

    assert_eq!(
        set.class(RuleId { group: 0, rule: 0 }),
        Some(ProjectionClass::Bounded)
    );
    assert_eq!(
        set.class(RuleId { group: 0, rule: 1 }),
        Some(ProjectionClass::Subtree)
    );
    assert_eq!(
        set.class(RuleId { group: 0, rule: 2 }),
        Some(ProjectionClass::Document)
    );
    assert_eq!(set.class(RuleId { group: 1, rule: 0 }), None);
}

#[test]
fn evaluates_matching_rules_at_the_context_close_with_locations() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![SchRule::new(
        "//ram:L",
        &[],
        &["ram:A > 1", "xs:decimal(ram:A)"],
    )]]);
    let xml = format!(
        r#"<rsm:I xmlns:rsm="{RSM}" xmlns:ram="{RAM}"><ram:L><ram:A>2</ram:A></ram:L><ram:X/><ram:L><ram:A>x</ram:A></ram:L><ram:L/></rsm:I>"#
    );

    check(
        &schema,
        &xml,
        &[
            ok(0, 0, 0, "/rsm:I[1]/ram:L[1]", true),
            ok(0, 0, 1, "/rsm:I[1]/ram:L[1]", true),
            err(0, 0, 0, "/rsm:I[1]/ram:L[2]", "FORG0001"),
            err(0, 0, 1, "/rsm:I[1]/ram:L[2]", "FORG0001"),
            ok(0, 0, 0, "/rsm:I[1]/ram:L[3]", false),
            ok(0, 0, 1, "/rsm:I[1]/ram:L[3]", false),
        ],
    )
}

#[test]
fn a_context_test_releases_its_nodes_before_a_document_test_of_the_same_rule(
) -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![SchRule::new(
        "//ram:L",
        &[],
        &["ram:A = 1", "/r/ram:K = 'x'"],
    )]]);
    let xml = |items: usize| {
        format!(
            r#"<r xmlns:ram="{RAM}">{}<ram:K>x</ram:K></r>"#,
            "<ram:L><ram:A>1</ram:A></ram:L>".repeat(items)
        )
    };
    let peak = |items| Backend::Projection.peak_nodes(&schema, &xml(items));

    // Only the context element of each line stays until the document end, its `A` goes at the
    // line's close: one node per line, not three (L, A, text).
    assert_eq!(peak(100)?.zip(peak(10)?).map(|(a, b)| a - b), Some(90));
    check(
        &schema,
        &xml(2),
        &[
            ok(0, 0, 0, "/r[1]/ram:L[1]", true),
            ok(0, 0, 1, "/r[1]/ram:L[1]", true),
            ok(0, 0, 0, "/r[1]/ram:L[2]", true),
            ok(0, 0, 1, "/r[1]/ram:L[2]", true),
        ],
    )
}

#[test]
fn positions_count_per_expanded_name_and_empty_elements_are_contexts() -> Result<(), Box<dyn Error>>
{
    let set = RuleSet::new(vec![RuleGroup::new(vec![rule("//ram:X", &["true()"])])]);
    let xml =
        format!(r#"<r xmlns:ram="{RAM}" xmlns:o="urn:o" xmlns:p="{RAM}"><ram:X/><o:X/><p:X/></r>"#);

    let locations: Vec<String> = run(&set, &xml)?.into_iter().map(|(_, _, l, _)| l).collect();
    assert_eq!(locations, ["/r[1]/ram:X[1]", "/r[1]/p:X[2]"]);

    Ok(())
}

#[test]
fn malformed_xml_is_an_error_and_eval_errors_are_not() {
    let set = RuleSet::new(vec![RuleGroup::new(vec![rule("//a", &["true()"])])]);
    for xml in ["<r><a></r>", "<r><u:a/></r>", "<r/><r/>"] {
        assert!(run(&set, xml).is_err(), "{xml}");
    }
}

#[test]
fn an_upward_predicate_defers_the_first_match_of_its_group() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![
        SchRule::new("//ram:T[@c = ../../ram:C]", &[], &["'first'"]),
        SchRule::new("//ram:T", &[], &["'second'"]),
    ]]);
    let xml = format!(
        r#"<r xmlns:ram="{RAM}"><ram:S><ram:T c="EUR"/><ram:T c="USD"/></ram:S><ram:C>EUR</ram:C></r>"#
    );

    check(
        &schema,
        &xml,
        &[
            ok(0, 0, 0, "/r[1]/ram:S[1]/ram:T[1]", true),
            ok(0, 1, 0, "/r[1]/ram:S[1]/ram:T[2]", true),
        ],
    )
}

#[test]
fn ancestor_and_document_anchored_tests_see_later_nodes() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![
        vec![SchRule::new(
            "//ram:M",
            &[],
            &["xs:decimal(ram:T) = sum(../ram:L/ram:A)"],
        )],
        vec![SchRule::new("//ram:L", &[], &["ram:A/@c = /r/ram:K"])],
    ]);
    let xml = format!(
        r#"<r xmlns:ram="{RAM}"><ram:L><ram:A c="E">1</ram:A></ram:L><ram:L><ram:A c="X">2</ram:A></ram:L><ram:M><ram:T>3</ram:T></ram:M><ram:K>E</ram:K></r>"#
    );

    check(
        &schema,
        &xml,
        &[
            ok(0, 0, 0, "/r[1]/ram:M[1]", true),
            ok(1, 0, 0, "/r[1]/ram:L[1]", true),
            ok(1, 0, 0, "/r[1]/ram:L[2]", false),
        ],
    )
}

#[test]
fn an_element_deferred_in_one_group_survives_the_release_by_another() -> Result<(), Box<dyn Error>>
{
    let schema = schema(vec![
        vec![SchRule::new("//ram:T", &[], &["ram:V = 1"])],
        vec![SchRule::new(
            "//ram:T[../../ram:F = 'y']",
            &[],
            &["ram:V = 1"],
        )],
    ]);
    let xml = format!(
        r#"<r xmlns:ram="{RAM}"><ram:S><ram:T><ram:V>1</ram:V></ram:T></ram:S><ram:F>y</ram:F></r>"#
    );

    check(
        &schema,
        &xml,
        &[
            ok(0, 0, 0, "/r[1]/ram:S[1]/ram:T[1]", true),
            ok(1, 0, 0, "/r[1]/ram:S[1]/ram:T[1]", true),
        ],
    )
}

#[test]
fn a_deferred_earlier_rule_keeps_the_nodes_of_the_later_rule_alive() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![
        SchRule::new("//ram:T[../../ram:C]", &[], &["true()"]),
        SchRule::new("//ram:T", &[], &["../ram:X = 1"]),
    ]]);
    let xml = format!(r#"<r xmlns:ram="{RAM}"><ram:S><ram:T/><ram:X>1</ram:X></ram:S></r>"#);

    check(
        &schema,
        &xml,
        &[ok(0, 1, 0, "/r[1]/ram:S[1]/ram:T[1]", true)],
    )
}

#[test]
fn lets_feed_the_tests_and_their_errors_become_outcomes() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![SchRule::new(
        "//ram:A",
        &[("v", "@u"), ("w", "xs:integer(.)")],
        &["$v = 'x'", "$w = 2"],
    )]]);
    let xml = format!(r#"<r xmlns:ram="{RAM}"><ram:A u="x">2</ram:A><ram:A u="y">z</ram:A></r>"#);

    check(
        &schema,
        &xml,
        &[
            ok(0, 0, 0, "/r[1]/ram:A[1]", true),
            ok(0, 0, 1, "/r[1]/ram:A[1]", true),
            err(0, 0, 0, "/r[1]/ram:A[2]", "FORG0001"),
            err(0, 0, 1, "/r[1]/ram:A[2]", "FORG0001"),
        ],
    )
}

#[test]
fn a_resolver_owning_its_documents_runs_on_every_close() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![SchRule::new(
        "//line",
        &[],
        &["@code = document('x')//enumeration/@value"],
    )]]);
    let xml = r#"<doc><line code="EUR"/><line code="XXX"/><line code="USD"/></doc>"#;

    check(
        &schema,
        xml,
        &[
            ok(0, 0, 0, "/doc[1]/line[1]", true),
            ok(0, 0, 0, "/doc[1]/line[2]", false),
            ok(0, 0, 0, "/doc[1]/line[3]", true),
        ],
    )
}

#[test]
fn a_document_count_keeps_no_line_until_the_end() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![SchRule::new(
        "//ram:L",
        &[],
        &["count(//ram:A) > 0"],
    )]]);
    let xml = |items: usize| {
        format!(
            r#"<r xmlns:ram="{RAM}">{}</r>"#,
            "<ram:L><ram:A>1</ram:A></ram:L>".repeat(items)
        )
    };

    assert_eq!(
        Backend::Accumulators.peak_nodes(&schema, &xml(100))?,
        Backend::Accumulators.peak_nodes(&schema, &xml(10))?
    );
    check(
        &schema,
        &xml(2),
        &[
            ok(0, 0, 0, "/r[1]/ram:L[1]", true),
            ok(0, 0, 0, "/r[1]/ram:L[2]", true),
        ],
    )
}

#[test]
fn a_leaf_guarded_context_keeps_no_line() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![SchRule::new(
        "//*[not(*) and not(normalize-space())]",
        &[],
        &["false()"],
    )]]);
    let xml = |lines: usize| format!("<r>{}</r>", "<l><a>1</a><b/><c> </c></l>".repeat(lines));

    for backend in [Backend::Projection, Backend::Accumulators] {
        assert_eq!(
            backend.peak_nodes(&schema, &xml(100))?,
            backend.peak_nodes(&schema, &xml(10))?,
            "{backend:?}"
        );
    }

    Ok(())
}

#[test]
fn a_leaf_guard_adds_no_hold_to_lines_another_rule_holds() -> Result<(), Box<dyn Error>> {
    let holder = || vec![SchRule::new("/r", &[], &["count(l[v]) >= 0"])];
    let guard = || {
        vec![SchRule::new(
            "//*[not(*) and not(normalize-space())]",
            &[],
            &["true()"],
        )]
    };
    let xml = |lines: usize| format!("<r>{}</r>", "<l><a><id>1</id></a><v/></l>".repeat(lines));
    let growth = |groups: Vec<Vec<SchRule>>| -> Result<Option<usize>, Box<dyn Error>> {
        let schema = schema(groups);
        let few = Backend::Projection.peak_nodes(&schema, &xml(10))?;
        let many = Backend::Projection.peak_nodes(&schema, &xml(100))?;

        Ok(many.zip(few).and_then(|(many, few)| many.checked_sub(few)))
    };

    assert_eq!(growth(vec![holder(), guard()])?, growth(vec![holder()])?);

    Ok(())
}

#[test]
fn losing_rules_of_a_group_discard_their_accumulators() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![
        SchRule::new("//l[../rate]", &[], &["count(v) = 2"]),
        SchRule::new("//l", &[], &["count(v) = 1"]),
    ]]);

    check(
        &schema,
        D1,
        &[
            ok(0, 0, 0, "/r[1]/l[1]", true),
            ok(0, 0, 0, "/r[1]/l[2]", false),
            ok(0, 0, 0, "/r[1]/l[3]", false),
            ok(0, 1, 0, "/r[1]/s[1]/l[1]", true),
        ],
    )
}

#[test]
fn host_calls_give_the_oracle_results() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![SchRule::new(
        "//line",
        &[],
        &["count(document('x')//enumeration) > 1"],
    )]]);

    check(
        &schema,
        "<doc><line/></doc>",
        &[ok(0, 0, 0, "/doc[1]/line[1]", true)],
    )
}

/// Document of the tests below: lines with a `c`, with nothing and with a `v`.
const LINES: &str = "<r><l><c>0</c></l><l/><l><v/></l></r>";

/// Tests whose result has one item per line, so every line must stay, also those without a need.
const PER_FOCUS_ITEM: &[(&str, &str, Result<bool, &str>)] = &[
    (LINES, "count(l/string(c)) = 3", Ok(true)),
    (LINES, "count(l/1) = 3", Ok(true)),
    (LINES, "string-join(l/string(c), ',') = '0,,'", Ok(true)),
    (LINES, "count(l/position()) = 3", Ok(true)),
    (LINES, "l/(c = '1')", Err("FORG0006")),
    (
        "<r><a><l><c>0</c></l><l/></a></r>",
        "count(a[l/(c = '1')]) = 0",
        Err("FORG0006"),
    ),
    (LINES, "count(l/c/..) = 1", Ok(true)),
    (LINES, "count(l/c/ancestor::r) = 1", Ok(true)),
    (TEXTS, "count(l/text()/..) = 1", Ok(true)),
    (TEXTS, "count(l/text()/parent::*) = 1", Ok(true)),
    (
        "<r><l><c>z</c></l></r>",
        "count(l/c/text()/../..) = 1",
        Ok(true),
    ),
];

/// Document with text in only one of its two lines.
const TEXTS: &str = r#"<r><l x="1">a<c>1</c>b</l><l/></r>"#;

#[test]
fn a_path_tail_with_one_item_per_node_keeps_the_nodes_without_a_need() -> Result<(), Box<dyn Error>>
{
    for (xml, test, expected) in PER_FOCUS_ITEM {
        let schema = schema(vec![vec![SchRule::new("/r", &[], &[test])]]);
        let expected = match expected {
            Ok(value) => ok(0, 0, 0, "/r[1]", *value),
            Err(code) => err(0, 0, 0, "/r[1]", code),
        };

        check(&schema, xml, &[expected]).map_err(|error| format!("{test}: {error}"))?;
    }

    Ok(())
}

/// Document of the axis matrix: text only in the first `a`, an empty `b` between two texts,
/// attributes on empty elements and siblings without children.
const AXES: &str = r#"<r><a x="1">t<b/>u</a><a/><a x="2"/><e/></r>"#;

/// Paths from `/r` that go up (`..`, `parent`, `ancestor`, `ancestor-or-self`) or stay (`self`,
/// `.`) from every kind of node, one and two steps up, with the number of nodes they select.
/// `self::*` is only tried directly on the start, not as a follow-up step.
const AXIS_COUNTS: &[(&str, usize)] = &[
    ("./..", 1),
    ("./../..", 0),
    ("./parent::*", 0),
    ("./parent::*/parent::*", 0),
    ("./parent::node()", 1),
    ("./parent::node()/parent::node()", 0),
    ("./parent::a", 0),
    ("./parent::a/parent::a", 0),
    ("./ancestor::*", 0),
    ("./ancestor::*/ancestor::*", 0),
    ("./ancestor::node()", 1),
    ("./ancestor::node()/ancestor::node()", 0),
    ("./ancestor-or-self::*", 1),
    ("./ancestor-or-self::*/ancestor-or-self::*", 1),
    ("./ancestor-or-self::node()", 2),
    ("./ancestor-or-self::node()/ancestor-or-self::node()", 2),
    ("./self::node()", 1),
    ("./self::node()/self::node()", 1),
    ("./self::*", 1),
    ("./../self::node()", 1),
    ("./../.", 1),
    ("./../../.", 0),
    ("./parent::*/self::node()", 0),
    ("./parent::*/.", 0),
    ("./parent::*/parent::*/.", 0),
    ("./parent::node()/self::node()", 1),
    ("./parent::node()/.", 1),
    ("./parent::node()/parent::node()/.", 0),
    ("./parent::a/self::node()", 0),
    ("./parent::a/.", 0),
    ("./parent::a/parent::a/.", 0),
    ("./ancestor::*/self::node()", 0),
    ("./ancestor::*/.", 0),
    ("./ancestor::*/ancestor::*/.", 0),
    ("./ancestor::node()/self::node()", 1),
    ("./ancestor::node()/.", 1),
    ("./ancestor::node()/ancestor::node()/.", 0),
    ("./ancestor-or-self::*/self::node()", 1),
    ("./ancestor-or-self::*/.", 1),
    ("./ancestor-or-self::*/ancestor-or-self::*/.", 1),
    ("./ancestor-or-self::node()/self::node()", 2),
    ("./ancestor-or-self::node()/.", 2),
    ("./ancestor-or-self::node()/ancestor-or-self::node()/.", 2),
    ("a/..", 1),
    ("a/../..", 1),
    ("a/parent::*", 1),
    ("a/parent::*/parent::*", 0),
    ("a/parent::node()", 1),
    ("a/parent::node()/parent::node()", 1),
    ("a/parent::a", 0),
    ("a/parent::a/parent::a", 0),
    ("a/ancestor::*", 1),
    ("a/ancestor::*/ancestor::*", 0),
    ("a/ancestor::node()", 2),
    ("a/ancestor::node()/ancestor::node()", 1),
    ("a/ancestor-or-self::*", 4),
    ("a/ancestor-or-self::*/ancestor-or-self::*", 4),
    ("a/ancestor-or-self::node()", 5),
    ("a/ancestor-or-self::node()/ancestor-or-self::node()", 5),
    ("a/self::node()", 3),
    ("a/self::node()/self::node()", 3),
    ("a/self::*", 3),
    ("a/../self::node()", 1),
    ("a/../.", 1),
    ("a/../../.", 1),
    ("a/parent::*/self::node()", 1),
    ("a/parent::*/.", 1),
    ("a/parent::*/parent::*/.", 0),
    ("a/parent::node()/self::node()", 1),
    ("a/parent::node()/.", 1),
    ("a/parent::node()/parent::node()/.", 1),
    ("a/parent::a/self::node()", 0),
    ("a/parent::a/.", 0),
    ("a/parent::a/parent::a/.", 0),
    ("a/ancestor::*/self::node()", 1),
    ("a/ancestor::*/.", 1),
    ("a/ancestor::*/ancestor::*/.", 0),
    ("a/ancestor::node()/self::node()", 2),
    ("a/ancestor::node()/.", 2),
    ("a/ancestor::node()/ancestor::node()/.", 1),
    ("a/ancestor-or-self::*/self::node()", 4),
    ("a/ancestor-or-self::*/.", 4),
    ("a/ancestor-or-self::*/ancestor-or-self::*/.", 4),
    ("a/ancestor-or-self::node()/self::node()", 5),
    ("a/ancestor-or-self::node()/.", 5),
    ("a/ancestor-or-self::node()/ancestor-or-self::node()/.", 5),
    ("a/b/..", 1),
    ("a/b/../..", 1),
    ("a/b/parent::*", 1),
    ("a/b/parent::*/parent::*", 1),
    ("a/b/parent::node()", 1),
    ("a/b/parent::node()/parent::node()", 1),
    ("a/b/parent::a", 1),
    ("a/b/parent::a/parent::a", 0),
    ("a/b/ancestor::*", 2),
    ("a/b/ancestor::*/ancestor::*", 1),
    ("a/b/ancestor::node()", 3),
    ("a/b/ancestor::node()/ancestor::node()", 2),
    ("a/b/ancestor-or-self::*", 3),
    ("a/b/ancestor-or-self::*/ancestor-or-self::*", 3),
    ("a/b/ancestor-or-self::node()", 4),
    ("a/b/ancestor-or-self::node()/ancestor-or-self::node()", 4),
    ("a/b/self::node()", 1),
    ("a/b/self::node()/self::node()", 1),
    ("a/b/self::*", 1),
    ("a/b/../self::node()", 1),
    ("a/b/../.", 1),
    ("a/b/../../.", 1),
    ("a/b/parent::*/self::node()", 1),
    ("a/b/parent::*/.", 1),
    ("a/b/parent::*/parent::*/.", 1),
    ("a/b/parent::node()/self::node()", 1),
    ("a/b/parent::node()/.", 1),
    ("a/b/parent::node()/parent::node()/.", 1),
    ("a/b/parent::a/self::node()", 1),
    ("a/b/parent::a/.", 1),
    ("a/b/parent::a/parent::a/.", 0),
    ("a/b/ancestor::*/self::node()", 2),
    ("a/b/ancestor::*/.", 2),
    ("a/b/ancestor::*/ancestor::*/.", 1),
    ("a/b/ancestor::node()/self::node()", 3),
    ("a/b/ancestor::node()/.", 3),
    ("a/b/ancestor::node()/ancestor::node()/.", 2),
    ("a/b/ancestor-or-self::*/self::node()", 3),
    ("a/b/ancestor-or-self::*/.", 3),
    ("a/b/ancestor-or-self::*/ancestor-or-self::*/.", 3),
    ("a/b/ancestor-or-self::node()/self::node()", 4),
    ("a/b/ancestor-or-self::node()/.", 4),
    ("a/b/ancestor-or-self::node()/ancestor-or-self::node()/.", 4),
    ("a/text()/..", 1),
    ("a/text()/../..", 1),
    ("a/text()/parent::*", 1),
    ("a/text()/parent::*/parent::*", 1),
    ("a/text()/parent::node()", 1),
    ("a/text()/parent::node()/parent::node()", 1),
    ("a/text()/parent::a", 1),
    ("a/text()/parent::a/parent::a", 0),
    ("a/text()/ancestor::*", 2),
    ("a/text()/ancestor::*/ancestor::*", 1),
    ("a/text()/ancestor::node()", 3),
    ("a/text()/ancestor::node()/ancestor::node()", 2),
    ("a/text()/ancestor-or-self::*", 2),
    ("a/text()/ancestor-or-self::*/ancestor-or-self::*", 2),
    ("a/text()/ancestor-or-self::node()", 5),
    (
        "a/text()/ancestor-or-self::node()/ancestor-or-self::node()",
        5,
    ),
    ("a/text()/self::node()", 2),
    ("a/text()/self::node()/self::node()", 2),
    ("a/text()/self::*", 0),
    ("a/text()/../self::node()", 1),
    ("a/text()/../.", 1),
    ("a/text()/../../.", 1),
    ("a/text()/parent::*/self::node()", 1),
    ("a/text()/parent::*/.", 1),
    ("a/text()/parent::*/parent::*/.", 1),
    ("a/text()/parent::node()/self::node()", 1),
    ("a/text()/parent::node()/.", 1),
    ("a/text()/parent::node()/parent::node()/.", 1),
    ("a/text()/parent::a/self::node()", 1),
    ("a/text()/parent::a/.", 1),
    ("a/text()/parent::a/parent::a/.", 0),
    ("a/text()/ancestor::*/self::node()", 2),
    ("a/text()/ancestor::*/.", 2),
    ("a/text()/ancestor::*/ancestor::*/.", 1),
    ("a/text()/ancestor::node()/self::node()", 3),
    ("a/text()/ancestor::node()/.", 3),
    ("a/text()/ancestor::node()/ancestor::node()/.", 2),
    ("a/text()/ancestor-or-self::*/self::node()", 2),
    ("a/text()/ancestor-or-self::*/.", 2),
    ("a/text()/ancestor-or-self::*/ancestor-or-self::*/.", 2),
    ("a/text()/ancestor-or-self::node()/self::node()", 5),
    ("a/text()/ancestor-or-self::node()/.", 5),
    (
        "a/text()/ancestor-or-self::node()/ancestor-or-self::node()/.",
        5,
    ),
    ("a/@x/..", 2),
    ("a/@x/../..", 1),
    ("a/@x/parent::*", 2),
    ("a/@x/parent::*/parent::*", 1),
    ("a/@x/parent::node()", 2),
    ("a/@x/parent::node()/parent::node()", 1),
    ("a/@x/parent::a", 2),
    ("a/@x/parent::a/parent::a", 0),
    ("a/@x/ancestor::*", 3),
    ("a/@x/ancestor::*/ancestor::*", 1),
    ("a/@x/ancestor::node()", 4),
    ("a/@x/ancestor::node()/ancestor::node()", 2),
    ("a/@x/ancestor-or-self::*", 3),
    ("a/@x/ancestor-or-self::*/ancestor-or-self::*", 3),
    ("a/@x/ancestor-or-self::node()", 6),
    ("a/@x/ancestor-or-self::node()/ancestor-or-self::node()", 6),
    ("a/@x/self::node()", 2),
    ("a/@x/self::node()/self::node()", 2),
    ("a/@x/self::*", 0),
    ("a/@x/../self::node()", 2),
    ("a/@x/../.", 2),
    ("a/@x/../../.", 1),
    ("a/@x/parent::*/self::node()", 2),
    ("a/@x/parent::*/.", 2),
    ("a/@x/parent::*/parent::*/.", 1),
    ("a/@x/parent::node()/self::node()", 2),
    ("a/@x/parent::node()/.", 2),
    ("a/@x/parent::node()/parent::node()/.", 1),
    ("a/@x/parent::a/self::node()", 2),
    ("a/@x/parent::a/.", 2),
    ("a/@x/parent::a/parent::a/.", 0),
    ("a/@x/ancestor::*/self::node()", 3),
    ("a/@x/ancestor::*/.", 3),
    ("a/@x/ancestor::*/ancestor::*/.", 1),
    ("a/@x/ancestor::node()/self::node()", 4),
    ("a/@x/ancestor::node()/.", 4),
    ("a/@x/ancestor::node()/ancestor::node()/.", 2),
    ("a/@x/ancestor-or-self::*/self::node()", 3),
    ("a/@x/ancestor-or-self::*/.", 3),
    ("a/@x/ancestor-or-self::*/ancestor-or-self::*/.", 3),
    ("a/@x/ancestor-or-self::node()/self::node()", 6),
    ("a/@x/ancestor-or-self::node()/.", 6),
    (
        "a/@x/ancestor-or-self::node()/ancestor-or-self::node()/.",
        6,
    ),
    ("../..", 0),
    ("../../..", 0),
    ("../parent::*", 0),
    ("../parent::*/parent::*", 0),
    ("../parent::node()", 0),
    ("../parent::node()/parent::node()", 0),
    ("../parent::a", 0),
    ("../parent::a/parent::a", 0),
    ("../ancestor::*", 0),
    ("../ancestor::*/ancestor::*", 0),
    ("../ancestor::node()", 0),
    ("../ancestor::node()/ancestor::node()", 0),
    ("../ancestor-or-self::*", 0),
    ("../ancestor-or-self::*/ancestor-or-self::*", 0),
    ("../ancestor-or-self::node()", 1),
    ("../ancestor-or-self::node()/ancestor-or-self::node()", 1),
    ("../self::node()", 1),
    ("../self::node()/self::node()", 1),
    ("../self::*", 0),
    ("../../self::node()", 0),
    ("../../.", 0),
    ("../../../.", 0),
    ("../parent::*/self::node()", 0),
    ("../parent::*/.", 0),
    ("../parent::*/parent::*/.", 0),
    ("../parent::node()/self::node()", 0),
    ("../parent::node()/.", 0),
    ("../parent::node()/parent::node()/.", 0),
    ("../parent::a/self::node()", 0),
    ("../parent::a/.", 0),
    ("../parent::a/parent::a/.", 0),
    ("../ancestor::*/self::node()", 0),
    ("../ancestor::*/.", 0),
    ("../ancestor::*/ancestor::*/.", 0),
    ("../ancestor::node()/self::node()", 0),
    ("../ancestor::node()/.", 0),
    ("../ancestor::node()/ancestor::node()/.", 0),
    ("../ancestor-or-self::*/self::node()", 0),
    ("../ancestor-or-self::*/.", 0),
    ("../ancestor-or-self::*/ancestor-or-self::*/.", 0),
    ("../ancestor-or-self::node()/self::node()", 1),
    ("../ancestor-or-self::node()/.", 1),
    ("../ancestor-or-self::node()/ancestor-or-self::node()/.", 1),
];

#[test]
fn the_axes_going_up_select_the_same_nodes_from_every_kind_of_node() -> Result<(), Box<dyn Error>> {
    for (path, count) in AXIS_COUNTS {
        let test = format!("count({path}) = {count}");
        let schema = schema(vec![vec![SchRule::new("/r", &[], &[&test])]]);

        check(&schema, AXES, &[ok(0, 0, 0, "/r[1]", true)])
            .map_err(|error| format!("{test}: {error}"))?;
    }

    Ok(())
}
