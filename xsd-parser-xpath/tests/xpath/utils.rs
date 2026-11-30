use xsd_parser_xpath::{
    DynamicContext, EvalError, FunctionResolver, QName, Sequence, StaticContext, FN_NAMESPACE,
};

pub(crate) const RSM: &str = "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100";
pub(crate) const QDT: &str = "urn:un:unece:uncefact:data:standard:QualifiedDataType:100";
pub(crate) const RAM: &str =
    "urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100";
pub(crate) const UDT: &str = "urn:un:unece:uncefact:data:standard:UnqualifiedDataType:100";

pub(crate) static RESOLVER: TestResolver = TestResolver;

/// Accepts `document#1` like a Schematron host would; never called in these tests.
pub(crate) struct TestResolver;

impl FunctionResolver for TestResolver {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(FN_NAMESPACE, "document") && arity == 1
    }

    fn call<'a>(
        &'a self,
        name: &QName,
        _args: &[Sequence<'a>],
        _ctx: &DynamicContext<'a>,
    ) -> Result<Sequence<'a>, EvalError> {
        Err(EvalError::new(
            "FODC0002",
            format!("{name} is not available in tests"),
        ))
    }
}

pub(crate) fn corpus() -> Vec<String> {
    include_str!("../xpaths")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| quick_xml::escape::unescape(line).unwrap().into_owned())
        .collect()
}

/// Factur-X prefixes, the Schematron `let` variables of the corpus and the test resolver.
pub(crate) fn factur_x_context() -> StaticContext<'static> {
    let ctx = StaticContext::new()
        .namespace("rsm", RSM)
        .namespace("qdt", QDT)
        .namespace("ram", RAM)
        .namespace("udt", UDT)
        .resolver(&RESOLVER);

    (1..=45).fold(ctx, |ctx, i| {
        ctx.variable(QName::local(format!("codeValue{i}")))
    })
}

/// Evaluates `$expr` against the document `$xml`. `$configure` builds the dynamic context from
/// the default one, which it sees as `$ctx`. Yields `Result<Vec<AtomicValue>, EvalError>`; a node
/// in the result fails the calling test, node results are checked with the tests' own `names`.
#[cfg(feature = "quick-xml")]
macro_rules! eval_with {
    ($xml:expr, $expr:expr, $ctx:ident => $configure:expr) => {{
        let expr: &str = $expr;
        let doc = xsd_parser_xpath::Document::from_reader(($xml).as_bytes()).unwrap();
        let ctx = $crate::utils::factur_x_context()
            .namespace("p", "urn:p")
            .variable(xsd_parser_xpath::QName::local("v"));
        let program =
            xsd_parser_xpath::Program::compile(&xsd_parser_xpath::Expr::parse(expr).unwrap(), &ctx)
                .unwrap();
        let $ctx = xsd_parser_xpath::DynamicContext::new(&doc, doc.root());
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
#[cfg(feature = "quick-xml")]
macro_rules! eval {
    ($xml:expr, $expr:expr) => {
        $crate::utils::eval_with!($xml, $expr, ctx => ctx)
    };
}

/// The values of `$expr` on the `XML` constant of the calling module; a dynamic error fails the
/// calling test.
#[cfg(feature = "quick-xml")]
macro_rules! value {
    ($expr:expr) => {{
        let expr: &str = $expr;

        $crate::utils::eval!(XML, expr).unwrap_or_else(|err| panic!("{expr}: {err}"))
    }};
}

/// The single value of `$expr` on the `XML` constant of the calling module.
#[cfg(feature = "quick-xml")]
macro_rules! one {
    ($expr:expr) => {{
        let expr: &str = $expr;
        let mut values = $crate::utils::value!(expr);
        assert_eq!(values.len(), 1, "{expr}: {values:?}");

        values.remove(0)
    }};
}

/// The string result of `$expr`.
#[cfg(feature = "quick-xml")]
macro_rules! s {
    ($expr:expr) => {
        match $crate::utils::one!($expr) {
            xsd_parser_xpath::AtomicValue::String(s) => s,
            other => panic!("{}: {other:?}", $expr),
        }
    };
}

/// The boolean result of `$expr`.
#[cfg(feature = "quick-xml")]
macro_rules! b {
    ($expr:expr) => {
        match $crate::utils::one!($expr) {
            xsd_parser_xpath::AtomicValue::Boolean(b) => b,
            other => panic!("{}: {other:?}", $expr),
        }
    };
}

/// The error code `$expr` fails with on the `XML` constant of the calling module.
#[cfg(feature = "quick-xml")]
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
#[cfg(feature = "quick-xml")]
pub(crate) use {b, err, eval, eval_with, one, s, value};
