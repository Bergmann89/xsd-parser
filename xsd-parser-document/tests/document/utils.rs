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
