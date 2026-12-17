use xsd_parser_types::xml::SimpleValue;
use xsd_parser_xpath::{AtomicValue, FunctionBody, FunctionDefinition, FunctionResult, QName};

pub(crate) use crate::corpus::{corpus, factur_x_context, DocumentFunction, RAM, RSM};

/// The function `name` in `namespace` with untyped parameters, the declared `result` type and a
/// `body` that is one sequence expression.
pub(crate) fn function(
    namespace: &str,
    name: &str,
    params: &[&str],
    result: Option<&str>,
    body: &str,
) -> FunctionDefinition {
    FunctionDefinition {
        name: QName::new(namespace, name),
        params: params
            .iter()
            .map(|param| (QName::local(*param), None))
            .collect(),
        result: result.map(str::to_owned),
        body: FunctionBody {
            variables: Vec::new(),
            result: FunctionResult::Sequence {
                select: body.into(),
            },
        },
        namespaces: Vec::new(),
    }
}

/// The text of an `xs:string` value, `None` for a value of any other type.
pub(crate) fn as_string(value: &AtomicValue) -> Option<String> {
    match value {
        AtomicValue::Typed(typed) => match typed.value() {
            SimpleValue::String(text) => Some(text.clone()),
            _ => None,
        },
        AtomicValue::Untyped(_) => None,
    }
}

/// The value of an `xs:boolean`, `None` for a value of any other type.
pub(crate) fn as_boolean(value: &AtomicValue) -> Option<bool> {
    match value {
        AtomicValue::Typed(typed) => match typed.value() {
            SimpleValue::Boolean(boolean) => Some(*boolean),
            _ => None,
        },
        AtomicValue::Untyped(_) => None,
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
macro_rules! string {
    ($expr:expr) => {{
        let value = $crate::utils::one!($expr);

        $crate::utils::as_string(&value).unwrap_or_else(|| panic!("{}: {value:?}", $expr))
    }};
}

/// The boolean result of `$expr`.
macro_rules! boolean {
    ($expr:expr) => {{
        let value = $crate::utils::one!($expr);

        $crate::utils::as_boolean(&value).unwrap_or_else(|| panic!("{}: {value:?}", $expr))
    }};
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
        xsd_parser_xpath::AtomicValue::from(
            <xsd_parser_types::xml::Decimal as std::str::FromStr>::from_str($text).unwrap(),
        )
    };
}

pub(crate) use dec;
pub(crate) use {boolean, err, eval, eval_with, one, string, value};
