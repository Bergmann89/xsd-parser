//! The `roxmltree` adapter: document order, names, prefixes and the trait defaults.

use std::error::Error;
use std::ptr::{eq, from_ref};

use roxmltree::Document;
use xsd_parser_xpath::{NameRef, NodeKind, RoxNode, XNode};

#[test]
fn document_order_puts_attributes_between_element_and_children() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse(r#"<r a="1" b="2"><c/>t</r>"#)?;
    let root = RoxNode::root(&doc);
    let r = root.children().next().ok_or("no r")?;
    let attributes: Vec<_> = r.attributes().collect();
    let children: Vec<_> = r.children().collect();

    let mut all = vec![
        children[1],
        attributes[1],
        r,
        children[0],
        root,
        attributes[0],
    ];
    all.sort();
    assert_eq!(
        all,
        [
            root,
            r,
            attributes[0],
            attributes[1],
            children[0],
            children[1]
        ]
    );
    assert_eq!(attributes[0].kind(), NodeKind::Attribute);
    assert_eq!(attributes[0].parent(), Some(r));
    assert_eq!(attributes[0].children().count(), 0);
    assert_eq!(attributes[0].attributes().count(), 0);

    Ok(())
}

#[test]
fn two_documents_never_interleave() -> Result<(), Box<dyn Error>> {
    let one = Document::parse("<a><b/><c/></a>")?;
    let two = Document::parse("<x><y/></x>")?;
    let mut nodes: Vec<RoxNode<'_, '_>> = Vec::new();
    for doc in [&one, &two] {
        let root = RoxNode::root(doc);
        nodes.push(root);
        nodes.extend(root.descendants());
    }

    nodes.sort();

    let switches = nodes
        .windows(2)
        .filter(|pair| in_document(&pair[0], &one) != in_document(&pair[1], &one))
        .count();
    assert_eq!(switches, 1);

    Ok(())
}

#[test]
fn names_values_and_defaults() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse(
        r#"<p:r xmlns:p="urn:p" xmlns="urn:d" p:a="1"><e>x<!-- c -->y</e><f>z</f></p:r>"#,
    )?;
    let r = RoxNode::root(&doc).children().next().ok_or("no r")?;
    let attribute = r.attributes().next().ok_or("no attribute")?;

    assert_eq!(
        r.name(),
        Some(NameRef {
            namespace: Some("urn:p"),
            local: "r"
        })
    );
    assert_eq!(r.prefix(), Some("p"));
    assert_eq!(
        attribute.name(),
        Some(NameRef {
            namespace: Some("urn:p"),
            local: "a"
        })
    );
    assert_eq!(attribute.value(), "1");
    assert_eq!(r.lookup_namespace(None), Some("urn:d"));
    assert_eq!(
        r.lookup_namespace(Some("xml")),
        Some("http://www.w3.org/XML/1998/namespace")
    );
    // The comment is not a node of the model; the text around it stays two text nodes.
    let kinds: Vec<_> = r.descendants().map(XNode::kind).collect();
    assert_eq!(
        kinds,
        [
            NodeKind::Element,
            NodeKind::Text,
            NodeKind::Text,
            NodeKind::Element,
            NodeKind::Text
        ]
    );
    assert_eq!(r.string_value(), "xyz");
    assert_eq!(attribute.string_value(), "1");

    Ok(())
}

#[test]
fn prefix_is_the_one_written_in_the_start_tag() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse(r#"<a:r xmlns:a="urn:x" xmlns:b="urn:x"><b:s/><a:t/></a:r>"#)?;
    let r = RoxNode::root(&doc).children().next().ok_or("no r")?;
    let children: Vec<_> = r.children().collect();

    assert_eq!(r.prefix(), Some("a"));
    assert_eq!(children[0].prefix(), Some("b"));
    assert_eq!(children[1].prefix(), Some("a"));

    // The default namespace re-declared on the element does not hide the written prefix.
    let doc =
        Document::parse(r#"<p:a xmlns:p="urn:x"><p:b xmlns="urn:x"/><b xmlns="urn:x"/></p:a>"#)?;
    let a = RoxNode::root(&doc).children().next().ok_or("no a")?;
    let children: Vec<_> = a.children().collect();

    assert_eq!(children[0].prefix(), Some("p"));
    assert_eq!(children[1].prefix(), None);

    Ok(())
}

/// Whether `node` is a node of `doc`.
fn in_document(node: &RoxNode<'_, '_>, doc: &Document<'_>) -> bool {
    eq(node.node().document(), from_ref(doc))
}
