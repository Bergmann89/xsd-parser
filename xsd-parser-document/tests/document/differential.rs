//! The same expressions on the arena and on roxmltree give the same results.
//!
//! Nodes are compared by their path, `/a[1]/@b`, `/a[1]/text()[2]`. Comments are removed from
//! the inputs first: the arena drops them and merges the text around them, roxmltree keeps two
//! text nodes (XDM does too), which is a known model difference and not what this test checks.

use std::error::Error;
use std::fs::read_to_string;

use xsd_parser_document::Document;
use xsd_parser_xpath::{
    DynamicContext, Expr, Item, NodeKind, Program, RoxNode, StaticContext, XNode,
};

use crate::corpus::{corpus, factur_x_context};
use crate::utils::path;

/// One entry per context node of the document, in document order: the rendered items of the
/// result or the error code.
type Outcome = Vec<Result<Vec<String>, &'static str>>;

const XML: &str = r#"<r xmlns:p="urn:p" xmlns="urn:d"><a id="1" k="2">x</a><a id="2"><b>y</b><b p:k="v">z</b></a><p:c n=" 12.50 ">3</p:c><d>10</d><d>20</d><d>abc</d></r>"#;

const EXPRESSIONS: &[&str] = &[
    "/*",
    "//node()",
    "//@*",
    "//text()",
    "/*/*[2]/*/following::node()",
    "//*[last()]/preceding::node()",
    "//@id/following::*",
    "//@id/preceding::*",
    "//*/ancestor-or-self::*",
    "//*/preceding-sibling::*",
    "//*/following-sibling::node()",
    "(//*[2] | //@*) except //*:b",
    "//*:a intersect //*[@id]",
    "//*:b[1] << //*:b[2]",
    "for $n in //* return name($n)",
    "for $n in //@* return name($n)",
    "for $n in //* return namespace-uri($n)",
    "for $n in //* return local-name($n)",
    "string(/)",
    "count(//node())",
    "sum(//*:d[. castable as xs:integer])",
    "//*:c/@n/string()",
    "root(//*:b[1]) is /",
    "data(//@*)",
];

#[test]
fn arena_and_roxmltree_agree_on_a_synthetic_document() -> Result<(), Box<dyn Error>> {
    let ctx = StaticContext::new().namespace("p", "urn:p");
    for expr in EXPRESSIONS {
        let program = Program::compile(&Expr::parse(expr)?, &ctx)?;
        assert_eq!(
            on_arena(&program, XML)?,
            on_roxmltree(&program, XML)?,
            "{expr}"
        );
    }

    Ok(())
}

#[test]
fn arena_and_roxmltree_agree_on_the_factur_x_corpus() -> Result<(), Box<dyn Error>> {
    let xml = without_comments(&read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../xsd-parser/tests/schema/factur_x/examples/en16931.xml"
    ))?);
    let ctx = factur_x_context();
    let corpus = corpus();
    for line in &corpus {
        let program = Program::compile(&Expr::parse(line)?, &ctx)?;
        assert_eq!(
            on_arena(&program, &xml)?,
            on_roxmltree(&program, &xml)?,
            "{line}"
        );
    }
    let compared = corpus.len();

    assert!(compared > 300, "only {compared} corpus expressions");

    Ok(())
}

fn on_arena(program: &Program, xml: &str) -> Result<Outcome, Box<dyn Error>> {
    let doc = Document::from_reader(xml.as_bytes())?;
    let root = doc.root_node();

    Ok(outcome(program, root))
}

fn on_roxmltree(program: &Program, xml: &str) -> Result<Outcome, Box<dyn Error>> {
    let doc = roxmltree::Document::parse(xml)?;
    let root = RoxNode::root(&doc);

    Ok(outcome(program, root))
}

/// Runs `program` with the document node `root` and every element below it as context node.
fn outcome<'a, N>(program: &Program, root: N) -> Outcome
where
    N: XNode<'a>,
{
    let elements = root
        .descendants()
        .filter(|node| node.kind() == NodeKind::Element);

    std::iter::once(root)
        .chain(elements)
        .map(|context| {
            program
                .evaluate(&DynamicContext::new(context))
                .map(|sequence| {
                    sequence
                        .items()
                        .iter()
                        .map(|item| match item {
                            Item::Node(node) => path(*node),
                            Item::Atomic(value) => format!("{value:?}"),
                        })
                        .collect()
                })
                .map_err(|error| error.code)
        })
        .collect()
}

/// `xml` without its comments.
fn without_comments(xml: &str) -> String {
    let mut rest = xml;
    let mut text = String::new();
    while let Some(start) = rest.find("<!--") {
        text.push_str(&rest[..start]);
        rest = match rest[start..].find("-->") {
            Some(end) => &rest[start + end + 3..],
            None => "",
        };
    }
    text.push_str(rest);

    text
}
