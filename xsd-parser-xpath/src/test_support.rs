//! Test-only helpers shared by the unit tests of several modules.

use std::error::Error;

use crate::{
    Expr, FunctionBody, FunctionDefinition, FunctionResult, FunctionSignatures, Program, QName,
    StaticContext, FN_NAMESPACE,
};

/// Declares `document#1` without providing it.
pub(crate) struct DocumentFunction;

impl FunctionSignatures for DocumentFunction {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(FN_NAMESPACE, "document") && arity == 1
    }
}

/// Compiles `source` in `ctx`.
pub(crate) fn compile(source: &str, ctx: &StaticContext<'_>) -> Result<Program, Box<dyn Error>> {
    Ok(Program::compile(&Expr::parse(source)?, ctx)?)
}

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
