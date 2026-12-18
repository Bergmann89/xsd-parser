use std::error::Error;

use quick_xml::errors::{Error as QuickXmlError, IllFormedError};
use quick_xml::events::Event;
use quick_xml::Reader;
use xsd_parser::models::meta::SchematronMeta;
use xsd_parser_runtime::document::BuildError;
use xsd_parser_runtime::quick_xml::validator::{
    RuleGroup, RuleId, RuleResult, RuleSet, RuleStream,
};
use xsd_parser_runtime::xml::{DateTime, DateTimeKind, OperationError};
use xsd_parser_xpath::stream::ProjectionClass;

use crate::utils::validator::{
    backend::{check, Backend, Outcome},
    schematron::{schema, SchRule, RAM, RSM},
    {rule, run},
};

use super::differential::GENERAL;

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
            Outcome::ok(0, 0, 0, "/rsm:I[1]/ram:L[1]", true),
            Outcome::ok(0, 0, 1, "/rsm:I[1]/ram:L[1]", true),
            Outcome::err(0, 0, 0, "/rsm:I[1]/ram:L[2]", "FORG0001"),
            Outcome::err(0, 0, 1, "/rsm:I[1]/ram:L[2]", "FORG0001"),
            Outcome::ok(0, 0, 0, "/rsm:I[1]/ram:L[3]", false),
            Outcome::ok(0, 0, 1, "/rsm:I[1]/ram:L[3]", false),
        ],
    )
}

#[test]
fn the_implicit_time_zone_is_a_setting_of_the_stream() -> Result<(), Box<dyn Error>> {
    let set = RuleSet::new(vec![RuleGroup::new(vec![rule(
        "//ram:L",
        &["xs:dateTime('2024-03-01T10:00:00') eq xs:dateTime('2024-03-01T15:00:00Z')"],
    )])]);
    let xml = format!(r#"<rsm:I xmlns:rsm="{RSM}" xmlns:ram="{RAM}"><ram:L/></rsm:I>"#);
    let mut outcomes = Vec::new();
    for minutes in [0, -300] {
        let mut stream =
            RuleStream::new(&set, None, Vec::<RuleResult>::new()).implicit_timezone(minutes)?;
        let mut reader = Reader::from_str(&xml);
        loop {
            match reader.read_event()? {
                Event::Eof => break,
                event => stream.event(&event)?,
            }
        }
        outcomes.push(stream.finish()?);
    }

    assert_eq!(outcomes[0][0].3, Ok(false));
    assert_eq!(outcomes[1][0].3, Ok(true));
    let stream = RuleStream::new(&set, None, Vec::<RuleResult>::new());
    assert_eq!(
        stream.implicit_timezone(841).err(),
        Some(OperationError::InvalidTimeZone)
    );

    Ok(())
}

#[test]
fn the_current_time_is_a_setting_of_the_stream() -> Result<(), Box<dyn Error>> {
    let set = RuleSet::new(vec![RuleGroup::new(vec![rule(
        "//ram:L",
        &[
            "current-date() eq xs:date('2024-03-01-05:00')",
            "current-dateTime() eq xs:dateTime('2024-03-02T02:30:00Z')",
        ],
    )])]);
    let xml = format!(r#"<rsm:I xmlns:rsm="{RSM}" xmlns:ram="{RAM}"><ram:L/></rsm:I>"#);
    let now = DateTime::parse(DateTimeKind::DateTime, "2024-03-02T02:30:00Z")?;
    let mut stream = RuleStream::new(&set, None, Vec::<RuleResult>::new())
        .implicit_timezone(-300)?
        .current_date_time(now)?;
    let mut reader = Reader::from_str(&xml);
    loop {
        match reader.read_event()? {
            Event::Eof => break,
            event => stream.event(&event)?,
        }
    }
    let outcomes: Vec<_> = stream
        .finish()?
        .into_iter()
        .map(|result| result.3)
        .collect();

    assert_eq!(outcomes, [Ok(true), Ok(true)]);
    let date = DateTime::parse(DateTimeKind::Date, "2024-03-01")?;
    let stream = RuleStream::new(&set, None, Vec::<RuleResult>::new());
    assert_eq!(
        stream.current_date_time(date).err(),
        Some(OperationError::WrongKind)
    );

    Ok(())
}

#[test]
fn a_context_test_releases_its_nodes_before_a_document_test_of_the_same_rule(
) -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![SchRule::new(
        "//ram:L",
        &[],
        &["ram:A = 1", "/r/ram:K = 'x'"],
    )]]);
    // Only the context element of each line stays until the document end, its `A` goes at the
    // line's close: one node per line, not three (L, A, text).
    let many = Backend::Projection.peak_nodes(&schema, &lines_and_key(100))?;
    let few = Backend::Projection.peak_nodes(&schema, &lines_and_key(10))?;

    assert_eq!(many.zip(few).map(|(a, b)| a - b), Some(90));

    check(
        &schema,
        &lines_and_key(2),
        &[
            Outcome::ok(0, 0, 0, "/r[1]/ram:L[1]", true),
            Outcome::ok(0, 0, 1, "/r[1]/ram:L[1]", true),
            Outcome::ok(0, 0, 0, "/r[1]/ram:L[2]", true),
            Outcome::ok(0, 0, 1, "/r[1]/ram:L[2]", true),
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
fn malformed_xml_is_an_error_and_eval_errors_are_not() -> Result<(), Box<dyn Error>> {
    let set = RuleSet::new(vec![RuleGroup::new(vec![rule("//a", &["true()"])])]);

    assert!(matches!(
        rejected(&set, "<r><a></r>")?.downcast_ref::<QuickXmlError>(),
        Some(QuickXmlError::IllFormed(
            IllFormedError::MismatchedEndTag { .. }
        ))
    ));
    assert!(matches!(
        rejected(&set, "<r><u:a/></r>")?.downcast_ref::<BuildError>(),
        Some(BuildError::UnknownPrefix(prefix)) if prefix == "u"
    ));
    assert!(matches!(
        rejected(&set, "<r/><r/>")?.downcast_ref::<BuildError>(),
        Some(BuildError::MultipleRoots)
    ));

    let failing = RuleSet::new(vec![RuleGroup::new(vec![rule(
        "//a",
        &["xs:integer('x')"],
    )])]);
    let results = run(&failing, "<r><a/></r>")?;

    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].3.as_ref().map_err(|error| error.code),
        Err("FORG0001")
    );

    Ok(())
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
            Outcome::ok(0, 0, 0, "/r[1]/ram:S[1]/ram:T[1]", true),
            Outcome::ok(0, 1, 0, "/r[1]/ram:S[1]/ram:T[2]", true),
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
            Outcome::ok(0, 0, 0, "/r[1]/ram:M[1]", true),
            Outcome::ok(1, 0, 0, "/r[1]/ram:L[1]", true),
            Outcome::ok(1, 0, 0, "/r[1]/ram:L[2]", false),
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
            Outcome::ok(0, 0, 0, "/r[1]/ram:S[1]/ram:T[1]", true),
            Outcome::ok(1, 0, 0, "/r[1]/ram:S[1]/ram:T[1]", true),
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
        &[Outcome::ok(0, 1, 0, "/r[1]/ram:S[1]/ram:T[1]", true)],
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
            Outcome::ok(0, 0, 0, "/r[1]/ram:A[1]", true),
            Outcome::ok(0, 0, 1, "/r[1]/ram:A[1]", true),
            Outcome::err(0, 0, 0, "/r[1]/ram:A[2]", "FORG0001"),
            Outcome::err(0, 0, 1, "/r[1]/ram:A[2]", "FORG0001"),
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
            Outcome::ok(0, 0, 0, "/doc[1]/line[1]", true),
            Outcome::ok(0, 0, 0, "/doc[1]/line[2]", false),
            Outcome::ok(0, 0, 0, "/doc[1]/line[3]", true),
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

    assert_eq!(
        Backend::Accumulators.peak_nodes(&schema, &lines(100))?,
        Backend::Accumulators.peak_nodes(&schema, &lines(10))?
    );

    check(
        &schema,
        &lines(2),
        &[
            Outcome::ok(0, 0, 0, "/r[1]/ram:L[1]", true),
            Outcome::ok(0, 0, 0, "/r[1]/ram:L[2]", true),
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

    for backend in [Backend::Projection, Backend::Accumulators] {
        assert_eq!(
            backend.peak_nodes(&schema, &leaf_lines(100))?,
            backend.peak_nodes(&schema, &leaf_lines(10))?,
            "{backend:?}"
        );
    }

    Ok(())
}

#[test]
fn a_leaf_guard_adds_no_hold_to_lines_another_rule_holds() -> Result<(), Box<dyn Error>> {
    assert_eq!(
        line_growth(vec![holder(), guard()])?,
        line_growth(vec![holder()])?
    );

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
        GENERAL,
        &[
            Outcome::ok(0, 0, 0, "/r[1]/l[1]", true),
            Outcome::ok(0, 0, 0, "/r[1]/l[2]", false),
            Outcome::ok(0, 0, 0, "/r[1]/l[3]", false),
            Outcome::ok(0, 1, 0, "/r[1]/s[1]/l[1]", true),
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
        &[Outcome::ok(0, 0, 0, "/doc[1]/line[1]", true)],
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
            Ok(value) => Outcome::ok(0, 0, 0, "/r[1]", *value),
            Err(code) => Outcome::err(0, 0, 0, "/r[1]", code),
        };

        check(&schema, xml, &[expected]).map_err(|error| format!("{test}: {error}"))?;
    }

    Ok(())
}

/// Document of the axis paths: text only in the first `a`, an empty `b` between two texts,
/// attributes on empty elements and siblings without children.
const AXES: &str = r#"<r><a x="1">t<b/>u</a><a/><a x="2"/><e/></r>"#;

/// Start paths from `/r`, one for every kind of node an up step can come from: the context, an
/// element, an empty one, a text node, an attribute and the document node.
const AXIS_STARTS: [&str; 6] = [".", "a", "a/b", "a/text()", "a/@x", ".."];

/// Steps that go up or stay, tried alone after every start.
const AXIS_STEPS: [&str; 11] = [
    "..",
    "parent::*",
    "parent::node()",
    "parent::a",
    "ancestor::*",
    "ancestor::node()",
    "ancestor-or-self::*",
    "ancestor-or-self::node()",
    "self::node()",
    "self::*",
    ".",
];

/// Steps tried in pairs after every start.
const AXIS_PAIR_STEPS: [&str; 6] = [
    "..",
    "parent::a",
    "ancestor::node()",
    "ancestor-or-self::*",
    "self::node()",
    ".",
];

/// Paths with the number of nodes the oracle has to select, one per kind of start.
const AXIS_COUNTS: [(&str, usize); 6] = [
    ("./ancestor-or-self::node()", 2),
    ("a/b/parent::a", 1),
    ("a/text()/ancestor-or-self::node()", 5),
    ("a/text()/self::*", 0),
    ("a/@x/ancestor::node()", 4),
    ("../ancestor-or-self::node()", 1),
];

#[test]
fn the_axes_going_up_select_the_same_nodes_from_every_kind_of_node() -> Result<(), Box<dyn Error>> {
    for (path, count) in AXIS_COUNTS {
        let test = format!("count({path}) = {count}");
        let schema = schema(vec![vec![SchRule::new("/r", &[], &[&test])]]);

        check(&schema, AXES, &[Outcome::ok(0, 0, 0, "/r[1]", true)])?;
    }

    for start in AXIS_STARTS {
        let singles = AXIS_STEPS.iter().map(|step| format!("{start}/{step}"));
        let pairs = AXIS_PAIR_STEPS.iter().flat_map(|first| {
            AXIS_PAIR_STEPS
                .iter()
                .map(move |second| format!("{start}/{first}/{second}"))
        });
        for path in singles.chain(pairs) {
            let schema = axis_schema(&path);
            let oracle = Backend::Oracle.run(&schema, AXES)?;

            assert_eq!(
                oracle
                    .iter()
                    .filter(|outcome| outcome.result == Ok(true))
                    .count(),
                1,
                "{path}"
            );
            for backend in [Backend::Projection, Backend::Accumulators] {
                assert_eq!(backend.run(&schema, AXES)?, oracle, "{path} {backend:?}");
            }
        }
    }

    Ok(())
}

/// A rule on `/r` whose test number `n` is `count(path) = n`, for `n` up to 7, more than any path selects in [`AXES`].
fn axis_schema(path: &str) -> SchematronMeta {
    let tests: Vec<String> = (0..=7).map(|n| format!("count({path}) = {n}")).collect();
    let tests: Vec<&str> = tests.iter().map(String::as_str).collect();

    schema(vec![vec![SchRule::new("/r", &[], &tests)]])
}

/// The error `set` gives on `xml`.
fn rejected(set: &RuleSet, xml: &str) -> Result<Box<dyn Error>, Box<dyn Error>> {
    run(set, xml)
        .err()
        .ok_or_else(|| "the input is accepted".into())
}

fn lines_and_key(items: usize) -> String {
    format!(
        r#"<r xmlns:ram="{RAM}">{}<ram:K>x</ram:K></r>"#,
        "<ram:L><ram:A>1</ram:A></ram:L>".repeat(items)
    )
}

fn lines(items: usize) -> String {
    format!(
        r#"<r xmlns:ram="{RAM}">{}</r>"#,
        "<ram:L><ram:A>1</ram:A></ram:L>".repeat(items)
    )
}

fn leaf_lines(lines: usize) -> String {
    format!("<r>{}</r>", "<l><a>1</a><b/><c> </c></l>".repeat(lines))
}

fn holder() -> Vec<SchRule> {
    vec![SchRule::new("/r", &[], &["count(l[v]) >= 0"])]
}

fn guard() -> Vec<SchRule> {
    vec![SchRule::new(
        "//*[not(*) and not(normalize-space())]",
        &[],
        &["true()"],
    )]
}

fn held_lines(lines: usize) -> String {
    format!("<r>{}</r>", "<l><a><id>1</id></a><v/></l>".repeat(lines))
}

fn line_growth(groups: Vec<Vec<SchRule>>) -> Result<Option<usize>, Box<dyn Error>> {
    let schema = schema(groups);
    let few = Backend::Projection.peak_nodes(&schema, &held_lines(10))?;
    let many = Backend::Projection.peak_nodes(&schema, &held_lines(100))?;

    Ok(many.zip(few).and_then(|(many, few)| many.checked_sub(few)))
}
