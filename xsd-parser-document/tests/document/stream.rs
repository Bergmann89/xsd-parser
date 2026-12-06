//! The projected builder: what it keeps, what it drops, and that it stays equal to the full tree.

use std::error::Error;
use std::fmt::Write;
use std::mem::discriminant;

use quick_xml::events::Event;
use quick_xml::Reader;
use xsd_parser_document::{BuildError, Document, EventTarget, Node, PinScope, ProjectedBuilder};
use xsd_parser_xpath::stream::{Pattern, ProjectionSet};
use xsd_parser_xpath::{DynamicContext, Expr, NodeKind, Program, QName, StaticContext, XNode};

const RAM: &str = "urn:test:ram";

#[test]
fn skips_unneeded_subtrees_and_keeps_text_only_for_value_needs() -> Result<(), Box<dyn Error>> {
    let xml = format!(
        r#"<r xmlns:ram="{RAM}"><ram:A><ram:B>1</ram:B><ram:N>x<ram:Z/></ram:N></ram:A><ram:Q>skip</ram:Q></r>"#
    );
    let (set, test) = rule("/r", "ram:A/ram:B = 1 and ram:A/ram:N")?;
    let doc = projected(&set, &xml)?;

    assert_eq!(names(&doc), ["r", "A", "B", "N"]);
    assert_eq!(text_of(&doc, "B"), "1");
    assert_eq!(text_of(&doc, "N"), "");
    assert_eq!(
        eval(&test, &doc, "r")?,
        eval(&test, &Document::from_reader(xml.as_bytes())?, "r")?
    );

    Ok(())
}

#[test]
fn positions_count_compacted_same_name_siblings() -> Result<(), Box<dyn Error>> {
    let (set, _) = rule("/r/x", "true()")?;
    let mut builder = ProjectedBuilder::new(&set);
    builder.start_element("r", &[])?;
    for name in ["x", "y", "x"] {
        builder.start_element(name, &[])?;
        builder.end_element()?;
    }
    builder.start_element("x", &[])?;
    let third = builder.current().ok_or("the third x is open")?;

    // the earlier `x` and the `y` are gone, only the open third `x` is left
    assert_eq!(names(builder.document()), ["r", "x"]);
    let node = builder
        .document()
        .node(third)
        .ok_or("open element not in the arena")?;
    assert_eq!(node.position(), 3);

    Ok(())
}

#[test]
fn value_text_is_merged_like_the_full_tree() -> Result<(), Box<dyn Error>> {
    let xml =
        format!(r#"<r xmlns:ram="{RAM}"><ram:ID>12<!-- c -->3&amp;4<![CDATA[5]]></ram:ID></r>"#);
    let (set, _) = rule("/r", "ram:ID = '123&4' or true()")?;
    let doc = projected(&set, &xml)?;

    assert_eq!(text_of(&doc, "ID"), "123&45");

    Ok(())
}

#[test]
fn closed_subtrees_are_compacted_unless_held() -> Result<(), Box<dyn Error>> {
    let items = (0..100).fold(String::new(), |mut items, i| {
        write!(items, "<l><a>{i}</a><junk><j/><j/></junk></l>").unwrap();

        items
    });
    let xml = format!("<r><t>{items}<s/></t></r>");

    // Every amount is needed until `t` closes: document, r, t, s and l, a, text per item, plus
    // the open skipped `junk` and `j` of the last item before `s` arrives.
    let (set, _) = rule("/r/t/s", "sum(../l/a) > 0")?;
    let mut builder = ProjectedBuilder::new(&set);
    read_all(&mut builder, &xml)?;
    assert_eq!(builder.peak_nodes(), 3 + 100 * 3 + 2);

    // Each item is dropped when it closes: document, r, t, l, a, text, and the open `junk`, `j`.
    let (set, _) = rule("/r/t/l", "a > 0")?;
    let mut builder = ProjectedBuilder::new(&set);
    read_all(&mut builder, &xml)?;
    assert_eq!(builder.peak_nodes(), 8);

    Ok(())
}

#[test]
fn a_closed_subtree_keeps_only_the_nodes_still_held() -> Result<(), Box<dyn Error>> {
    let xml = items_xml();
    let doc = held_item_children(&xml)?;

    // `k` is held until `t` closes, `a` only until its item closes.
    let kept: Vec<_> = names(&doc).into_iter().filter(|name| name != "i").collect();
    let expected: Vec<_> = ["r", "t"]
        .into_iter()
        .chain(["k"; 100])
        .map(str::to_owned)
        .collect();
    assert_eq!(kept, expected);

    Ok(())
}

#[test]
fn ids_stay_stable_and_found_after_a_tail_is_compacted() -> Result<(), Box<dyn Error>> {
    let xml = items_xml();
    let doc = held_item_children(&xml)?;

    let mut ids = Vec::new();
    let mut nodes = Vec::new();
    let mut stack = vec![doc.root_node()];
    while let Some(node) = stack.pop() {
        ids.push(node.id().index());
        nodes.push(node);
        stack.extend(node.children().collect::<Vec<_>>().into_iter().rev());
        stack.extend(node.attributes().collect::<Vec<_>>().into_iter().rev());
    }
    let max = ids.last().copied().ok_or("no nodes")?;
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(ids.len(), 3 + 100 * 3);
    assert_eq!(max, 3 + 99 * 5 + 2);
    for node in nodes {
        assert_eq!(doc.node(node.id()), Some(node));
        assert_eq!(node.parent().is_some(), node.id() != doc.root());
    }

    let ctx = static_context();
    let test = Program::compile(
        &Expr::parse(
            "count(i/*) = 100 and count(i[100]/preceding::k) = 99 and count(i[1]/following::k) = 99 \
             and sum(i[100]/preceding::k) = 4851",
        )?,
        &ctx,
    )?;
    assert!(eval(&test, &doc, "t")?);

    Ok(())
}

#[test]
fn a_document_need_keeps_what_follows_the_pinned_context() -> Result<(), Box<dyn Error>> {
    let (set, _) = rule("//l", "following::g")?;
    let mut builder = ProjectedBuilder::new(&set);
    builder.start_element("r", &[])?;
    builder.start_element("s", &[])?;
    builder.start_element("l", &[])?;
    let l = builder.current().ok_or("l not kept")?;
    builder.pin(l, PinScope::Subtree);
    builder.end_element()?;
    builder.start_element("g", &[])?;
    builder.end_element()?;
    builder.end_element()?;
    builder.start_element("z", &[])?;

    assert_eq!(names(builder.document()), ["r", "s", "l", "g", "z"]);

    Ok(())
}

#[test]
fn a_node_pin_keeps_the_node_but_not_its_subtree() -> Result<(), Box<dyn Error>> {
    let (set, _) = rule("//item", "price > 0")?;
    for (scope, price_survives) in [(PinScope::Node, false), (PinScope::Subtree, true)] {
        let mut builder = ProjectedBuilder::new(&set);
        builder.start_element("list", &[])?;
        builder.start_element("item", &[])?;
        let item = builder.current().ok_or("the item is open")?;
        builder.pin(item, scope);
        builder.start_element("price", &[])?;
        let price = builder.current().ok_or("the price is open")?;
        builder.text("5")?;
        builder.end_element()?;
        builder.end_element()?;
        // The next event compacts the closed item.
        builder.start_element("other", &[])?;

        assert!(builder.document().node(item).is_some(), "{scope:?}");
        assert_eq!(
            builder.document().node(price).is_some(),
            price_survives,
            "{scope:?}"
        );
    }

    Ok(())
}

#[test]
fn a_pin_keeps_the_tail_of_every_ancestor() -> Result<(), Box<dyn Error>> {
    let (set, _) = rule("/r/a/b", "c")?;
    let mut kept = Vec::new();
    for pin in [false, true] {
        let mut builder = ProjectedBuilder::new(&set);
        builder.start_element("r", &[])?;
        builder.start_element("a", &[])?;
        builder.start_element("b", &[])?;
        let b = builder.current().ok_or("b not kept")?;
        if pin {
            builder.pin(b, PinScope::Subtree);
        }
        builder.start_element("c", &[])?;
        builder.end_element()?;
        builder.end_element()?;
        builder.end_element()?;
        builder.start_element("x", &[])?;
        builder.end_element()?;
        builder.end_element()?;
        kept.push(names(&builder.finish()?));
    }

    assert_eq!(kept, [vec!["r"], vec!["r", "a", "b", "c"]]);

    Ok(())
}

#[test]
fn names_are_matched_expanded_and_not_by_prefix() -> Result<(), Box<dyn Error>> {
    let (set, _) = rule("/r", "ram:A")?;
    let rebound = r#"<r xmlns:ram="urn:other"><ram:A/><x:A xmlns:x="urn:other"><ram:A/></x:A></r>"#;
    let default = format!(r#"<r><A xmlns="{RAM}"/><B xmlns="{RAM}"/></r>"#);
    let nested = format!(r#"<r xmlns:ram="urn:other"><ram:A xmlns:ram="{RAM}"/></r>"#);

    assert_eq!(names(&projected(&set, rebound)?), ["r"]);
    assert_eq!(names(&projected(&set, &default)?), ["r", "A"]);
    assert_eq!(names(&projected(&set, &nested)?), ["r", "A"]);

    Ok(())
}

#[test]
fn open_elements_live_in_the_arena_and_skipped_ones_go_on_close() -> Result<(), Box<dyn Error>> {
    let (set, _) = rule("/r", "a")?;
    let mut builder = ProjectedBuilder::new(&set);
    builder.start_element("r", &[])?;
    builder.start_element("skip", &[("xmlns:x", "urn:x"), ("n", "1")])?;
    builder.start_element("x:inner", &[])?;

    let open: Vec<_> = builder
        .open_names()
        .into_iter()
        .map(|name| name.local.clone())
        .collect();
    assert_eq!(open, ["r", "skip", "inner"]);
    let inner = builder.current().ok_or("no open element")?;
    let node = builder
        .document()
        .node(inner)
        .ok_or("open element not in the arena")?;
    assert_eq!(node.qname(), Some(&QName::new("urn:x", "inner")));
    let skip = node.parent().ok_or("no parent")?;
    assert_eq!(skip.attributes().count(), 0);

    builder.end_element()?;
    builder.end_element()?;
    builder.start_element("a", &[])?;
    assert_eq!(names(builder.document()), ["r", "a"]);
    builder.end_element()?;
    builder.end_element()?;
    assert_eq!(names(&builder.finish()?), ["r", "a"]);

    Ok(())
}

#[test]
fn skipped_elements_resolve_their_own_prefixes() -> Result<(), Box<dyn Error>> {
    let (set, _) = rule("/r", "a")?;
    for xml in [
        r#"<r><x:s xmlns:x="urn:x"><x:t/></x:s><a/></r>"#,
        "<r><skip/><a/><skip></skip></r>",
    ] {
        assert_eq!(names(&projected(&set, xml)?), ["r", "a"], "{xml}");
    }

    Ok(())
}

#[test]
fn errors_match_the_full_builder_also_in_skipped_subtrees() -> Result<(), Box<dyn Error>> {
    let (set, _) = rule("/r/a", "true()")?;
    for xml in [
        "<r><skip><p:x/></skip></r>",
        "<r><skip x:y='1'/></r>",
        "<r/><r/>",
        "<r>",
        "<r></r></r>",
    ] {
        let mut builder = ProjectedBuilder::new(&set);
        let streamed = read_all(&mut builder, xml)
            .and_then(|()| builder.finish().map(drop))
            .err();
        let full = Document::from_reader(xml.as_bytes()).err();

        assert!(streamed.is_some(), "{xml}");
        assert_eq!(
            streamed.as_ref().map(discriminant),
            full.as_ref().map(discriminant),
            "{xml}"
        );
    }

    Ok(())
}

fn rule(context: &str, test: &str) -> Result<(ProjectionSet, Program), Box<dyn Error>> {
    let ctx = static_context();
    let context = Pattern::compile(&Expr::parse(context)?, &ctx)?;
    let test = Program::compile(&Expr::parse(test)?, &ctx)?;
    let mut set = ProjectionSet::new();
    set.add_pattern(&context);
    set.add(&context, &test.projection());

    Ok((set, test))
}

/// Reads the events of `xml` without checking the end of the document, so fragments work.
fn read_all(builder: &mut ProjectedBuilder<'_>, xml: &str) -> Result<(), BuildError> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event()? {
            Event::Eof => return Ok(()),
            event => builder.event(&event)?,
        }
    }
}

fn projected(set: &ProjectionSet, xml: &str) -> Result<Document, Box<dyn Error>> {
    let mut builder = ProjectedBuilder::new(set);
    read_all(&mut builder, xml)?;

    Ok(builder.finish()?)
}

/// The local names of all elements in document order.
fn names(doc: &Document) -> Vec<String> {
    fn walk(node: Node<'_>, names: &mut Vec<String>) {
        for child in node.children() {
            if let Some(name) = child.name() {
                names.push(name.local.to_owned());
            }
            walk(child, names);
        }
    }
    let mut names = Vec::new();
    walk(doc.root_node(), &mut names);

    names
}

fn first<'a>(doc: &'a Document, local: &str) -> Option<Node<'a>> {
    fn walk<'a>(node: Node<'a>, local: &str) -> Option<Node<'a>> {
        node.children().find_map(|child| {
            let named = child.kind() == NodeKind::Element
                && child.name().is_some_and(|name| name.local == local);

            if named {
                Some(child)
            } else {
                walk(child, local)
            }
        })
    }

    walk(doc.root_node(), local)
}

fn text_of(doc: &Document, local: &str) -> String {
    first(doc, local)
        .map(XNode::string_value)
        .unwrap_or_default()
}

/// The effective boolean value of `program` with the first element called `local` as context.
fn eval(program: &Program, doc: &Document, local: &str) -> Result<bool, Box<dyn Error>> {
    let node = first(doc, local).ok_or("no such element")?;

    Ok(program
        .evaluate(&DynamicContext::new(node))?
        .effective_boolean_value()?)
}

/// 100 items with an amount `k` and an unneeded `a`, followed by the marker `s` and a skipped
/// element, with `t` still open.
fn items_xml() -> String {
    let items = (0..100).fold(String::new(), |mut items, i| {
        write!(items, "<i><k>{i}</k><a>{i}</a></i>").unwrap();

        items
    });

    format!("<r><t>{items}<s/><z/>")
}

/// Projects `xml` for two rules: the item context needs its `a` until it closes, and `s` needs
/// all amounts until `t` closes. Returns the arena while `t` is still open.
fn held_item_children(xml: &str) -> Result<Document, Box<dyn Error>> {
    let ctx = static_context();
    let mut set = ProjectionSet::new();
    for (context, test) in [("/r/t/i", "a > 0"), ("/r/t/s", "sum(../i/k) > 0")] {
        let context = Pattern::compile(&Expr::parse(context)?, &ctx)?;
        let test = Program::compile(&Expr::parse(test)?, &ctx)?;
        set.add_pattern(&context);
        set.add(&context, &test.projection());
    }

    let mut builder = ProjectedBuilder::new(&set);
    read_all(&mut builder, xml)?;
    // The closed skipped `z` is dropped with the next event, an empty text is one.
    builder.text("")?;

    Ok(builder.document().clone())
}

fn static_context() -> StaticContext<'static> {
    StaticContext::new().namespace("ram", RAM)
}
