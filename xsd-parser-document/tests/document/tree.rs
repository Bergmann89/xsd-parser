use std::cmp::Ordering;
use std::error::Error;

use xsd_parser_document::{BuildError, Document, DocumentBuilder, Node};
use xsd_parser_xpath::{NodeKind, QName, XNode};

#[cfg(feature = "quick-xml")]
use quick_xml::errors::{Error as QuickXmlError, IllFormedError};

#[cfg(feature = "quick-xml")]
use xsd_parser_xpath::AtomicValue;

#[cfg(feature = "quick-xml")]
use crate::utils::eval;

#[test]
fn builds_elements_attributes_and_text_in_document_order() -> Result<(), Box<dyn Error>> {
    let doc = build(|b| {
        b.start_element("p:r", &[("xmlns:p", "urn:p"), ("id", "1")])?;
        b.text("a")?;
        b.text("b")?; // adjacent text merges
        b.start_element("c", &[])?;
        b.end_element()?;
        b.text("  ")?; // whitespace-only text is kept
        b.end_element()
    })?;

    let root = doc.root_node();
    assert_eq!(root.kind(), NodeKind::Document);
    assert_eq!(doc.node(root.id()), Some(root));
    let r = children(root)[0];
    assert_eq!(r.qname(), Some(&QName::new("urn:p", "r")));
    assert_eq!(r.prefix(), Some("p"));
    assert_eq!(
        r.namespace_declarations(),
        [(Some("p".to_owned()), "urn:p".to_owned())]
    );
    let attributes: Vec<_> = r.attributes().collect();
    assert_eq!(attributes.len(), 1); // xmlns:p is not an attribute node
    let id = attributes[0];
    assert_eq!(id.value(), "1");
    assert_eq!(id.parent(), Some(r));
    let content = children(r);
    assert_eq!(content.len(), 3);
    assert_eq!(content[0].value(), "ab");
    assert_eq!(content[2].value(), "  ");
    assert!(root < r && r < id && id < content[0]); // document order
    assert_eq!(r.string_value(), "ab  ");
    assert_eq!(content[1].lookup_namespace(Some("p")), Some("urn:p"));
    assert_eq!(
        content[1].lookup_namespace(Some("xml")),
        Some("http://www.w3.org/XML/1998/namespace")
    );
    assert_eq!(content[1].lookup_namespace(None), None);

    Ok(())
}

#[test]
fn default_namespace_applies_to_elements_only() -> Result<(), Box<dyn Error>> {
    let doc = build(|b| {
        b.start_element("x", &[("xmlns", "urn:d"), ("a", "1")])?;
        b.start_element("y", &[("xmlns", "")])?;
        b.end_element()?;
        b.end_element()
    })?;
    let x = children(doc.root_node())[0];
    assert_eq!(x.qname(), Some(&QName::new("urn:d", "x")));
    let a = x.attributes().next().ok_or("no attribute")?;
    assert_eq!(a.qname(), Some(&QName::local("a")));
    let y = children(x)[0];
    assert_eq!(y.qname(), Some(&QName::local("y")));
    assert_eq!(y.lookup_namespace(None), None);

    Ok(())
}

#[test]
fn nodes_of_different_documents_never_compare_equal() -> Result<(), Box<dyn Error>> {
    let one = build(|b| {
        b.start_element("a", &[])?;
        b.end_element()
    })?;
    let two = one.clone();
    let a = one.root_node();
    let b = two.root_node();
    assert_eq!(a.id(), b.id());
    assert_ne!(a, b);
    assert_eq!(a.cmp(&b), b.cmp(&a).reverse());
    assert_ne!(a.cmp(&b), Ordering::Equal);
    assert_eq!(a, one.root_node());

    let big = build(|b| {
        b.start_element("a", &[])?;
        b.start_element("b", &[])?;
        b.end_element()?;
        b.end_element()
    })?;
    let deep = children(children(big.root_node())[0])[0];
    assert!(one.node(deep.id()).is_none()); // id out of range for `one`

    Ok(())
}

#[test]
fn rejects_unbalanced_and_invalid_input() {
    assert!(matches!(
        build(DocumentBuilder::end_element),
        Err(BuildError::UnexpectedEnd)
    ));
    assert!(matches!(
        build(|b| b.start_element("a", &[])),
        Err(BuildError::UnclosedElements(1))
    ));
    assert!(matches!(build(|_| Ok(())), Err(BuildError::MissingRoot)));
    assert!(matches!(
        build(|b| b.start_element("q:a", &[])),
        Err(BuildError::UnknownPrefix(p)) if p == "q"
    ));
    assert!(matches!(
        build(|b| {
            b.start_element("a", &[])?;
            b.end_element()?;
            b.start_element("b", &[])
        }),
        Err(BuildError::MultipleRoots)
    ));
    assert!(matches!(
        build(|b| b.text("x")),
        Err(BuildError::TextOutsideRoot)
    ));
    assert!(build(|b| {
        b.text(" \n")?;
        b.start_element("a", &[])?;
        b.end_element()
    })
    .is_ok());
}

#[test]
#[cfg(feature = "quick-xml")]
fn positions_count_per_parent_and_expanded_name() -> Result<(), Box<dyn Error>> {
    // two prefixes for one namespace count together, one prefix for two namespaces does not
    let xml = r#"<r xmlns:a="urn:x" xmlns:b="urn:x"><a:e/><b:e/><p:e xmlns:p="urn:1"/><p:e xmlns:p="urn:2"/><p:e xmlns:p="urn:1"/><e/></r>"#;
    let doc = Document::from_reader(xml.as_bytes())?;
    let positions: Vec<u32> = doc
        .root_node()
        .children()
        .flat_map(XNode::children)
        .map(Node::position)
        .collect();

    assert_eq!(positions, [1, 2, 1, 1, 2, 1]);
    assert_eq!(doc.root_node().position(), 0);

    Ok(())
}

#[cfg(feature = "quick-xml")]
#[test]
fn expanded_names_are_kept_per_node() -> Result<(), Box<dyn Error>> {
    let xml = r#"<r xmlns:p="urn:p" xmlns:q="urn:q" a="1" p:a="2"><p:e q:a="3"/><q:e a="4"/><e/><p:e/></r>"#;
    let doc = Document::from_reader(xml.as_bytes())?;
    let r = children(doc.root_node())[0];
    let content = children(r);
    let attributes: Vec<_> = r.attributes().collect();

    assert_eq!(r.qname(), Some(&QName::local("r")));
    assert_eq!(
        qnames(&attributes),
        [Some(QName::local("a")), Some(QName::new("urn:p", "a"))]
    );
    assert_eq!(
        qnames(&content),
        [
            Some(QName::new("urn:p", "e")),
            Some(QName::new("urn:q", "e")),
            Some(QName::local("e")),
            Some(QName::new("urn:p", "e")),
        ]
    );
    let positions: Vec<u32> = content.iter().map(|node| node.position()).collect();
    assert_eq!(positions, [1, 1, 1, 2]);
    let first = content[0].attributes().next().ok_or("no attribute")?;
    let second = content[1].attributes().next().ok_or("no attribute")?;
    assert_eq!(first.qname(), Some(&QName::new("urn:q", "a")));
    assert_eq!(second.qname(), Some(&QName::local("a")));

    assert_eq!(eval(xml, "count(//*:e)")?, [AtomicValue::Integer(4)]);
    assert_eq!(eval(xml, "count(//@*:a)")?, [AtomicValue::Integer(4)]);
    assert_eq!(eval(xml, "count(//@a)")?, [AtomicValue::Integer(2)]);
    assert_eq!(
        eval(xml, "count(/*/*[namespace-uri() = 'urn:p'])")?,
        [AtomicValue::Integer(2)]
    );
    assert_eq!(
        eval(
            xml,
            "string-join(for $n in /*/* return namespace-uri($n), ',')"
        )?,
        [AtomicValue::String("urn:p,urn:q,,urn:p".into())]
    );
    assert_eq!(
        eval(xml, "string-join(for $n in //@* return name($n), ',')")?,
        [AtomicValue::String("a,p:a,q:a,a".into())]
    );
    assert_eq!(
        eval(xml, "string-join(for $n in //* return local-name($n), ',')")?,
        [AtomicValue::String("r,e,e,e,e".into())]
    );

    Ok(())
}

#[cfg(feature = "quick-xml")]
#[test]
fn from_reader_resolves_references_and_drops_comments() -> Result<(), Box<dyn Error>> {
    let xml = r#"<?xml version="1.0"?><!-- c --><a x="1 &amp; 2"><?pi x?>t&lt;&#65;<![CDATA[<c>]]><!-- c --></a>"#;
    let doc = Document::from_reader(xml.as_bytes())?;
    let a = children(doc.root_node())[0];
    assert_eq!(children(a).len(), 1);
    assert_eq!(a.string_value(), "t<A<c>");
    assert_eq!(
        a.attributes().next().ok_or("no attribute")?.value(),
        "1 & 2"
    );

    Ok(())
}

#[cfg(feature = "quick-xml")]
#[test]
fn from_reader_reports_malformed_xml() {
    assert!(matches!(
        Document::from_reader("<a><b></a>".as_bytes()),
        Err(BuildError::Xml(QuickXmlError::IllFormed(
            IllFormedError::MismatchedEndTag { .. }
        )))
    ));
    assert!(matches!(
        Document::from_reader("<a>&unknown;</a>".as_bytes()),
        Err(BuildError::UnknownEntity(name)) if name == "unknown"
    ));
}

#[cfg(feature = "quick-xml")]
#[test]
fn from_reader_keeps_whitespace_text_and_merges_across_dropped_comments(
) -> Result<(), Box<dyn Error>> {
    let xml = "<r> <a>x<!-- c -->y<?pi?>z</a>\n</r>";
    assert_eq!(eval(xml, "count(/r/text())")?, [AtomicValue::Integer(2)]);
    assert_eq!(
        eval(xml, "string-length(/r/text()[1])")?,
        [AtomicValue::Integer(1)]
    );
    assert_eq!(eval(xml, "count(/r/a/node())")?, [AtomicValue::Integer(1)]);
    assert_eq!(
        eval(xml, "string(/r/a)")?,
        [AtomicValue::String("xyz".into())]
    );

    Ok(())
}

fn build<TCallback>(f: TCallback) -> Result<Document, BuildError>
where
    TCallback: FnOnce(&mut DocumentBuilder) -> Result<(), BuildError>,
{
    let mut builder = DocumentBuilder::new();
    f(&mut builder)?;

    builder.finish()
}

fn children(node: Node<'_>) -> Vec<Node<'_>> {
    node.children().collect()
}

fn qnames(nodes: &[Node<'_>]) -> Vec<Option<QName>> {
    nodes.iter().map(|node| node.qname().cloned()).collect()
}
