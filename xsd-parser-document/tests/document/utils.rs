/// Evaluates `$expr` with the document node of the arena built from `$xml` as context and
/// returns the atomic values, `Result<Vec<AtomicValue>, EvalError>`.
#[cfg(feature = "quick-xml")]
macro_rules! eval {
    ($xml:expr, $expr:expr) => {{
        let doc = xsd_parser_document::Document::from_reader(($xml).as_bytes()).unwrap();
        let program = xsd_parser_xpath::Program::compile(
            &xsd_parser_xpath::Expr::parse($expr).unwrap(),
            &xsd_parser_xpath::StaticContext::new(),
        )
        .unwrap();

        program
            .evaluate(&xsd_parser_xpath::DynamicContext::new(doc.root_node()))
            .map(|sequence| sequence.atomize())
    }};
}

#[cfg(feature = "quick-xml")]
pub(crate) use eval;

/// Compiles `source` in `ctx`.
#[cfg(feature = "quick-xml")]
pub(crate) fn program(
    source: &str,
    ctx: &xsd_parser_xpath::StaticContext<'_>,
) -> Result<xsd_parser_xpath::Program, Box<dyn std::error::Error>> {
    Ok(xsd_parser_xpath::Program::compile(
        &xsd_parser_xpath::Expr::parse(source)?,
        ctx,
    )?)
}

/// The path of `node`: `/`, `/a[1]/b[2]`, `/a[1]/@id`, `/a[1]/text()[2]`. The position counts the
/// preceding siblings of the same kind and name.
#[cfg(feature = "quick-xml")]
pub(crate) fn path<'a, N>(node: N) -> String
where
    N: xsd_parser_xpath::XNode<'a>,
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
#[cfg(feature = "quick-xml")]
pub(crate) fn path_with<'a, N>(node: N, position: &dyn Fn(N) -> usize) -> String
where
    N: xsd_parser_xpath::XNode<'a>,
{
    use xsd_parser_xpath::NodeKind;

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
