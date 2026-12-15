//! `for`, `let`, quantified and `if` expressions.

use nom::{
    branch::alt, bytes::complete::tag, multi::separated_list1, sequence::preceded, IResult, Parser,
};

use super::{trim0, Expr, ExprSingle, VarName};

/// Implementation of [`ForExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ForExpr).
///
/// ```text
/// [8] ForExpr ::= SimpleForClause "return" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ForExpr<'a> {
    /// Clause.
    pub(crate) clause: SimpleForClause<'a>,
    /// Return expression.
    pub(crate) return_expr: ExprSingle<'a>,
}

impl_nom_parser! {
    fn ForExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (clause, _, return_expr)) = (
            SimpleForClause::nom,
            trim0(tag("return")),
            ExprSingle::nom,
        )
            .parse(rest)?;

        Ok((
            rest,
            Self {
                clause,
                return_expr,
            },
        ))
    }
}

/// Implementation of [`SimpleForClause`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleForClause).
///
/// ```text
/// [9] SimpleForClause ::= "for" SimpleForBinding ("," SimpleForBinding)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct SimpleForClause<'a>(pub(crate) Vec<SimpleForBinding<'a>>);

impl_nom_parser! {
    fn SimpleForClause<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        preceded(
            trim0(tag("for")),
            separated_list1(trim0(tag(",")), SimpleForBinding::nom),
        )
        .map(Self)
        .parse(rest)
    }
}

/// Implementation of [`SimpleForBinding`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleForBinding).
///
/// ```text
/// [10] SimpleForBinding ::= "$" VarName "in" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct SimpleForBinding<'a> {
    /// Var.
    pub(crate) var: VarName<'a>,
    /// In expression.
    pub(crate) in_expr: ExprSingle<'a>,
}

impl_nom_parser! {
    fn SimpleForBinding<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (_, var, _, in_expr)) = (
            tag("$"),
            VarName::nom,
            trim0(tag("in")),
            ExprSingle::nom,
        )
            .parse(rest)?;

        Ok((rest, Self { var, in_expr }))
    }
}

/// Implementation of [`LetExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-LetExpr).
///
/// ```text
/// [11] LetExpr ::= SimpleLetClause "return" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct LetExpr<'a> {
    /// Clause.
    pub(crate) clause: SimpleLetClause<'a>,
    /// Return expression.
    pub(crate) return_expr: ExprSingle<'a>,
}

impl_nom_parser! {
    fn LetExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (clause, _, return_expr)) = (
            SimpleLetClause::nom,
            trim0(tag("return")),
            ExprSingle::nom,
        )
            .parse(rest)?;

        Ok((
            rest,
            Self {
                clause,
                return_expr,
            },
        ))
    }
}

/// Implementation of [`SimpleLetClause`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleLetClause).
///
/// ```text
/// [12] SimpleLetClause ::= "let" SimpleLetBinding ("," SimpleLetBinding)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct SimpleLetClause<'a>(pub(crate) Vec<SimpleLetBinding<'a>>);

impl_nom_parser! {
    fn SimpleLetClause<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        preceded(
            trim0(tag("let")),
            separated_list1(trim0(tag(",")), SimpleLetBinding::nom),
        )
        .map(Self)
        .parse(rest)
    }
}

/// Implementation of [`SimpleLetBinding`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleLetBinding).
///
/// ```text
/// [13] SimpleLetBinding ::= "$" VarName ":=" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct SimpleLetBinding<'a> {
    /// Var.
    pub(crate) var: VarName<'a>,
    /// Value.
    pub(crate) value: ExprSingle<'a>,
}

impl_nom_parser! {
    fn SimpleLetBinding<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (_, var, _, value)) =
            (tag("$"), VarName::nom, trim0(tag(":=")), ExprSingle::nom).parse(rest)?;

        Ok((rest, Self { var, value }))
    }
}

/// Implementation of [`QuantifiedExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-QuantifiedExpr).
///
/// ```text
/// [14] QuantifiedExpr ::= ("some" | "every") "$" VarName "in" ExprSingle ("," "$" VarName "in" ExprSingle)* "satisfies" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct QuantifiedExpr<'a> {
    /// Quantifier.
    pub(crate) quantifier: Quantifier,
    /// Bindings.
    pub(crate) bindings: Vec<QuantifiedBinding<'a>>,
    /// Satisfies.
    pub(crate) satisfies: ExprSingle<'a>,
}

/// Helper type used in [`QuantifiedExpr`].
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum Quantifier {
    /// Some.
    Some,
    /// Every.
    Every,
}

/// Helper type used in [`QuantifiedExpr`].
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct QuantifiedBinding<'a> {
    /// Var.
    pub(crate) var: VarName<'a>,
    /// In expression.
    pub(crate) in_expr: ExprSingle<'a>,
}

impl_nom_parser! {
    fn QuantifiedExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (quantifier, bindings, _, satisfies)) = (
            alt((
                trim0(tag("some")).map(|_| Quantifier::Some),
                trim0(tag("every")).map(|_| Quantifier::Every),
            )),
            separated_list1(trim0(tag(",")), QuantifiedBinding::nom),
            trim0(tag("satisfies")),
            ExprSingle::nom,
        )
            .parse(rest)?;

        Ok((
            rest,
            Self {
                quantifier,
                bindings,
                satisfies,
            },
        ))
    }
}

impl_nom_parser! {
    fn QuantifiedBinding<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (_, var, _, in_expr)) = (
            tag("$"),
            VarName::nom,
            trim0(tag("in")),
            ExprSingle::nom,
        )
            .parse(rest)?;

        Ok((rest, Self { var, in_expr }))
    }
}

/// Implementation of [`IfExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-IfExpr).
///
/// ```text
/// [15] IfExpr ::= "if" "(" Expr ")" "then" ExprSingle "else" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct IfExpr<'a> {
    /// Condition.
    pub(crate) condition: Expr<'a>,
    /// Then.
    pub(crate) then_: ExprSingle<'a>,
    /// Else.
    pub(crate) else_: ExprSingle<'a>,
}

impl_nom_parser! {
    fn IfExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (_, _, condition, _, _, then_, _, else_)) = (
            trim0(tag("if")),
            trim0(tag("(")),
            Expr::nom,
            trim0(tag(")")),
            trim0(tag("then")),
            ExprSingle::nom,
            trim0(tag("else")),
            ExprSingle::nom,
        )
            .parse(rest)?;

        Ok((
            rest,
            Self {
                condition,
                then_,
                else_,
            },
        ))
    }
}
