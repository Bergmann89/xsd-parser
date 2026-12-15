//! Primary expressions: literals, variables, function calls and constructors.

use nom::{
    branch::alt,
    bytes::complete::tag,
    combinator::{opt, verify},
    multi::separated_list0,
    sequence::{delimited, preceded},
    IResult, Parser,
};

use super::{
    is_reserved_function_name, trim0, DecimalLiteral, DoubleLiteral, EQName, Expr, ExprSingle,
    IntegerLiteral, StringLiteral,
};

/// Implementation of [`ArgumentList`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ArgumentList).
///
/// ```text
/// [50] ArgumentList ::= "(" (ExprSingle ("," ExprSingle)*)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ArgumentList<'a>(pub(crate) Vec<ExprSingle<'a>>);

impl_nom_parser! {
    fn ArgumentList<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(
            trim0(tag("(")),
            separated_list0(trim0(tag(",")), ExprSingle::nom),
            trim0(tag(")")),
        )
        .map(Self)
        .parse(rest)
    }
}

/// Implementation of [`PrimaryExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-PrimaryExpr).
///
/// ```text
/// [56] PrimaryExpr     ::= Literal
///                          | VarRef
///                          | ParenthesizedExpr
///                          | ContextItemExpr
///                          | FunctionCall
/// [62] ContextItemExpr ::= "."
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum PrimaryExpr<'a> {
    /// Literal.
    Literal(Literal<'a>),
    /// Var ref.
    VarRef(VarRef<'a>),
    /// Parens.
    Parens(ParenthesizedExpr<'a>),
    /// Function call.
    FunctionCall(FunctionCall<'a>),
    /// Context item.
    ContextItem,
}

impl_nom_parser! {
    fn PrimaryExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            Literal::nom.map(Self::Literal),
            VarRef::nom.map(Self::VarRef),
            ParenthesizedExpr::nom.map(Self::Parens),
            FunctionCall::nom.map(Self::FunctionCall),
            tag(".").map(|_| Self::ContextItem),
        ))
        .parse(rest)
    }
}

/// Implementation of [`Literal`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Literal).
///
/// ```text
/// [57] Literal ::= NumericLiteral | StringLiteral
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum Literal<'a> {
    /// String.
    String(StringLiteral<'a>),
    /// Numeric.
    Numeric(NumericLiteral),
}

impl_nom_parser! {
    fn Literal<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            StringLiteral::nom.map(Self::String),
            NumericLiteral::nom.map(Self::Numeric),
        ))
        .parse(rest)
    }
}

/// Implementation of [`NumericLiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-NumericLiteral).
///
/// ```text
/// [58] NumericLiteral ::= IntegerLiteral | DecimalLiteral | DoubleLiteral
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum NumericLiteral {
    /// Double.
    Double(DoubleLiteral),
    /// Decimal.
    Decimal(DecimalLiteral),
    /// Integer.
    Integer(IntegerLiteral),
}

impl_nom_parser! {
    fn NumericLiteral::nom(input: &[u8]) -> IResult<&[u8], Self> {
        let rest = input.trim_ascii();

        alt((
            DoubleLiteral::nom.map(Self::Double),
            DecimalLiteral::nom.map(Self::Decimal),
            IntegerLiteral::nom.map(Self::Integer),
        ))
        .parse(rest)
    }
}

/// Implementation of [`VarRef`](https://www.w3.org/TR/xpath-31/#prod-xpath31-VarRef).
///
/// ```text
/// [59] VarRef ::= "$" VarName
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct VarRef<'a>(pub(crate) VarName<'a>);

impl_nom_parser! {
    fn VarRef<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        preceded(tag("$"), VarName::nom).map(Self).parse(rest)
    }
}

/// Implementation of [`VarName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-VarName).
///
/// ```text
/// [60] VarName ::= EQName
/// ```
pub(crate) type VarName<'a> = EQName<'a>;

/// Implementation of [`ParenthesizedExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ParenthesizedExpr).
///
/// ```text
/// [61] ParenthesizedExpr ::= "(" Expr? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ParenthesizedExpr<'a>(pub(crate) Option<Expr<'a>>);

impl_nom_parser! {
    fn ParenthesizedExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(trim0(tag("(")), opt(Expr::nom), trim0(tag(")")))
            .map(Self)
            .parse(rest)
    }
}

/// Implementation of [`FunctionCall`](https://www.w3.org/TR/xpath-31/#prod-xpath31-FunctionCall).
///
/// ```text
/// [63] FunctionCall ::= EQName ArgumentList
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct FunctionCall<'a> {
    /// Name.
    pub(crate) name: EQName<'a>,
    /// Arguments.
    pub(crate) arguments: ArgumentList<'a>,
}

impl_nom_parser! {
    fn FunctionCall<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            verify(EQName::nom, |name: &EQName<'_>| {
                !matches!(name, EQName::QName(name) if is_reserved_function_name(name))
            }),
            ArgumentList::nom,
        )
            .map(|(name, arguments)| Self { name, arguments })
            .parse(rest)
    }
}
