use xsd_parser_xpath::{FunctionSignatures, QName, StaticContext, FN_NAMESPACE};

pub(crate) const RSM: &str = "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100";
pub(crate) const QDT: &str = "urn:un:unece:uncefact:data:standard:QualifiedDataType:100";
pub(crate) const RAM: &str =
    "urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100";
pub(crate) const UDT: &str = "urn:un:unece:uncefact:data:standard:UnqualifiedDataType:100";

pub(crate) fn corpus() -> Vec<String> {
    include_str!("../xpaths")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(unescape)
        .collect()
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

/// Factur-X prefixes, the Schematron `let` variables of the corpus and the declared `document#1`.
pub(crate) fn factur_x_context() -> StaticContext<'static> {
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

/// Declares `document#1` for programs that are only compiled.
pub(crate) struct DocumentFunction;

impl FunctionSignatures for DocumentFunction {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(FN_NAMESPACE, "document") && arity == 1
    }
}

/// Evaluates `$expr` against the document `$xml`. `$configure` builds the dynamic context from
/// the default one, which it sees as `$ctx`. Yields `Result<Vec<AtomicValue>, EvalError>`; a node
/// in the result fails the calling test, node results are checked with the tests' own `names`.
macro_rules! eval_with {
    ($xml:expr, $expr:expr, $ctx:ident => $configure:expr) => {{
        let expr: &str = $expr;
        let doc = ::roxmltree::Document::parse($xml).unwrap();
        let ctx = $crate::utils::factur_x_context()
            .namespace("p", "urn:p")
            .namespace("q", "urn:q")
            .variable(xsd_parser_xpath::QName::local("v"));
        let program =
            xsd_parser_xpath::Program::compile(&xsd_parser_xpath::Expr::parse(expr).unwrap(), &ctx)
                .unwrap();
        let $ctx = xsd_parser_xpath::DynamicContext::new(xsd_parser_xpath::RoxNode::root(&doc));
        let context = $configure;
        let result = program.evaluate(&context);

        result.map(|sequence| {
            sequence
                .into_items()
                .into_iter()
                .map(|item| match item {
                    xsd_parser_xpath::Item::Atomic(value) => value,
                    xsd_parser_xpath::Item::Node(node) => {
                        panic!("{expr}: unexpected node {node:?}")
                    }
                })
                .collect::<Vec<_>>()
        })
    }};
}

/// Like `eval_with!` without configuring the context.
macro_rules! eval {
    ($xml:expr, $expr:expr) => {
        $crate::utils::eval_with!($xml, $expr, ctx => ctx)
    };
}

/// The values of `$expr` on the `XML` constant of the calling module; a dynamic error fails the
/// calling test.
macro_rules! value {
    ($expr:expr) => {{
        let expr: &str = $expr;

        $crate::utils::eval!(XML, expr).unwrap_or_else(|err| panic!("{expr}: {err}"))
    }};
}

/// The single value of `$expr` on the `XML` constant of the calling module.
macro_rules! one {
    ($expr:expr) => {{
        let expr: &str = $expr;
        let mut values = $crate::utils::value!(expr);
        assert_eq!(values.len(), 1, "{expr}: {values:?}");

        values.remove(0)
    }};
}

/// The string result of `$expr`.
macro_rules! s {
    ($expr:expr) => {
        match $crate::utils::one!($expr) {
            xsd_parser_xpath::AtomicValue::String(s) => s,
            other => panic!("{}: {other:?}", $expr),
        }
    };
}

/// The boolean result of `$expr`.
macro_rules! b {
    ($expr:expr) => {
        match $crate::utils::one!($expr) {
            xsd_parser_xpath::AtomicValue::Boolean(b) => b,
            other => panic!("{}: {other:?}", $expr),
        }
    };
}

/// The error code `$expr` fails with on the `XML` constant of the calling module.
macro_rules! err {
    ($expr:expr) => {
        $crate::utils::eval!(XML, $expr).unwrap_err().code
    };
}

/// An `xs:decimal` value from its lexical form.
macro_rules! dec {
    ($text:expr) => {
        xsd_parser_xpath::AtomicValue::Decimal(
            <rust_decimal::Decimal as std::str::FromStr>::from_str($text).unwrap(),
        )
    };
}

pub(crate) use dec;
pub(crate) use {b, err, eval, eval_with, one, s, value};
