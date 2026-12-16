//! User functions compiled once and shared by every program that calls them.
//!
//! A [`FunctionLibrary`] holds the bodies of the functions as one [`Ir`] each: variables are
//! nested `let` expressions, a `choose` is one `if` expression with a branch per `when` and a
//! declared type is an [`Ir::Convert`]. A call evaluates its arguments in the scope of the caller
//! and runs the body in a frame of its own that sees the parameters, the function variables and
//! the global variables of the dynamic context, nothing else.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::slice::from_ref;
use std::sync::Arc;

use thiserror::Error;

use crate::ast::{Expr, ParseError, SequenceType as AstSequenceType};
use crate::node::QName;
use crate::value::AtomicValue;

use super::compile::{Compiler, MAX_PROGRAM_DEPTH};
use super::ir::{FunctionRef, Ir, SequenceType};
use super::{CompileError, StaticContext};

/// A function as the host declares it, the shape of an `xsl:function`.
///
/// The text of every expression and every type is parsed and compiled by
/// [`FunctionLibrary::compile`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionDefinition {
    /// The expanded name of the function.
    pub name: QName,
    /// The parameters in order: the expanded name and the declared `as` type.
    pub params: Vec<(QName, Option<String>)>,
    /// The declared `as` type of the result.
    pub result: Option<String>,
    /// The variables and the result expression of the function.
    pub body: FunctionBody,
    /// The prefixes in scope of the definition, over the ones of the static context.
    pub namespaces: Vec<(String, String)>,
}

/// The variables of a function body and the expression they lead to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionBody {
    /// The variables in order, each sees the ones before it.
    pub variables: Vec<FunctionVariable>,
    /// The value of the body.
    pub result: FunctionResult,
}

/// A variable of a function body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionVariable {
    /// The expanded name of the variable.
    pub name: QName,
    /// The declared `as` type.
    pub type_: Option<String>,
    /// The value of the variable.
    pub value: FunctionValue,
}

/// The value of a [`FunctionVariable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FunctionValue {
    /// An expression (`select`).
    Select(String),
    /// A string (text content).
    Text(String),
    /// A body of its own, with variables and a result.
    Body(Box<FunctionBody>),
}

/// The value of a [`FunctionBody`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FunctionResult {
    /// An expression (`select`).
    Sequence {
        /// The expression.
        select: String,
    },
    /// `xsl:choose`: the body of the first `when` whose test holds, otherwise the one of
    /// `otherwise`, the empty sequence if there is none.
    Choose {
        /// The tests with their bodies in order.
        when: Vec<(String, FunctionBody)>,
        /// The body taken if no test holds.
        otherwise: Option<Box<FunctionBody>>,
    },
}

/// User functions compiled once, shared by every program that calls them.
#[derive(Debug)]
pub struct FunctionLibrary {
    /// The functions in the order of their definitions.
    functions: Vec<Function>,
}

impl FunctionLibrary {
    /// Parses and compiles every body against `ctx`: the namespaces, the declared global
    /// variables and the host functions. The functions may call each other and themselves.
    ///
    /// # Errors
    ///
    /// Fails with the position of the offending definition if a body or a type does not parse or
    /// compile, or if two definitions have the same name and arity. A body that reads the focus
    /// (`.`, a relative step, `/`) does not compile: a function has no focus.
    pub fn compile(
        definitions: Vec<FunctionDefinition>,
        ctx: &StaticContext<'_>,
    ) -> Result<Arc<Self>, FunctionError> {
        let mut signatures: Vec<(QName, usize)> = Vec::new();
        for (function, definition) in definitions.iter().enumerate() {
            let signature = (definition.name.clone(), definition.params.len());
            if signatures.contains(&signature) {
                return Err(FunctionError::Duplicate { function });
            }

            signatures.push(signature);
        }

        let mut functions = Vec::new();
        for (function, definition) in definitions.into_iter().enumerate() {
            let compiled = Function::compile(definition, ctx, &signatures)
                .map_err(|error| error.at(function))?;
            functions.push(compiled);
        }

        let mut library = Self { functions };
        library.derive_facts();

        Ok(Arc::new(library))
    }

    pub(crate) fn lookup(&self, name: &QName, arity: usize) -> Option<usize> {
        self.functions
            .iter()
            .position(|function| function.name == *name && function.params.len() == arity)
    }

    pub(crate) fn function(&self, index: usize) -> Option<&Function> {
        self.functions.get(index)
    }

    pub(crate) fn result(&self, index: usize) -> Option<&SequenceType> {
        self.function(index)?.result.as_ref()
    }

    /// Whether the function atomizes every argument. A function that does not exist is not.
    pub(crate) fn is_atomic(&self, index: usize) -> bool {
        self.function(index).is_some_and(|function| function.atomic)
    }

    pub(crate) fn globals(&self, index: usize) -> &BTreeSet<QName> {
        static NONE: BTreeSet<QName> = BTreeSet::new();

        self.function(index)
            .map_or(&NONE, |function| &function.globals)
    }

    pub(crate) fn calls_host(&self, index: usize) -> bool {
        self.function(index)
            .is_some_and(|function| function.calls_host)
    }

    /// Derives what the calls between the functions add to every function: the global variables
    /// it reads, whether it reaches the host, and the class.
    fn derive_facts(&mut self) {
        let calls: Vec<Vec<usize>> = self
            .functions
            .iter()
            .map(|function| function.body.local_calls())
            .collect();
        loop {
            let mut changed = false;
            for (caller, callees) in calls.iter().enumerate() {
                for &callee in callees {
                    let Some((globals, host)) = self
                        .function(callee)
                        .map(|function| (function.globals.clone(), function.calls_host))
                    else {
                        continue;
                    };

                    let Some(function) = self.functions.get_mut(caller) else {
                        continue;
                    };

                    let known = function.globals.len();
                    function.globals.extend(globals);
                    changed |= function.globals.len() != known || (host && !function.calls_host);
                    function.calls_host |= host;
                }
            }

            if !changed {
                break;
            }
        }

        let mut atomic = vec![true; self.functions.len()];
        loop {
            let next: Vec<bool> = self
                .functions
                .iter()
                .map(|function| function.atomizes_params(&atomic))
                .collect();
            if next == atomic {
                break;
            }

            atomic = next;
        }

        for (function, atomic) in self.functions.iter_mut().zip(atomic) {
            function.atomic = atomic;
        }
    }
}

/// An error of [`FunctionLibrary::compile`]; `function` is the position of the definition.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FunctionError {
    /// A body or a type does not parse.
    #[error("a body or a type of function {function} does not parse")]
    Parse {
        /// The position of the definition.
        function: usize,
        /// What is wrong.
        #[source]
        error: ParseError,
    },

    /// A body or a type does not compile.
    #[error("a body or a type of function {function} does not compile")]
    Compile {
        /// The position of the definition.
        function: usize,
        /// What is wrong.
        #[source]
        error: CompileError,
    },

    /// Bodies, variables and expressions are nested deeper than [`MAX_PROGRAM_DEPTH`].
    #[error(
        "function {function}: bodies, variables and expressions are nested deeper than {}",
        MAX_PROGRAM_DEPTH
    )]
    TooDeep {
        /// The position of the definition.
        function: usize,
    },

    /// A definition has the name and arity of an earlier one.
    #[error("function {function} has the name and arity of an earlier definition")]
    Duplicate {
        /// The position of the second definition.
        function: usize,
    },
}

/// A compiled function.
#[derive(Debug)]
pub(crate) struct Function {
    /// The expanded name.
    name: QName,
    /// The parameters in order.
    pub(crate) params: Vec<Param>,
    /// The declared result type.
    result: Option<SequenceType>,
    /// The body, converted to the result type.
    pub(crate) body: Ir,
    /// The global variables the body reads, the functions it calls included.
    globals: BTreeSet<QName>,
    /// Whether the body or a function it calls calls a host function.
    calls_host: bool,
    /// Whether every use of every parameter atomizes it, see [`Function::atomizes_params`].
    atomic: bool,
}

/// A parameter of a compiled function.
#[derive(Debug)]
pub(crate) struct Param {
    /// The expanded name.
    pub(crate) name: QName,
    /// The declared type the argument is converted to.
    pub(crate) type_: Option<SequenceType>,
}

impl Function {
    /// Compiles one function: its variables in order, each visible to the later ones, then the
    /// result. `signatures` are the names and arities of all functions of the library, so the body
    /// can call any of them.
    fn compile(
        definition: FunctionDefinition,
        ctx: &StaticContext<'_>,
        signatures: &[(QName, usize)],
    ) -> Result<Self, BodyError> {
        let ctx = definition
            .namespaces
            .iter()
            .fold(ctx.clone(), |ctx, (prefix, uri)| ctx.namespace(prefix, uri));
        let mut compiler = Compiler::for_body(&ctx, signatures);
        let mut params = Vec::new();
        for (name, type_) in &definition.params {
            params.push(Param {
                name: name.clone(),
                type_: compiler.parsed_type(type_.as_deref())?,
            });
        }

        let result = compiler.parsed_type(definition.result.as_deref())?;
        let names: Vec<QName> = params.iter().map(|param| param.name.clone()).collect();
        let body = compiler.scoped(&names, |compiler| {
            let body = definition.body.compile(compiler)?;

            Ok::<_, BodyError>(match &result {
                Some(type_) => Ir::Convert {
                    expr: Box::new(body),
                    type_: type_.clone(),
                },
                None => body,
            })
        })?;

        if body.uses_focus() {
            return Err(CompileError::unsupported("focus in a function body").into());
        }

        if body.depth() > MAX_PROGRAM_DEPTH {
            return Err(BodyError::TooDeep);
        }

        let mut free = BTreeSet::new();
        body.free_variables(&mut names.clone(), &mut free);
        let calls_host = body.calls_host();

        Ok(Self {
            name: definition.name,
            params,
            result,
            body,
            globals: free,
            calls_host,
            atomic: false,
        })
    }

    /// Whether the function atomizes every argument: no parameter is used other than atomized and
    /// every parameter type is atomic or absent. `atomic` holds the classes assumed for the
    /// functions it calls, itself included.
    fn atomizes_params(&self, atomic: &[bool]) -> bool {
        self.params.iter().all(|param| {
            param.type_.as_ref().is_none_or(SequenceType::is_atomic)
                && !matches!(&self.body, Ir::Var { name } if *name == param.name)
                && self.body.atomizes_variable(&param.name, atomic)
        })
    }
}

impl Ir {
    /// The functions of the library of the running frame the expression calls.
    fn local_calls(&self) -> Vec<usize> {
        let calls = RefCell::new(Vec::new());
        self.any(&|ir| {
            if let Ir::Call {
                function: FunctionRef::Local(index),
                ..
            } = ir
            {
                calls.borrow_mut().push(*index);
            }

            false
        });

        calls.into_inner()
    }

    /// Whether every read of the variable `name` in the expression is an operand that is atomized.
    fn atomizes_variable(&self, name: &QName, atomic: &[bool]) -> bool {
        let atomized = self.atomizes_operands(atomic);

        self.operands()
            .into_iter()
            .chain(self.predicates())
            .all(|operand| match operand {
                Ir::Var { name: read } if read == name => atomized,
                other => other.atomizes_variable(name, atomic),
            })
    }

    /// Whether the expression atomizes its operands.
    fn atomizes_operands(&self, atomic: &[bool]) -> bool {
        match self {
            Ir::Range { .. }
            | Ir::Arithmetic { .. }
            | Ir::Unary { .. }
            | Ir::GeneralCompare { .. }
            | Ir::ValueCompare { .. }
            | Ir::Cast { .. } => true,
            Ir::Convert { type_, .. } => type_.is_atomic(),
            Ir::Call { function, .. } => match function {
                FunctionRef::BuiltIn(function) => function.atomizes_arguments(),
                FunctionRef::Regex(_) => true,
                FunctionRef::User(user) => user.is_atomic(),
                FunctionRef::Local(index) => atomic.get(*index).copied().unwrap_or(false),
                FunctionRef::Host(_) => false,
            },
            _ => false,
        }
    }
}

impl FunctionBody {
    /// Compiles the variables as nested `let` expressions around the result.
    fn compile(&self, compiler: &mut Compiler<'_>) -> Result<Ir, BodyError> {
        Self::compile_variables(compiler, &self.variables, &self.result)
    }

    /// `variables` as nested `let` expressions around the `result`.
    fn compile_variables(
        compiler: &mut Compiler<'_>,
        variables: &[FunctionVariable],
        result: &FunctionResult,
    ) -> Result<Ir, BodyError> {
        let Some((variable, rest)) = variables.split_first() else {
            return result.compile(compiler);
        };

        compiler.nested(|compiler| {
            let value = match &variable.value {
                FunctionValue::Select(select) => compiler.parsed_expr(select)?,
                FunctionValue::Text(text) => Ir::Literal {
                    value: AtomicValue::String(text.clone()),
                },
                FunctionValue::Body(inner) => inner.compile(compiler)?,
            };

            let value = match compiler.parsed_type(variable.type_.as_deref())? {
                Some(type_) => Ir::Convert {
                    expr: Box::new(value),
                    type_,
                },
                None => value,
            };

            let scoped = compiler.scoped(from_ref(&variable.name), |compiler| {
                Self::compile_variables(compiler, rest, result)
            })?;

            Ok(Ir::Let {
                var: variable.name.clone(),
                value: Box::new(value),
                body: Box::new(scoped),
            })
        })
    }
}

impl FunctionResult {
    /// Compiles the result of a function body, a `sequence` or a `choose` with its branches.
    fn compile(&self, compiler: &mut Compiler<'_>) -> Result<Ir, BodyError> {
        match self {
            Self::Sequence { select } => compiler.parsed_expr(select),
            Self::Choose { when, otherwise } => {
                let mut branches = Vec::new();
                for (test, inner) in when {
                    branches.push((
                        compiler.parsed_expr(test)?,
                        compiler.nested(|compiler| inner.compile(compiler))?,
                    ));
                }

                let otherwise = match otherwise {
                    Some(inner) => compiler.nested(|compiler| inner.compile(compiler))?,
                    None => Ir::Empty,
                };

                Ok(Ir::If {
                    branches,
                    otherwise: Box::new(otherwise),
                })
            }
        }
    }
}

impl Compiler<'_> {
    /// The compiled type for the text of an `as` attribute.
    fn parsed_type(&self, text: Option<&str>) -> Result<Option<SequenceType>, BodyError> {
        let Some(text) = text else {
            return Ok(None);
        };

        let parsed = AstSequenceType::parse(text)?;

        Ok(Some(self.sequence_type(&parsed)?))
    }

    /// Parses and compiles the text of an expression.
    fn parsed_expr(&mut self, text: &str) -> Result<Ir, BodyError> {
        let expr = Expr::parse(text)?;

        Ok(self.expr(&expr)?)
    }
}

/// What stops the compilation of one function.
enum BodyError {
    /// An expression is not valid `XPath`.
    Parse(ParseError),
    /// An expression does not compile.
    Compile(CompileError),
    /// Bodies and variables are nested too deep.
    TooDeep,
}

impl BodyError {
    /// The error of the library function at position `function`.
    fn at(self, function: usize) -> FunctionError {
        match self {
            Self::Parse(error) => FunctionError::Parse { function, error },
            Self::Compile(error) => FunctionError::Compile { function, error },
            Self::TooDeep => FunctionError::TooDeep { function },
        }
    }
}

impl From<ParseError> for BodyError {
    fn from(error: ParseError) -> Self {
        Self::Parse(error)
    }
}

impl From<CompileError> for BodyError {
    fn from(error: CompileError) -> Self {
        match error {
            CompileError::TooDeep => Self::TooDeep,
            other => Self::Compile(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use crate::test_support::{compile, function, DocumentFunction};

    use super::{FunctionLibrary, StaticContext};

    #[test]
    fn a_body_calling_the_host_through_another_library_calls_the_host() -> Result<(), Box<dyn Error>>
    {
        let ctx = StaticContext::new()
            .namespace("u", "urn:test:u")
            .namespace("v", "urn:test:v")
            .resolver(&DocumentFunction);
        let first = FunctionLibrary::compile(
            vec![function("urn:test:u", "host", &[], None, "document('x')")],
            &ctx,
        )?;
        let ctx = ctx.library(first);
        let second = FunctionLibrary::compile(
            vec![
                function("urn:test:v", "through", &[], None, "u:host()"),
                function("urn:test:v", "plain", &[], None, "1"),
            ],
            &ctx,
        )?;
        let ctx = ctx.library(second);

        assert!(compile("v:through()", &ctx)?.calls_host());
        assert!(!compile("v:plain()", &ctx)?.calls_host());

        Ok(())
    }
}
