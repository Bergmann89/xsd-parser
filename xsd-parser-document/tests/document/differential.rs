//! The same expressions on the arena and on roxmltree give the same results.
//!
//! Nodes are compared by their path, `/a[1]/@b`, `/a[1]/text()[2]`. Comments are removed from
//! the inputs first: the arena drops them and merges the text around them, roxmltree keeps two
//! text nodes (XDM does too), which is a known model difference and not what this test checks.

use std::error::Error;
use std::fs::read_to_string;

use xsd_parser_document::Document;
use xsd_parser_xpath::{
    DynamicContext, Expr, FunctionSignatures, Item, NodeKind, Program, QName, RoxNode,
    StaticContext, XNode, FN_NAMESPACE,
};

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

const RSM: &str = "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100";
const QDT: &str = "urn:un:unece:uncefact:data:standard:QualifiedDataType:100";
const RAM: &str =
    "urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100";
const UDT: &str = "urn:un:unece:uncefact:data:standard:UnqualifiedDataType:100";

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
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let xml = without_comments(&read_to_string(format!(
        "{root}/xsd-parser/tests/schema/factur_x/examples/en16931.xml"
    ))?);
    let ctx = factur_x_context();
    let mut compared = 0;
    for line in read_to_string(format!("{root}/xsd-parser-xpath/tests/xpaths"))?.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let program = Program::compile(&Expr::parse(&unescape(line))?, &ctx)?;
        assert_eq!(
            on_arena(&program, &xml)?,
            on_roxmltree(&program, &xml)?,
            "{line}"
        );
        compared += 1;
    }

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

/// The path of `node`: `/`, `/a[1]/b[2]`, `/a[1]/@id`, `/a[1]/text()[2]`. The position counts the
/// preceding siblings of the same kind and name.
fn path<'a, N>(node: N) -> String
where
    N: XNode<'a>,
{
    let Some(parent) = node.parent() else {
        return "/".to_owned();
    };
    let head = match parent.parent() {
        Some(_) => path(parent),
        None => String::new(),
    };
    let local = node.name().map_or("", |name| name.local);
    let step = match node.kind() {
        NodeKind::Attribute => format!("@{local}"),
        NodeKind::Text => format!("text()[{}]", position(node, parent)),
        NodeKind::Document | NodeKind::Element => format!("{local}[{}]", position(node, parent)),
    };

    format!("{head}/{step}")
}

fn position<'a, N>(node: N, parent: N) -> usize
where
    N: XNode<'a>,
{
    let before = parent
        .children()
        .take_while(|sibling| *sibling != node)
        .filter(|sibling| sibling.kind() == node.kind() && sibling.name() == node.name());

    before.count() + 1
}

/// The Factur-X prefixes, the Schematron `let` variables of the corpus and the declared
/// `document#1`, which neither tree can resolve: both report `XPST0017`.
fn factur_x_context() -> StaticContext<'static> {
    let ctx = StaticContext::new()
        .namespace("rsm", RSM)
        .namespace("qdt", QDT)
        .namespace("ram", RAM)
        .namespace("udt", UDT)
        .resolver(&DocumentFunction);

    (1..=45).fold(ctx, |ctx, i| {
        ctx.variable(QName::local(format!("codeValue{i}")))
    })
}

/// Declares `document#1` without providing it.
struct DocumentFunction;

impl FunctionSignatures for DocumentFunction {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(FN_NAMESPACE, "document") && arity == 1
    }
}

/// Resolves the entities the corpus file is written with: the five predefined ones and the
/// character references for line feed and carriage return.
fn unescape(line: &str) -> String {
    line.replace("&#10;", "\n")
        .replace("&#13;", "\r")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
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
