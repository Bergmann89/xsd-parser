//! The Factur-X `XPath` corpus and its static context, shared by the test crates of the workspace.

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
