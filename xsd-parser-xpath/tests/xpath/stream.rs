//! Match patterns, projections and the projected builder of the `stream` module.

use std::error::Error;

use roxmltree::Document;
use xsd_parser_xpath::stream::Pattern;
use xsd_parser_xpath::{CompileError, DynamicContext, Expr, QName, RoxNode, XNode};

use crate::utils::{factur_x_context, RAM, RSM};

#[test]
fn structural_match_runs_right_to_left_on_the_open_stack() -> Result<(), Box<dyn Error>> {
    let rooted = pattern("/rsm:I/ram:A")?;
    let anywhere = pattern("//ram:A/ram:B | ram:C")?;
    let i = QName::new(RSM, "I");
    let a = QName::new(RAM, "A");
    let b = QName::new(RAM, "B");
    let c = QName::new(RAM, "C");

    assert!(rooted.matches(&[i.clone(), a.clone()]));
    assert!(!rooted.matches(&[i.clone(), i.clone(), a.clone()]));
    assert!(anywhere.matches(&[i.clone(), a.clone(), b.clone()]));
    assert!(anywhere.matches(&[i.clone(), c]));
    assert!(!anywhere.matches(&[i, b]));
    assert!(!rooted.has_predicates());
    assert_eq!(anywhere.local_names(), [Some("B"), Some("C")]);

    Ok(())
}

#[test]
fn predicates_decide_at_their_anchor() -> Result<(), Box<dyn Error>> {
    let p = pattern("//ram:T[@c = ../../ram:C]")?;
    assert!(p.has_predicates());

    let xml = format!(
        r#"<r xmlns:ram="{RAM}"><ram:C>EUR</ram:C><ram:S><ram:T c="EUR"/><ram:T c="USD"/></ram:S></r>"#
    );
    let doc = Document::parse(&xml)?;
    let root = RoxNode::root(&doc).children().next().ok_or("no root")?;
    let section = root.children().nth(1).ok_or("no section")?;
    let ts: Vec<_> = section.children().collect();
    assert!(p.evaluate(&DynamicContext::new(ts[0]))?);
    assert!(!p.evaluate(&DynamicContext::new(ts[1]))?);

    Ok(())
}

#[test]
fn a_simple_map_in_a_predicate_decides_at_its_anchor() -> Result<(), Box<dyn Error>> {
    let p = pattern("//ram:T[ram:U ! @c = ../../ram:C ! string(.)]")?;
    assert!(p.has_predicates());

    let xml = format!(
        r#"<r xmlns:ram="{RAM}"><ram:C>EUR</ram:C><ram:S><ram:T><ram:U c="EUR"/><ram:U c="USD"/></ram:T><ram:T><ram:U c="USD"/></ram:T></ram:S></r>"#
    );
    let doc = Document::parse(&xml)?;
    let root = RoxNode::root(&doc).children().next().ok_or("no root")?;
    let section = root.children().nth(1).ok_or("no section")?;
    let ts: Vec<_> = section.children().collect();
    assert!(p.evaluate(&DynamicContext::new(ts[0]))?);
    assert!(!p.evaluate(&DynamicContext::new(ts[1]))?);

    Ok(())
}

#[test]
fn patterns_may_contain_comments() -> Result<(), Box<dyn Error>> {
    let plain = pattern("//ram:A[ram:B = 1]/ram:C | /rsm:I")?;
    let commented = pattern(
        "(: any A :) //ram:A (: with B :) [ (: one :) ram:B = 1 ] / (: its C :) ram:C | (: or I :) /rsm:I (: end :)",
    )?;
    let i = QName::new(RSM, "I");
    let a = QName::new(RAM, "A");
    let c = QName::new(RAM, "C");

    assert!(commented.has_predicates());
    for path in [
        vec![i.clone()],
        vec![i.clone(), a.clone(), c.clone()],
        vec![i.clone(), c],
        vec![a],
    ] {
        assert_eq!(commented.matches(&path), plain.matches(&path), "{path:?}");
    }
    assert_eq!(commented.local_names(), plain.local_names());

    Ok(())
}

#[test]
fn unsupported_pattern_shapes_are_compile_errors() {
    for expr in [
        "ram:A/following-sibling::ram:B",
        "/ram:A//ram:B",
        "count(ram:A)",
        "ram:A[1]",
        "ram:A[position() = last()]",
        "ram:A[ram:B/xs:integer(.)]",
        "ram:A ! ram:B",
        "ram:A/(ram:B ! ram:C)",
        "ram:A[ram:B ! position() = 2]",
    ] {
        assert!(
            matches!(pattern(expr), Err(e) if matches!(
                e.downcast_ref::<CompileError>(),
                Some(CompileError::Unsupported { .. })
            )),
            "{expr}"
        );
    }
}

fn pattern(expr: &str) -> Result<Pattern, Box<dyn Error>> {
    Ok(Pattern::compile(&Expr::parse(expr)?, &factur_x_context())?)
}
