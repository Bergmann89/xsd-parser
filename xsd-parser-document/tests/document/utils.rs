use std::error::Error;

use xsd_parser_document::Document;
use xsd_parser_xpath::{
    AtomicValue, DynamicContext, Expr, NodeKind, Program, StaticContext, XNode,
};

/// Evaluates `expr` with the document node of the arena built from `xml` as context and returns
/// the atomic values.
pub(crate) fn eval(xml: &str, expr: &str) -> Result<Vec<AtomicValue>, Box<dyn Error>> {
    let doc = Document::from_reader(xml.as_bytes())?;
    let sequence =
        program(expr, &StaticContext::new())?.evaluate(&DynamicContext::new(doc.root_node()))?;

    Ok(sequence.atomize())
}

/// Compiles `source` in `ctx`.
pub(crate) fn program(source: &str, ctx: &StaticContext<'_>) -> Result<Program, Box<dyn Error>> {
    Ok(Program::compile(&Expr::parse(source)?, ctx)?)
}

/// The path of `node`: `/`, `/a[1]/b[2]`, `/a[1]/@id`, `/a[1]/text()[2]`. The position counts the
/// preceding siblings of the same kind and name.
pub(crate) fn path<'a, TNode>(node: TNode) -> String
where
    TNode: XNode<'a>,
{
    path_with(node, &|node| {
        let before = node.parent().map_or(0, |parent| {
            parent
                .children()
                .take_while(|sibling| *sibling != node)
                .filter(|sibling| sibling.kind() == node.kind() && sibling.name() == node.name())
                .count()
        });

        before + 1
    })
}

/// Like [`path`] with the position of an element or text step given by `position`.
pub(crate) fn path_with<'a, TNode>(node: TNode, position: &dyn Fn(TNode) -> usize) -> String
where
    TNode: XNode<'a>,
{
    let Some(parent) = node.parent() else {
        return "/".to_owned();
    };

    let head = match parent.parent() {
        Some(_) => path_with(parent, position),
        None => String::new(),
    };

    let local = node.name().map_or("", |name| name.local);
    let step = match node.kind() {
        NodeKind::Attribute => format!("@{local}"),
        NodeKind::Text => format!("text()[{}]", position(node)),
        NodeKind::Document | NodeKind::Element => format!("{local}[{}]", position(node)),
    };

    format!("{head}/{step}")
}
