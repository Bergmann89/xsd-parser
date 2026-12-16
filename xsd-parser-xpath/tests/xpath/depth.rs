//! The deepest accepted program of each kind runs on the 2 MiB stack of a spawned thread in a
//! debug build, through compile, projection, accumulators and evaluation; one level more is an
//! error, and the flat lists stay unlimited.

use std::error::Error;
use std::fmt::Write as _;
use std::thread::Builder;

use roxmltree::Document;
use xsd_parser_xpath::stream::{
    evaluate_rox, NodeStore, NodeType, Outcome, Pattern, Query, QueryId, QueryPlan, QuerySink,
    RoxStore,
};
use xsd_parser_xpath::{
    CompileError, DynamicContext, Expr, FunctionBody, FunctionDefinition, FunctionError,
    FunctionLibrary, FunctionResult, FunctionValue, FunctionVariable, Program, QName, RoxNode,
    StaticContext, XNode, MAX_NESTING_DEPTH, MAX_PROGRAM_DEPTH,
};

const XML: &str = "<r><a/><a/></r>";

/// The stack of a thread the standard library spawns.
const STACK: usize = 2 * 1024 * 1024;

/// Operands of the flat lists, far beyond what any stack could take if they were nested.
const FLAT: usize = 10_000;

/// Operands of the flat lists that are planned too: planning is not linear in the operands.
const FLAT_PLANNED: usize = 1_000;

#[test]
fn the_deepest_expression_of_each_kind_fits_the_stack() {
    // The parser limits the nesting of the first three kinds, the compiler the rest.
    let kinds: [(&str, CaseOf, Run); 10] = [
        ("parentheses", parentheses, Run::Rejected),
        ("if", ifs, Run::Rejected),
        ("for in for", nested_fors, Run::Rejected),
        ("operators in parentheses", operators, Run::Rejected),
        ("every operator in parentheses", heavy, Run::TooDeep),
        (
            "bindings in parentheses",
            parenthesized_bindings,
            Run::TooDeep,
        ),
        (
            "for bindings",
            |n| for_bindings("for", "$v{} in 1", "return 1", n),
            Run::TooDeep,
        ),
        (
            "let bindings",
            |n| for_bindings("let", "$v{} := 1", "return 1", n),
            Run::TooDeep,
        ),
        (
            "some bindings",
            |n| for_bindings("some", "$v{} in 1", "satisfies 1", n),
            Run::TooDeep,
        ),
        (
            "every bindings",
            |n| for_bindings("every", "$v{} in 1", "satisfies 1", n),
            Run::TooDeep,
        ),
    ];

    for (kind, case, above) in kinds {
        let deepest = deepest(case);

        assert_ne!(deepest, 0, "{kind}");
        assert_eq!(run(case(deepest + 1)), above, "{kind}");
        assert_eq!(run(case(deepest)), Run::Fits, "{kind}");
    }
}

#[test]
fn bindings_and_expressions_share_one_budget() {
    let with = |n: usize| {
        let mut case = for_bindings("for", "$v{} in 1", "return 1", n);
        case.test = format!(
            "{}{}{}",
            "1 or 1 and 1 = 1 + 1 * (".repeat(3),
            case.test,
            ")".repeat(3)
        );

        case
    };
    let alone = deepest(|n| for_bindings("for", "$v{} in 1", "return 1", n));
    let deepest = deepest(with);

    // `or`, `and`, `=`, `+` and `*` are one level each
    assert_eq!(deepest + 3 * 5, alone);
    assert_eq!(run(with(deepest + 1)), Run::TooDeep);
    assert_eq!(run(with(deepest)), Run::Fits);
}

#[test]
fn nested_binding_clauses_are_rejected_before_the_stack_is_used_up() {
    let clauses = [
        ("for", "$v{} in 1", "return "),
        ("let", "$v{} := 1", "return "),
        ("some", "$v{} in 1", "satisfies "),
        ("every", "$v{} in 1", "satisfies "),
    ];

    for (keyword, binding, end) in clauses {
        let case = nested_clauses(keyword, binding, end, MAX_PROGRAM_DEPTH, 8);
        assert_eq!(run(expression(case.clone())), Run::TooDeep, "{keyword}");

        let function = function_case(FunctionBody {
            variables: (0..MAX_PROGRAM_DEPTH - 8)
                .map(|i| variable(i, "$p".into()))
                .collect(),
            result: select(&case),
        });
        assert_eq!(run(function), Run::TooDeep, "{keyword} in a function");
    }
}

#[test]
fn the_deepest_function_of_each_kind_fits_the_stack() {
    let kinds: [(&str, CaseOf); 5] = [
        ("variables", variables),
        ("bodies", bodies),
        ("choose in choose", chooses),
        ("recursion with variables", recursion),
        ("bindings around the deepest function", deep_call),
    ];

    for (kind, case) in kinds {
        let deepest = deepest(case);

        assert!(deepest >= MAX_PROGRAM_DEPTH / 4, "{kind}: {deepest}");
        assert_eq!(run(case(deepest + 1)), Run::TooDeep, "{kind}");
        assert_eq!(run(case(deepest)), Run::Fits, "{kind}");
    }
}

#[test]
fn flat_lists_are_not_limited() {
    let lists = |count: usize| {
        let operands = |separator: &str| vec!["a"; count].join(separator);

        [
            operands(" or "),
            operands(" and "),
            operands(", "),
            operands(" + "),
            operands(" | "),
            operands("/"),
            operands(" || "),
            operands(" ! "),
            format!("a{}", "[1]".repeat(count)),
        ]
    };

    for test in lists(FLAT) {
        let case = Case {
            planned: false,
            ..expression(test.clone())
        };

        assert_eq!(run(case), Run::Fits, "{}", &test[..20]);
    }

    for test in lists(FLAT_PLANNED) {
        assert_eq!(run(expression(test.clone())), Run::Fits, "{}", &test[..20]);
    }
}

#[test]
fn flat_when_branches_are_not_limited() {
    let when = (0..FLAT)
        .map(|n| (format!("$p = {n}"), body("1")))
        .collect();
    let case = Case {
        planned: false,
        ..function_case(FunctionBody {
            variables: Vec::new(),
            result: FunctionResult::Choose {
                when,
                otherwise: Some(Box::new(body("2"))),
            },
        })
    };

    assert_eq!(run(case), Run::Fits);
}

/// The case of a size `n`.
type CaseOf = fn(usize) -> Case;

/// A test expression and the functions it calls.
struct Case {
    test: String,
    definitions: Vec<FunctionDefinition>,
    /// Whether the query plans run, too, not only compile and evaluate.
    planned: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Run {
    /// Compiled and ran on the context without exhausting the stack.
    Fits,
    /// Compiled to an error that names the depth.
    TooDeep,
    /// Any other error before the run.
    Rejected,
}

fn parentheses(n: usize) -> Case {
    expression(format!("{}1{}", "(".repeat(n), ")".repeat(n)))
}

fn ifs(n: usize) -> Case {
    expression(format!(
        "{}1{}",
        "if (1) then ".repeat(n),
        " else 2".repeat(n)
    ))
}

fn nested_fors(n: usize) -> Case {
    let mut test = String::new();
    for i in 0..n {
        let _ = write!(test, "for $v{i} in 1 return ");
    }

    expression(test + "1")
}

fn operators(n: usize) -> Case {
    expression(format!(
        "{}1{}",
        "1 or 1 and 1 = 1 + 1 * (".repeat(n),
        ")".repeat(n)
    ))
}

/// `keyword`, `n` bindings written as `binding` with the number at `{}`, then `end`.
fn for_bindings(keyword: &str, binding: &str, end: &str, n: usize) -> Case {
    let clause: Vec<_> = (0..n)
        .map(|i| binding.replace("{}", &i.to_string()))
        .collect();

    expression(format!("{keyword} {} {end}", clause.join(", ")))
}

/// `repeat` clauses of `n` bindings each, nested in the return expression of the one before.
fn nested_clauses(keyword: &str, binding: &str, end: &str, n: usize, repeat: usize) -> String {
    let clause = |_| {
        let bindings: Vec<_> = (0..n)
            .map(|i| binding.replace("{}", &i.to_string()))
            .collect();

        format!("{keyword} {} {end}", bindings.join(", "))
    };

    (0..repeat).map(clause).collect::<String>() + "1"
}

fn variables(n: usize) -> Case {
    let variables = (0..n)
        .map(|i| {
            variable(
                i,
                if i == 0 {
                    "$p".into()
                } else {
                    format!("$v{}", i - 1)
                },
            )
        })
        .collect();

    function_case(FunctionBody {
        variables,
        result: select("$p"),
    })
}

fn bodies(n: usize) -> Case {
    function_case((0..n).fold(body("1"), |inner, _| FunctionBody {
        variables: vec![FunctionVariable {
            name: QName::local("v"),
            type_: None,
            value: FunctionValue::Body(Box::new(inner)),
        }],
        result: select("$v"),
    }))
}

fn chooses(n: usize) -> Case {
    function_case((0..n).fold(body("1"), |inner, _| FunctionBody {
        variables: Vec::new(),
        result: FunctionResult::Choose {
            when: vec![("$p = 1".into(), inner)],
            otherwise: None,
        },
    }))
}

/// A function with `n` variables that calls itself until the evaluation depth is exhausted.
fn recursion(n: usize) -> Case {
    let variables = (0..n)
        .map(|i| {
            variable(
                i,
                if i == 0 {
                    "$p".into()
                } else {
                    format!("$v{}", i - 1)
                },
            )
        })
        .collect();
    let mut case = function_case(FunctionBody {
        variables,
        result: select("u:f($p + 1)"),
    });
    case.test = "u:f(1)".into();

    case
}

/// The deepest nesting of expressions the parser accepts around `n` bindings.
fn parenthesized_bindings(n: usize) -> Case {
    let levels = MAX_NESTING_DEPTH - 2;
    let mut case = for_bindings("for", "$v{} in 1", "return 1", n);
    case.test = format!("{}{}{}", "(".repeat(levels), case.test, ")".repeat(levels));

    case
}

/// Every kind of operator once around the nested expression.
fn heavy(n: usize) -> Case {
    expression(format!(
        "{}1{}",
        "1 or 1 and 1 = 1 || 1 to 1 + 1 * 1 | 1 intersect - (".repeat(n),
        ") cast as xs:integer? castable as xs:integer? treat as item()* instance of item()*"
            .repeat(n)
    ))
}

/// `n` bindings around a call of the function with the deepest body.
fn deep_call(n: usize) -> Case {
    let variables = (0..MAX_PROGRAM_DEPTH - 3)
        .map(|i| {
            variable(
                i,
                if i == 0 {
                    "$p".into()
                } else {
                    format!("$v{}", i - 1)
                },
            )
        })
        .collect();
    let mut case = function_case(FunctionBody {
        variables,
        result: select("u:f($p + 1)"),
    });
    case.test = for_bindings("for", "$v{} in 1", "return u:f(1)", n).test;

    case
}

fn expression(test: String) -> Case {
    Case {
        test,
        definitions: Vec::new(),
        planned: true,
    }
}

fn function_case(body: FunctionBody) -> Case {
    Case {
        test: "u:f(1)".into(),
        definitions: vec![definition(body)],
        planned: true,
    }
}

fn definition(body: FunctionBody) -> FunctionDefinition {
    FunctionDefinition {
        name: QName::new("urn:u", "f"),
        params: vec![(QName::local("p"), None)],
        result: None,
        body,
        namespaces: Vec::new(),
    }
}

fn body(text: &str) -> FunctionBody {
    FunctionBody {
        variables: Vec::new(),
        result: select(text),
    }
}

fn select(text: &str) -> FunctionResult {
    FunctionResult::Sequence {
        select: text.into(),
    }
}

fn variable(index: usize, select: String) -> FunctionVariable {
    FunctionVariable {
        name: QName::local(format!("v{index}")),
        type_: None,
        value: FunctionValue::Select(select),
    }
}

/// The largest `n` for which `case(n)` is accepted.
fn deepest<TCase>(case: TCase) -> usize
where
    TCase: Fn(usize) -> Case,
{
    (1..=2 * MAX_PROGRAM_DEPTH)
        .take_while(|&n| run(case(n)) == Run::Fits)
        .last()
        .unwrap_or(0)
}

/// Runs `case` in a thread with the stack of a spawned thread.
fn run(case: Case) -> Run {
    Builder::new()
        .stack_size(STACK)
        .spawn(move || match run_compiled(&case) {
            Ok(()) => Run::Fits,
            Err(Rejection::TooDeep) => Run::TooDeep,
            Err(Rejection::Other) => Run::Rejected,
        })
        .and_then(|handle| handle.join().map_err(|_| std::io::ErrorKind::Other.into()))
        .unwrap_or(Run::Rejected)
}

enum Rejection {
    TooDeep,
    Other,
}

impl<TError> From<TError> for Rejection
where
    TError: Into<Box<dyn Error>>,
{
    fn from(_: TError) -> Self {
        Self::Other
    }
}

fn run_compiled(case: &Case) -> Result<(), Rejection> {
    let mut ctx = StaticContext::new().namespace("u", "urn:u");
    if !case.definitions.is_empty() {
        let library = FunctionLibrary::compile(case.definitions.clone(), &ctx).map_err(
            |error| match error {
                FunctionError::TooDeep { .. } => Rejection::TooDeep,
                _ => Rejection::Other,
            },
        )?;
        ctx = ctx.library(library);
    }

    let program =
        Program::compile(&Expr::parse(&case.test)?, &ctx).map_err(|error| match error {
            CompileError::TooDeep => Rejection::TooDeep,
            _ => Rejection::Other,
        })?;
    let context = Pattern::compile(&Expr::parse("/r")?, &ctx)?;
    let copy = program.clone();
    let _ = format!("{copy:?}");

    let document = Document::parse(XML)?;
    let _ = program.evaluate(&DynamicContext::new(RoxNode::root(&document)));
    if !case.planned {
        return Ok(());
    }

    for plan in [
        QueryPlan::new(vec![Query::new()
            .with_context(context.clone())
            .with_expression(program.clone())]),
        QueryPlan::with_accumulators(vec![Query::new()
            .with_context(context)
            .with_expression(program)]),
    ] {
        let mut sink = Ignore;
        evaluate_rox(
            &plan,
            RoxNode::root(&document),
            &mut RoxStore::new(&document),
            &mut sink,
            None,
        );
    }

    Ok(())
}

struct Ignore;

impl<TStore> QuerySink<TStore> for Ignore
where
    TStore: NodeStore,
{
    type Tag = ();

    fn candidate(&mut self, _: QueryId, _: TStore::Handle, _: NodeType<'_, TStore>) {}

    fn result<'n, TNode>(&mut self, _: QueryId, _: usize, (): &(), _: Outcome<'_, 'n, TNode>)
    where
        TNode: XNode<'n>,
    {
    }
}
