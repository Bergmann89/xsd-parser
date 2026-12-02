use std::error::Error;

use xsd_parser_types::quick_xml::validator::{RuleGroup, RuleId, RuleSet};
use xsd_parser_xpath::stream::ProjectionClass;
use xsd_parser_xpath::EvalError;

use super::utils::{rule, rule_with_lets, run, run_with, RAM, RESOLVER, RSM};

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
    let set = RuleSet::new(vec![RuleGroup::new(vec![rule(
        "//ram:L",
        &["ram:A > 1", "xs:decimal(ram:A)"],
    )])]);
    let xml = format!(
        r#"<rsm:I xmlns:rsm="{RSM}" xmlns:ram="{RAM}"><ram:L><ram:A>2</ram:A></ram:L><ram:X/><ram:L><ram:A>x</ram:A></ram:L><ram:L/></rsm:I>"#
    );
    let results: Vec<_> = run(&set, &xml)?
        .into_iter()
        .map(|(id, test, location, outcome)| (id, test, location, outcome.map_err(|e| e.code)))
        .collect();
    let r = RuleId { group: 0, rule: 0 };

    assert_eq!(
        results,
        [
            (r, 0, "/rsm:I[1]/ram:L[1]".to_owned(), Ok(true)),
            (r, 1, "/rsm:I[1]/ram:L[1]".to_owned(), Ok(true)),
            (r, 0, "/rsm:I[1]/ram:L[2]".to_owned(), Err("FORG0001")),
            (r, 1, "/rsm:I[1]/ram:L[2]".to_owned(), Err("FORG0001")),
            (r, 0, "/rsm:I[1]/ram:L[3]".to_owned(), Ok(false)),
            (r, 1, "/rsm:I[1]/ram:L[3]".to_owned(), Ok(false)),
        ]
    );

    Ok(())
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
    let set = RuleSet::new(vec![RuleGroup::new(vec![
        rule("//ram:T[@c = ../../ram:C]", &["'first'"]),
        rule("//ram:T", &["'second'"]),
    ])]);
    let xml = format!(
        r#"<r xmlns:ram="{RAM}"><ram:S><ram:T c="EUR"/><ram:T c="USD"/></ram:S><ram:C>EUR</ram:C></r>"#
    );
    let winners: Vec<(usize, String)> = run(&set, &xml)?
        .into_iter()
        .map(|(id, _, location, _)| (id.rule, location))
        .collect();

    assert_eq!(
        winners,
        [
            (0, "/r[1]/ram:S[1]/ram:T[1]".to_owned()),
            (1, "/r[1]/ram:S[1]/ram:T[2]".to_owned())
        ]
    );

    Ok(())
}

#[test]
fn ancestor_and_document_anchored_tests_see_later_nodes() -> Result<(), Box<dyn Error>> {
    let set = RuleSet::new(vec![
        RuleGroup::new(vec![rule(
            "//ram:M",
            &["xs:decimal(ram:T) = sum(../ram:L/ram:A)"],
        )]),
        RuleGroup::new(vec![rule("//ram:L", &["ram:A/@c = /r/ram:K"])]),
    ]);
    let xml = format!(
        r#"<r xmlns:ram="{RAM}"><ram:L><ram:A c="E">1</ram:A></ram:L><ram:L><ram:A c="X">2</ram:A></ram:L><ram:M><ram:T>3</ram:T></ram:M><ram:K>E</ram:K></r>"#
    );
    let outcomes: Vec<(usize, Result<bool, EvalError>)> = run(&set, &xml)?
        .into_iter()
        .map(|(id, _, _, outcome)| (id.group, outcome))
        .collect();

    // the document root closes before the end of the document, so the group 0 test comes first
    assert_eq!(outcomes, [(0, Ok(true)), (1, Ok(true)), (1, Ok(false))]);

    Ok(())
}

#[test]
fn an_element_deferred_in_one_group_survives_the_release_by_another() -> Result<(), Box<dyn Error>>
{
    let set = RuleSet::new(vec![
        RuleGroup::new(vec![rule("//ram:T", &["ram:V = 1"])]),
        RuleGroup::new(vec![rule("//ram:T[../../ram:F = 'y']", &["ram:V = 1"])]),
    ]);
    let xml = format!(
        r#"<r xmlns:ram="{RAM}"><ram:S><ram:T><ram:V>1</ram:V></ram:T></ram:S><ram:F>y</ram:F></r>"#
    );
    let outcomes: Vec<_> = run(&set, &xml)?
        .into_iter()
        .map(|(id, _, _, outcome)| (id.group, outcome))
        .collect();

    assert_eq!(outcomes, [(0, Ok(true)), (1, Ok(true))]);

    Ok(())
}

#[test]
fn a_deferred_earlier_rule_keeps_the_nodes_of_the_later_rule_alive() -> Result<(), Box<dyn Error>> {
    let set = RuleSet::new(vec![RuleGroup::new(vec![
        rule("//ram:T[../../ram:C]", &["true()"]),
        rule("//ram:T", &["../ram:X = 1"]),
    ])]);
    let xml = format!(r#"<r xmlns:ram="{RAM}"><ram:S><ram:T/><ram:X>1</ram:X></ram:S></r>"#);
    let outcomes: Vec<_> = run(&set, &xml)?
        .into_iter()
        .map(|(id, _, _, outcome)| (id.rule, outcome))
        .collect();

    assert_eq!(outcomes, [(1, Ok(true))]);

    Ok(())
}

#[test]
fn lets_feed_the_tests_and_their_errors_become_outcomes() -> Result<(), Box<dyn Error>> {
    let set = RuleSet::new(vec![RuleGroup::new(vec![rule_with_lets(
        "//ram:A",
        &[("v", "@u"), ("w", "xs:integer(.)")],
        &["$v = 'x'", "$w = 2"],
    )])]);
    let xml = format!(r#"<r xmlns:ram="{RAM}"><ram:A u="x">2</ram:A><ram:A u="y">z</ram:A></r>"#);
    let outcomes: Vec<_> = run(&set, &xml)?
        .into_iter()
        .map(|(_, test, _, outcome)| (test, outcome.map_err(|e| e.code)))
        .collect();

    assert_eq!(
        outcomes,
        [
            (0, Ok(true)),
            (1, Ok(true)),
            (0, Err("FORG0001")),
            (1, Err("FORG0001"))
        ]
    );

    Ok(())
}

#[test]
fn a_resolver_owning_its_documents_runs_on_every_close() -> Result<(), Box<dyn Error>> {
    let rules = RuleSet::new(vec![RuleGroup::new(vec![rule(
        "//line",
        &["@code = document('x')//enumeration/@value"],
    )])]);
    let xml = r#"<doc><line code="EUR"/><line code="XXX"/><line code="USD"/></doc>"#;

    let outcomes: Vec<_> = run_with(&rules, Some(&*RESOLVER), xml)?
        .into_iter()
        .map(|(_, _, location, outcome)| (location, outcome))
        .collect();
    assert_eq!(
        outcomes,
        [
            ("/doc[1]/line[1]".to_owned(), Ok(true)),
            ("/doc[1]/line[2]".to_owned(), Ok(false)),
            ("/doc[1]/line[3]".to_owned(), Ok(true)),
        ]
    );

    Ok(())
}
