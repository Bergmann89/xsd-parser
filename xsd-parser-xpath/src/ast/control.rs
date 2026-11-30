//! `for`, `let`, quantified and `if` expressions.

use std::fmt::{Display, Formatter, Result as FmtResult};

use nom::{
    branch::alt,
    bytes::complete::{tag, tag_no_case},
    multi::separated_list1,
    sequence::preceded,
    IResult, Parser,
};

use super::{trim0, Expr, ExprSingle, VarName};

/// Implementation of [`ForExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ForExpr).
///
/// ```text
/// [8] ForExpr ::= SimpleForClause "return" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ForExpr<'a> {
    /// Clause.
    pub clause: SimpleForClause<'a>,
    /// Return expression.
    pub return_expr: ExprSingle<'a>,
}

impl ForExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ForExpr<'static> {
        ForExpr {
            clause: self.clause.into_owned(),
            return_expr: self.return_expr.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn ForExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (clause, _, return_expr)) = (
            SimpleForClause::nom,
            trim0(tag_no_case("return")),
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

impl Display for ForExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{} return {}", self.clause, self.return_expr)
    }
}

/// Implementation of [`SimpleForClause`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleForClause).
///
/// ```text
/// [9] SimpleForClause ::= "for" SimpleForBinding ("," SimpleForBinding)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SimpleForClause<'a>(pub Vec<SimpleForBinding<'a>>);

impl SimpleForClause<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> SimpleForClause<'static> {
        SimpleForClause(
            self.0
                .into_iter()
                .map(SimpleForBinding::into_owned)
                .collect(),
        )
    }
}

impl_deref_mut!(SimpleForClause<'a>, Vec<SimpleForBinding<'a>>);

impl_nom_parser! {
    fn SimpleForClause<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        preceded(
            trim0(tag_no_case("for")),
            separated_list1(trim0(tag(",")), SimpleForBinding::nom),
        )
        .map(Self)
        .parse(rest)
    }
}

impl Display for SimpleForClause<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "for ")?;

        for (i, binding) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", {binding}")?;
            } else {
                write!(f, "{binding}")?;
            }
        }

        Ok(())
    }
}

/// Implementation of [`SimpleForBinding`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleForBinding).
///
/// ```text
/// [10] SimpleForBinding ::= "$" VarName "in" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SimpleForBinding<'a> {
    /// Var.
    pub var: VarName<'a>,
    /// In expression.
    pub in_expr: ExprSingle<'a>,
}

impl SimpleForBinding<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> SimpleForBinding<'static> {
        SimpleForBinding {
            var: self.var.into_owned(),
            in_expr: self.in_expr.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn SimpleForBinding<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (_, var, _, in_expr)) = (
            tag("$"),
            VarName::nom,
            trim0(tag_no_case("in")),
            ExprSingle::nom,
        )
            .parse(rest)?;

        Ok((rest, Self { var, in_expr }))
    }
}

impl Display for SimpleForBinding<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "${} in {}", self.var, self.in_expr)
    }
}

/// Implementation of [`LetExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-LetExpr).
///
/// ```text
/// [11] LetExpr ::= SimpleLetClause "return" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct LetExpr<'a> {
    /// Clause.
    pub clause: SimpleLetClause<'a>,
    /// Return expression.
    pub return_expr: ExprSingle<'a>,
}

impl LetExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> LetExpr<'static> {
        LetExpr {
            clause: self.clause.into_owned(),
            return_expr: self.return_expr.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn LetExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (clause, _, return_expr)) = (
            SimpleLetClause::nom,
            trim0(tag_no_case("return")),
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

impl Display for LetExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{} return {}", self.clause, self.return_expr)
    }
}

/// Implementation of [`SimpleLetClause`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleLetClause).
///
/// ```text
/// [12] SimpleLetClause ::= "let" SimpleLetBinding ("," SimpleLetBinding)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SimpleLetClause<'a>(pub Vec<SimpleLetBinding<'a>>);

impl SimpleLetClause<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> SimpleLetClause<'static> {
        SimpleLetClause(
            self.0
                .into_iter()
                .map(SimpleLetBinding::into_owned)
                .collect(),
        )
    }
}

impl_deref_mut!(SimpleLetClause<'a>, Vec<SimpleLetBinding<'a>>);

impl_nom_parser! {
    fn SimpleLetClause<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        preceded(
            trim0(tag_no_case("let")),
            separated_list1(trim0(tag(",")), SimpleLetBinding::nom),
        )
        .map(Self)
        .parse(rest)
    }
}

impl Display for SimpleLetClause<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "let ")?;

        for (i, binding) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", {binding}")?;
            } else {
                write!(f, "{binding}")?;
            }
        }

        Ok(())
    }
}

/// Implementation of [`SimpleLetBinding`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleLetBinding).
///
/// ```text
/// [13] SimpleLetBinding ::= "$" VarName ":=" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SimpleLetBinding<'a> {
    /// Var.
    pub var: VarName<'a>,
    /// Value.
    pub value: ExprSingle<'a>,
}

impl SimpleLetBinding<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> SimpleLetBinding<'static> {
        SimpleLetBinding {
            var: self.var.into_owned(),
            value: self.value.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn SimpleLetBinding<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (_, var, _, value)) =
            (tag("$"), VarName::nom, trim0(tag(":=")), ExprSingle::nom).parse(rest)?;

        Ok((rest, Self { var, value }))
    }
}

impl Display for SimpleLetBinding<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "${} := {}", self.var, self.value)
    }
}

/// Implementation of [`QuantifiedExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-QuantifiedExpr).
///
/// ```text
/// [14] QuantifiedExpr ::= ("some" | "every") "$" VarName "in" ExprSingle ("," "$" VarName "in" ExprSingle)* "satisfies" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct QuantifiedExpr<'a> {
    /// Quantifier.
    pub quantifier: Quantifier,
    /// Bindings.
    pub bindings: Vec<QuantifiedBinding<'a>>,
    /// Satisfies.
    pub satisfies: ExprSingle<'a>,
}

/// Helper type used in [`QuantifiedExpr`].
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Quantifier {
    /// Some.
    Some,
    /// Every.
    Every,
}

/// Helper type used in [`QuantifiedExpr`].
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct QuantifiedBinding<'a> {
    /// Var.
    pub var: VarName<'a>,
    /// In expression.
    pub in_expr: ExprSingle<'a>,
}

impl QuantifiedExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> QuantifiedExpr<'static> {
        QuantifiedExpr {
            quantifier: self.quantifier,
            bindings: self
                .bindings
                .into_iter()
                .map(QuantifiedBinding::into_owned)
                .collect(),
            satisfies: self.satisfies.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn QuantifiedExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (quantifier, bindings, _, satisfies)) = (
            alt((
                trim0(tag_no_case("some")).map(|_| Quantifier::Some),
                trim0(tag_no_case("every")).map(|_| Quantifier::Every),
            )),
            separated_list1(trim0(tag(",")), QuantifiedBinding::nom),
            trim0(tag_no_case("satisfies")),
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

impl Display for QuantifiedExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let keyword = match self.quantifier {
            Quantifier::Some => "some",
            Quantifier::Every => "every",
        };

        write!(f, "{keyword} ")?;
        for (i, binding) in self.bindings.iter().enumerate() {
            if i > 0 {
                write!(f, ", {binding}")?;
            } else {
                write!(f, "{binding}")?;
            }
        }
        write!(f, " satisfies {}", self.satisfies)
    }
}

impl QuantifiedBinding<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> QuantifiedBinding<'static> {
        QuantifiedBinding {
            var: self.var.into_owned(),
            in_expr: self.in_expr.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn QuantifiedBinding<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (_, var, _, in_expr)) = (
            tag("$"),
            VarName::nom,
            trim0(tag_no_case("in")),
            ExprSingle::nom,
        )
            .parse(rest)?;

        Ok((rest, Self { var, in_expr }))
    }
}

impl Display for QuantifiedBinding<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "${} in {}", self.var, self.in_expr)
    }
}

/// Implementation of [`IfExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-IfExpr).
///
/// ```text
/// [15] IfExpr ::= "if" "(" Expr ")" "then" ExprSingle "else" ExprSingle
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct IfExpr<'a> {
    /// Condition.
    pub condition: Expr<'a>,
    /// Then.
    pub then_: ExprSingle<'a>,
    /// Else.
    pub else_: ExprSingle<'a>,
}

impl IfExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> IfExpr<'static> {
        IfExpr {
            condition: self.condition.into_owned(),
            then_: self.then_.into_owned(),
            else_: self.else_.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn IfExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (_, _, condition, _, _, then_, _, else_)) = (
            trim0(tag_no_case("if")),
            trim0(tag("(")),
            Expr::nom,
            trim0(tag(")")),
            trim0(tag_no_case("then")),
            ExprSingle::nom,
            trim0(tag_no_case("else")),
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

impl Display for IfExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(
            f,
            "if ({}) then {} else {}",
            self.condition, self.then_, self.else_
        )
    }
}
