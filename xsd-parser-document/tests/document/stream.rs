//! The projected builder: what it keeps, what it drops, and that it stays equal to the full tree.

use std::error::Error;
use std::fmt::Write;
use std::mem::discriminant;

use quick_xml::events::Event;
use quick_xml::Reader;
use xsd_parser_document::{
    BuildError, Document, EventTarget, Node, NodeId, ProjectedBuilder, QueryResult,
};
use xsd_parser_xpath::stream::{
    Content, Evaluator, Hold, Need, NodeStore, Pattern, PinScope, Query, QueryPlan,
};
use xsd_parser_xpath::{DynamicContext, Expr, NodeKind, Program, QName, StaticContext, XNode};

const RAM: &str = "urn:test:ram";

/// A rule whose context is guarded: it matches the children of `r` that have no child element.
const LEAF_RULE: (&str, &str) = ("/r/*[not(*) and not(normalize-space())]", "true()");

#[test]
fn skips_unneeded_subtrees_and_keeps_text_only_for_value_needs() -> Result<(), Box<dyn Error>> {
    let xml = format!(
        r#"<r xmlns:ram="{RAM}"><ram:A><ram:B>1</ram:B><ram:N>x<ram:Z/></ram:N></ram:A><ram:Q>skip</ram:Q></r>"#
    );
    let plan = plan(&[("/r", "ram:A/ram:B = 1 and ram:A/ram:N")])?;
    let test = program("ram:A/ram:B = 1 and ram:A/ram:N")?;
    let doc = projected(&plan, &xml)?;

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
fn a_leaf_guard_keeps_the_own_text_of_a_leaf() -> Result<(), Box<dyn Error>> {
    let plan = plan(&[LEAF_RULE, ("/r", "a and b and c")])?;
    let doc = projected(&plan, "<r><a>text</a><b/><c> </c></r>")?;

    assert_eq!(names(&doc), ["r", "a", "b", "c"]);
    assert_eq!(text_of(&doc, "a"), "text");
    assert_eq!(text_of(&doc, "b"), "");
    assert_eq!(text_of(&doc, "c"), " ");

    Ok(())
}

#[test]
fn the_first_child_of_a_guarded_element_goes_with_the_guard_decision() -> Result<(), Box<dyn Error>>
{
    let first_child = plan(&[LEAF_RULE, ("/r", "a")])?;
    let doc = projected(&first_child, "<r><a>long text<b/>more<c/></a></r>")?;
    let a = first(&doc, "a").ok_or("no a")?;
    let children: Vec<_> = a.children().map(XNode::kind).collect();

    assert_eq!(names(&doc), ["r", "a"]);
    assert!(children.is_empty());
    assert_eq!(count(doc.root_node()), 3);

    // a real subtree need of another rule wins: nothing is deleted
    let whole = plan(&[LEAF_RULE, ("/r", "string(a) = ''")])?;
    let doc = projected(&whole, "<r><a>long text<b/>more<c/></a></r>")?;

    assert_eq!(names(&doc), ["r", "a", "b", "c"]);
    assert_eq!(text_of(&doc, "a"), "long textmore");

    Ok(())
}

#[test]
fn the_text_of_a_guarded_element_is_bounded_by_its_first_child() -> Result<(), Box<dyn Error>> {
    let peak = |children: usize| -> Result<usize, Box<dyn Error>> {
        let plan = plan(&[LEAF_RULE])?;
        let xml = format!("<r><a>{}</a></r>", "<c/>text".repeat(children));
        let mut driven = Driven::new(&plan);
        read_all(&mut driven, &xml)?;

        Ok(driven.builder.peak_nodes())
    };

    assert_eq!(peak(10)?, peak(1000)?);

    Ok(())
}

#[test]
fn positions_count_compacted_same_name_siblings() -> Result<(), Box<dyn Error>> {
    let plan = plan(&[("/r/x", "true()")])?;
    let mut driven = Driven::new(&plan);
    driven.start("r", &[])?;
    for name in ["x", "y", "x"] {
        driven.start(name, &[])?;
        driven.end_element()?;
    }
    let third = driven.start("x", &[])?.ok_or("the third x is kept")?;

    // the earlier `x` and the `y` are gone, only the open third `x` is left
    assert_eq!(names(driven.builder.document()), ["r", "x"]);
    let node = driven
        .builder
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
    let plan = plan(&[("/r", "ram:ID = '123&4' or true()")])?;
    let doc = projected(&plan, &xml)?;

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
    let summing = plan(&[("/r/t/s", "sum(../l/a) > 0")])?;
    let mut driven = Driven::new(&summing);
    read_all(&mut driven, &xml)?;
    assert_eq!(driven.builder.peak_nodes(), 3 + 100 * 3 + 2);

    // Each item is dropped when it closes: document, r, t, l, a, text, and the open `junk`, `j`.
    let per_item = plan(&[("/r/t/l", "a > 0")])?;
    let mut driven = Driven::new(&per_item);
    read_all(&mut driven, &xml)?;
    assert_eq!(driven.builder.peak_nodes(), 8);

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
    let plan = plan(&[("//l", "following::g")])?;
    let mut driven = Driven::new(&plan);
    driven.start("r", &[])?;
    driven.start("s", &[])?;
    let l = driven.start("l", &[])?.ok_or("l not kept")?;
    NodeStore::pin(&mut driven.builder, l, PinScope::Subtree);
    driven.end_element()?;
    driven.start("g", &[])?;
    driven.end_element()?;
    driven.end_element()?;
    driven.start("z", &[])?;

    assert_eq!(names(driven.builder.document()), ["r", "s", "l", "g", "z"]);

    Ok(())
}

#[test]
fn a_node_pin_keeps_the_node_but_not_its_subtree() -> Result<(), Box<dyn Error>> {
    let plan = plan(&[("//item", "price > 0")])?;
    for (scope, price_survives) in [(PinScope::Node, false), (PinScope::Subtree, true)] {
        let mut driven = Driven::new(&plan);
        driven.start("list", &[])?;
        let item = driven.start("item", &[])?.ok_or("the item is kept")?;
        NodeStore::pin(&mut driven.builder, item, scope);
        let price = driven.start("price", &[])?.ok_or("the price is kept")?;
        driven.text("5")?;
        driven.end_element()?;
        driven.end_element()?;
        // The next event compacts the closed item.
        driven.start("other", &[])?;

        assert!(driven.builder.document().node(item).is_some(), "{scope:?}");
        assert_eq!(
            driven.builder.document().node(price).is_some(),
            price_survives,
            "{scope:?}"
        );
    }

    Ok(())
}

#[test]
fn a_pin_keeps_the_tail_of_every_ancestor() -> Result<(), Box<dyn Error>> {
    let plan = plan(&[("/r/a/b", "c")])?;
    let mut kept = Vec::new();
    for pin in [false, true] {
        let mut driven = Driven::new(&plan);
        driven.start("r", &[])?;
        driven.start("a", &[])?;
        let b = driven.start("b", &[])?.ok_or("b not kept")?;
        if pin {
            NodeStore::pin(&mut driven.builder, b, PinScope::Subtree);
        }
        driven.start("c", &[])?;
        driven.end_element()?;
        driven.end_element()?;
        driven.end_element()?;
        driven.start("x", &[])?;
        driven.end_element()?;
        driven.end_element()?;
        kept.push(names(&driven.builder.finish()?));
    }

    assert_eq!(kept, [vec!["r"], vec!["r", "a", "b", "c"]]);

    Ok(())
}

#[test]
fn names_are_matched_expanded_and_not_by_prefix() -> Result<(), Box<dyn Error>> {
    let plan = plan(&[("/r", "ram:A")])?;
    let rebound = r#"<r xmlns:ram="urn:other"><ram:A/><x:A xmlns:x="urn:other"><ram:A/></x:A></r>"#;
    let default = format!(r#"<r><A xmlns="{RAM}"/><B xmlns="{RAM}"/></r>"#);
    let nested = format!(r#"<r xmlns:ram="urn:other"><ram:A xmlns:ram="{RAM}"/></r>"#);

    assert_eq!(names(&projected(&plan, rebound)?), ["r"]);
    assert_eq!(names(&projected(&plan, &default)?), ["r", "A"]);
    assert_eq!(names(&projected(&plan, &nested)?), ["r", "A"]);

    Ok(())
}

#[test]
fn projected_names_and_positions_stay_expanded() -> Result<(), Box<dyn Error>> {
    let plan = plan(&[("/r", "ram:k"), ("/r", "k")])?;
    let xml = format!(
        r#"<r xmlns:x="{RAM}"><x:s/><x:k/><s/><y:k xmlns:y="{RAM}"/><x:k xmlns:x="urn:y"/><k/></r>"#
    );
    let doc = projected(&plan, &xml)?;
    let r = first(&doc, "r").ok_or("no r")?;
    let kept: Vec<_> = r.children().collect();

    assert_eq!(names(&doc), ["r", "k", "k", "k"]);
    assert_eq!(
        kept.iter()
            .map(|node| node.qname().cloned())
            .collect::<Vec<_>>(),
        [
            Some(QName::new(RAM, "k")),
            Some(QName::new(RAM, "k")),
            Some(QName::local("k")),
        ]
    );
    assert_eq!(
        kept.iter().map(|node| node.position()).collect::<Vec<_>>(),
        [1, 2, 1]
    );

    Ok(())
}

#[test]
fn open_elements_live_in_the_arena_and_skipped_ones_go_on_close() -> Result<(), Box<dyn Error>> {
    let plan = plan(&[("/r", "a")])?;
    let mut driven = Driven::new(&plan);
    driven.start("r", &[])?;
    let skip = driven.start("skip", &[("xmlns:x", "urn:x"), ("n", "1")])?;
    let inner = driven.start("x:inner", &[])?;

    assert_eq!((skip, inner), (None, None));
    assert_eq!(names(driven.builder.document()), ["r", "skip", "inner"]);
    let inner = first(driven.builder.document(), "inner").ok_or("open element not in the arena")?;
    assert_eq!(inner.qname(), Some(&QName::new("urn:x", "inner")));
    let skip = inner.parent().ok_or("no parent")?;
    assert_eq!(skip.attributes().count(), 0);
    // `inner` is not asked: nothing inside a dropped element reaches the evaluator
    assert_eq!(driven.asked, 2);

    driven.end_element()?;
    driven.end_element()?;
    driven.start("a", &[])?;
    assert_eq!(names(driven.builder.document()), ["r", "a"]);
    driven.end_element()?;
    driven.end_element()?;
    assert_eq!(names(&driven.builder.finish()?), ["r", "a"]);

    Ok(())
}

#[test]
fn skipped_elements_resolve_their_own_prefixes() -> Result<(), Box<dyn Error>> {
    let plan = plan(&[("/r", "a")])?;
    for xml in [
        r#"<r><x:s xmlns:x="urn:x"><x:t/></x:s><a/></r>"#,
        "<r><skip/><a/><skip></skip></r>",
    ] {
        assert_eq!(names(&projected(&plan, xml)?), ["r", "a"], "{xml}");
    }

    Ok(())
}

#[test]
fn errors_match_the_full_builder_also_in_skipped_subtrees() -> Result<(), Box<dyn Error>> {
    let plan = plan(&[("/r/a", "true()")])?;
    for xml in [
        "<r><skip><p:x/></skip></r>",
        "<r><skip x:y='1'/></r>",
        "<r/><r/>",
        "<r>",
        "<r></r></r>",
    ] {
        let mut driven = Driven::new(&plan);
        let streamed = read_all(&mut driven, xml)
            .and_then(|()| driven.builder.finish().map(drop))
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

/// One query per `(context, test)`.
fn plan(rules: &[(&str, &str)]) -> Result<QueryPlan, Box<dyn Error>> {
    let ctx = static_context();
    let queries = rules
        .iter()
        .map(|(context, test)| {
            Ok(Query::new()
                .with_context(Pattern::compile(&Expr::parse(context)?, &ctx)?)
                .with_expression(Program::compile(&Expr::parse(test)?, &ctx)?))
        })
        .collect::<Result<_, Box<dyn Error>>>()?;

    Ok(QueryPlan::new(queries))
}

fn program(source: &str) -> Result<Program, Box<dyn Error>> {
    Ok(Program::compile(&Expr::parse(source)?, &static_context())?)
}

/// Reads the events of `xml` without checking the end of the document, so fragments work.
fn read_all(target: &mut impl EventTarget, xml: &str) -> Result<(), BuildError> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event()? {
            Event::Eof => return Ok(()),
            event => target.event(&event)?,
        }
    }
}

fn projected(plan: &QueryPlan, xml: &str) -> Result<Document, Box<dyn Error>> {
    let mut driven = Driven::new(plan);
    read_all(&mut driven, xml)?;

    Ok(driven.builder.finish()?)
}

/// The builder driven by an evaluator, the way a user of the building block wires them.
struct Driven<'p> {
    builder: ProjectedBuilder,
    evaluator: Evaluator<'p, NodeId, NodeId>,
    sink: Vec<QueryResult>,
    asked: usize,
}

impl<'p> Driven<'p> {
    fn new(plan: &'p QueryPlan) -> Self {
        Self {
            builder: ProjectedBuilder::new(),
            evaluator: plan.evaluator(),
            sink: Vec::new(),
            asked: 0,
        }
    }

    fn start(
        &mut self,
        name: &str,
        attributes: &[(&str, &str)],
    ) -> Result<Option<NodeId>, BuildError> {
        let (evaluator, asked) = (&mut self.evaluator, &mut self.asked);
        let element = self.builder.start_element(name, attributes, |qname| {
            *asked += 1;

            evaluator.open(qname)
        })?;
        if let Some(element) = element {
            self.evaluator
                .start(element, &mut self.builder, &mut self.sink, None);
        }

        Ok(element)
    }
}

impl EventTarget for Driven<'_> {
    fn start_element(&mut self, name: &str, attributes: &[(&str, &str)]) -> Result<(), BuildError> {
        self.start(name, attributes).map(drop)
    }

    fn text(&mut self, text: &str) -> Result<(), BuildError> {
        self.builder.text(text)
    }

    fn end_element(&mut self) -> Result<(), BuildError> {
        let element = self.builder.end_element()?;
        if let Some(element) = element {
            self.evaluator
                .end(element, &mut self.builder, &mut self.sink, None);
        }

        Ok(())
    }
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

/// The number of nodes of the subtree of `node`, attributes not counted.
fn count(node: Node<'_>) -> usize {
    1 + node.children().map(count).sum::<usize>()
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

/// Projects `xml` with the needs of two rules, given by hand: the item context needs its `a`
/// until it closes, and `s` needs all amounts until `t` closes. Returns the arena while `t` is
/// still open.
fn held_item_children(xml: &str) -> Result<Document, Box<dyn Error>> {
    let mut needs = Needs(ProjectedBuilder::new());
    read_all(&mut needs, xml)?;
    // The closed skipped `z` is dropped with the next event, an empty text is one.
    needs.text("")?;

    Ok(needs.0.document().clone())
}

/// A builder that keeps what the rules of [`held_item_children`] need, without an evaluator.
struct Needs(ProjectedBuilder);

impl EventTarget for Needs {
    fn start_element(&mut self, name: &str, attributes: &[(&str, &str)]) -> Result<(), BuildError> {
        let keep = |content, hold| Need::Keep { content, hold };
        self.0
            .start_element(name, attributes, |qname| match &*qname.local {
                "r" | "t" | "i" => keep(Content::Element, Some(Hold::Up(0))),
                "a" => keep(Content::Subtree, Some(Hold::Up(1))),
                "k" => keep(Content::Subtree, Some(Hold::Up(2))),
                "s" => keep(Content::Element, None),
                _ => Need::Drop,
            })?;

        Ok(())
    }

    fn text(&mut self, text: &str) -> Result<(), BuildError> {
        self.0.text(text)
    }

    fn end_element(&mut self) -> Result<(), BuildError> {
        self.0.end_element()?;

        Ok(())
    }
}

fn static_context() -> StaticContext<'static> {
    StaticContext::new().namespace("ram", RAM)
}
