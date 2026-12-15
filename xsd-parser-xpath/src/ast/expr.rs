//! Expression syntax, see the [official specification](https://www.w3.org/TR/xpath-31/#prod-xpath31-Expr).

use nom::{
    branch::alt, bytes::complete::tag, error::Error, multi::separated_list1, IResult, Parser,
};

use super::{trim0, DepthGuard, ForExpr, IfExpr, LetExpr, OrExpr, QuantifiedExpr};

/// Implementation of [`Expr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Expr).
///
/// ```text
/// [6] Expr ::= ExprSingle ("," ExprSingle)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Expr<'a>(pub(crate) Vec<ExprSingle<'a>>);

impl_nom_parser! {
    fn Expr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        separated_list1(trim0(tag(",")), ExprSingle::nom)
            .map(Self)
            .parse(rest)
    }
}

/// Implementation of [`ExprSingle`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ExprSingle).
///
/// ```text
/// [7] ExprSingle ::= ForExpr | LetExpr | QuantifiedExpr | IfExpr | OrExpr
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum ExprSingle<'a> {
    /// If.
    If(Box<IfExpr<'a>>),
    /// Or.
    Or(Box<OrExpr<'a>>),
    /// For.
    For(Box<ForExpr<'a>>),
    /// Let.
    Let(Box<LetExpr<'a>>),
    /// Quantified.
    Quantified(Box<QuantifiedExpr<'a>>),
}

impl_nom_parser! {
    fn ExprSingle<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        #[inline]
        fn is_for_expr(input: &[u8]) -> bool {
            tag::<_, _, Error<&[u8]>>("for").parse(input).is_ok()
        }

        #[inline]
        fn is_let_expr(input: &[u8]) -> bool {
            tag::<_, _, Error<&[u8]>>("let").parse(input).is_ok()
        }

        #[inline]
        fn is_quantified_expr(input: &[u8]) -> bool {
            alt((tag::<_, _, Error<&[u8]>>("some"), tag::<_, _, Error<&[u8]>>("every"))).parse(input).is_ok()
        }

        #[inline]
        fn is_if_expr(input: &[u8]) -> bool {
            tag::<_, _, Error<&[u8]>>("if").parse(input).is_ok()
        }

        let _guard = DepthGuard::enter(input)?;
        let rest = input.trim_ascii();

        if is_for_expr(rest) {
            ForExpr::nom.map(Box::new).map(Self::For).parse(rest)
        } else if is_let_expr(rest) {
            LetExpr::nom.map(Box::new).map(Self::Let).parse(rest)
        } else if is_quantified_expr(rest) {
            QuantifiedExpr::nom.map(Box::new).map(Self::Quantified).parse(rest)
        } else if is_if_expr(rest) {
            IfExpr::nom.map(Box::new).map(Self::If).parse(rest)
        } else {
            OrExpr::nom.map(Box::new).map(Self::Or).parse(rest)
        }
    }
}
