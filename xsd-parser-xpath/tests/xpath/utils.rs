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
