//! Operator expressions from `or` down to unary and simple map expressions.

use nom::{
    branch::alt,
    bytes::complete::tag,
    combinator::opt,
    multi::{many0, separated_list1},
    sequence::preceded,
    IResult, Parser,
};

use crate::operator::{ArithOp, CompareOp, NodeCompareOp, SetOp};

use super::{blanks, trim0, PathExpr, SequenceType, SingleType};

/// Implementation of [`OrExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-OrExpr).
///
/// ```text
/// [16] OrExpr ::= AndExpr ( "or" AndExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct OrExpr<'a>(pub(crate) Vec<AndExpr<'a>>);

impl_nom_parser! {
    fn OrExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        separated_list1(trim0(tag("or")), AndExpr::nom).map(Self).parse(input)
    }
}

/// Implementation of [`AndExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AndExpr).
///
/// ```text
/// [17] AndExpr ::= ComparisonExpr ( "and" ComparisonExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct AndExpr<'a>(pub(crate) Vec<ComparisonExpr<'a>>);

impl_nom_parser! {
    fn AndExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        separated_list1(trim0(tag("and")), ComparisonExpr::nom).map(Self).parse(input)
    }
}

/// Implementation of [`ComparisonExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ComparisonExpr).
///
/// ```text
/// [18] ComparisonExpr ::= StringConcatExpr ( ( ValueComp | GeneralComp | NodeComp ) StringConcatExpr )?
/// [32] GeneralComp    ::= "=" | "!=" | "<" | "<=" | ">" | ">="
/// [33] ValueComp      ::= "eq" | "ne" | "lt" | "le" | "gt" | "ge"
/// [34] NodeComp       ::= "is" | "<<" | ">>"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ComparisonExpr<'a> {
    /// Left-most operand.
    pub(crate) head: StringConcatExpr<'a>,
    /// Remaining operands (with their operators), in source order.
    pub(crate) tail: Vec<(Comparison, StringConcatExpr<'a>)>,
}

/// The operator of a comparison, with its kind.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum Comparison {
    /// `=`, `!=`, `<`, `<=`, `>` and `>=`.
    General(CompareOp),
    /// `eq`, `ne`, `lt`, `le`, `gt` and `ge`.
    Value(CompareOp),
    /// `is`, `<<` and `>>`.
    Node(NodeCompareOp),
}

impl_nom_parser! {
    fn ComparisonExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let (input, head) = StringConcatExpr::nom.parse(input)?;
        let (input, tail) = many0((
            Comparison::nom,
            StringConcatExpr::nom,
        )).parse(input)?;

        Ok((input, Self {
            head,
            tail,
        }))
    }
}

impl_nom_parser! {
    fn Comparison::nom(input: &[u8]) -> IResult<&[u8], Self> {
        alt((
            tag("!=").map(|_| Self::General(CompareOp::Ne)),
            tag("<=").map(|_| Self::General(CompareOp::Le)),
            tag(">=").map(|_| Self::General(CompareOp::Ge)),
            tag("<<").map(|_| Self::Node(NodeCompareOp::Precedes)),
            tag(">>").map(|_| Self::Node(NodeCompareOp::Follows)),
            tag("=").map(|_| Self::General(CompareOp::Eq)),
            tag("<").map(|_| Self::General(CompareOp::Lt)),
            tag(">").map(|_| Self::General(CompareOp::Gt)),
            tag("eq").map(|_| Self::Value(CompareOp::Eq)),
            tag("ne").map(|_| Self::Value(CompareOp::Ne)),
            tag("lt").map(|_| Self::Value(CompareOp::Lt)),
            tag("le").map(|_| Self::Value(CompareOp::Le)),
            tag("gt").map(|_| Self::Value(CompareOp::Gt)),
            tag("ge").map(|_| Self::Value(CompareOp::Ge)),
            tag("is").map(|_| Self::Node(NodeCompareOp::Is)),
        )).parse(input)
    }
}

/// Implementation of [`StringConcatExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-StringConcatExpr).
///
/// ```text
/// [19] StringConcatExpr ::= RangeExpr ( "||" RangeExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct StringConcatExpr<'a>(pub(crate) Vec<RangeExpr<'a>>);

impl_nom_parser! {
    fn StringConcatExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        separated_list1(trim0(tag("||")), RangeExpr::nom).map(Self).parse(input)
    }
}

/// Implementation of [`RangeExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-RangeExpr).
///
/// ```text
/// [20] RangeExpr ::= AdditiveExpr ( "to" AdditiveExpr )?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum RangeExpr<'a> {
    /// Single.
    Single(AdditiveExpr<'a>),
    /// Range.
    Range(AdditiveExpr<'a>, AdditiveExpr<'a>),
}

impl_nom_parser! {
    fn RangeExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let (input, first) = AdditiveExpr::nom(input)?;
        let (input, second) =
            opt(preceded(trim0(tag("to")), AdditiveExpr::nom)).parse(input)?;

        let ret = match second {
            Some(second) => Self::Range(first, second),
            None => Self::Single(first),
        };

        Ok((input, ret))
    }
}

/// Implementation of [`AdditiveExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AdditiveExpr).
///
/// ```text
/// [21] AdditiveExpr ::= MultiplicativeExpr ( ( "+" | "-" ) MultiplicativeExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct AdditiveExpr<'a> {
    /// Left-most operand.
    pub(crate) head: MultiplicativeExpr<'a>,
    /// Remaining operands (with their operators), in source order.
    pub(crate) tail: Vec<(ArithOp, MultiplicativeExpr<'a>)>,
}

impl_nom_parser! {
    fn AdditiveExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let (input, head) = MultiplicativeExpr::nom.parse(input)?;
        let (input, tail) = many0((
            additive_op,
            MultiplicativeExpr::nom,
        )).parse(input)?;

        Ok((input, Self {
            head,
            tail,
        }))
    }
}

/// `+` or `-`.
fn additive_op(input: &[u8]) -> IResult<&[u8], ArithOp> {
    preceded(
        blanks,
        alt((
            tag("+").map(|_| ArithOp::Add),
            tag("-").map(|_| ArithOp::Sub),
        )),
    )
    .parse(input)
}

/// Implementation of [`MultiplicativeExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-MultiplicativeExpr).
///
/// ```text
/// [22] MultiplicativeExpr ::= UnionExpr ( ( "*" | "div" | "idiv" | "mod" ) UnionExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct MultiplicativeExpr<'a> {
    /// Left-most operand.
    pub(crate) head: UnionExpr<'a>,
    /// Remaining operands (with their operators), in source order.
    pub(crate) tail: Vec<(ArithOp, UnionExpr<'a>)>,
}

impl_nom_parser! {
    fn MultiplicativeExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let (input, head) = UnionExpr::nom.parse(input)?;
        let (input, tail) = many0((
            multiplicative_op,
            UnionExpr::nom,
        )).parse(input)?;

        Ok((input, Self {
            head,
            tail,
        }))
    }
}

/// `*`, `div`, `idiv` or `mod`.
fn multiplicative_op(input: &[u8]) -> IResult<&[u8], ArithOp> {
    preceded(
        blanks,
        alt((
            tag("*").map(|_| ArithOp::Mul),
            tag("div").map(|_| ArithOp::Div),
            tag("idiv").map(|_| ArithOp::IDiv),
            tag("mod").map(|_| ArithOp::Mod),
        )),
    )
    .parse(input)
}

/// Implementation of [`UnionExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-UnionExpr).
///
/// ```text
/// [23] UnionExpr ::= IntersectExceptExpr ( ( "union" | "|" ) IntersectExceptExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct UnionExpr<'a>(pub(crate) Vec<IntersectExceptExpr<'a>>);

impl_nom_parser! {
    fn UnionExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        separated_list1(trim0(alt((tag("union"), tag("|")))), IntersectExceptExpr::nom)
            .map(Self)
            .parse(input)
    }
}

/// Implementation of [`IntersectExceptExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-IntersectExceptExpr).
///
/// ```text
/// [24] IntersectExceptExpr ::= InstanceofExpr ( ( "intersect" | "except" ) InstanceofExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct IntersectExceptExpr<'a> {
    /// Left-most operand.
    pub(crate) head: InstanceOfExpr<'a>,
    /// Remaining operands (with their operators), in source order.
    pub(crate) tail: Vec<(SetOp, InstanceOfExpr<'a>)>,
}

impl_nom_parser! {
    fn IntersectExceptExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let (input, head) = InstanceOfExpr::nom.parse(input)?;
        let (input, tail) = many0((
            intersect_except_op,
            InstanceOfExpr::nom,
        )).parse(input)?;

        Ok((input, Self {
            head,
            tail,
        }))
    }
}

/// `except` or `intersect`.
fn intersect_except_op(input: &[u8]) -> IResult<&[u8], SetOp> {
    preceded(
        blanks,
        alt((
            tag("except").map(|_| SetOp::Except),
            tag("intersect").map(|_| SetOp::Intersect),
        )),
    )
    .parse(input)
}

/// Implementation of [`InstanceofExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-InstanceofExpr).
///
/// ```text
/// [25] InstanceofExpr ::= TreatExpr ( "instance" "of" SequenceType )?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct InstanceOfExpr<'a> {
    /// Expression.
    pub(crate) expr: TreatExpr<'a>,
    /// Type.
    pub(crate) type_: Option<SequenceType<'a>>,
}

impl_nom_parser! {
    fn InstanceOfExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let (input, expr) = TreatExpr::nom(input)?;
        let (input, type_) = opt(preceded(
            (
                trim0(tag("instance")),
                trim0(tag("of")),
            ),
            SequenceType::nom,
        ))
        .parse(input)?;

        Ok((input, Self { expr, type_ }))
    }
}

/// Implementation of [`TreatExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-TreatExpr).
///
/// ```text
/// [26] TreatExpr ::= CastableExpr ( "treat" "as" SequenceType )?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct TreatExpr<'a> {
    /// Expression.
    pub(crate) expr: CastableExpr<'a>,
    /// Type.
    pub(crate) type_: Option<SequenceType<'a>>,
}

impl_nom_parser! {
    fn TreatExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let (input, expr) = CastableExpr::nom(input)?;
        let (input, type_) = opt(preceded(
            (
            trim0(tag("treat")),
            trim0(tag("as")),
            ),
            SequenceType::nom,
        ))
        .parse(input)?;

        Ok((input, Self { expr, type_ }))
    }
}

/// Implementation of [`CastableExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-CastableExpr).
///
/// ```text
/// [27] CastableExpr ::= CastExpr ( "castable" "as" SingleType )?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct CastableExpr<'a> {
    /// Expression.
    pub(crate) expr: CastExpr<'a>,
    /// Type.
    pub(crate) type_: Option<SingleType<'a>>,
}

impl_nom_parser! {
    fn CastableExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let (input, expr) = CastExpr::nom(input)?;
        let (input, type_) = opt(preceded(
            (
                trim0(tag("castable")),
                trim0(tag("as")),
            ),
            SingleType::nom,
        ))
        .parse(input)?;

        Ok((input, Self { expr, type_ }))
    }
}

/// Implementation of [`CastExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-CastExpr).
///
/// ```text
/// [28] CastExpr ::= UnaryExpr ( "cast" "as" SingleType )?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct CastExpr<'a> {
    /// Expression.
    pub(crate) expr: UnaryExpr<'a>,
    /// Type.
    pub(crate) type_: Option<SingleType<'a>>,
}

impl_nom_parser! {
    fn CastExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let (input, expr) = UnaryExpr::nom(input)?;
        let (input, type_) = opt(preceded(
            (
            trim0(tag("cast")),
            trim0(tag("as")),
            ),
            SingleType::nom,
        ))
        .parse(input)?;

        Ok((input, Self { expr, type_ }))
    }
}

/// Implementation of [`UnaryExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-UnaryExpr).
///
/// ```text
/// [30] UnaryExpr ::= ("-" | "+")* ValueExpr
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct UnaryExpr<'a> {
    /// Operators.
    pub(crate) operators: Vec<UnaryExprOp>,
    /// Expression.
    pub(crate) expr: ValueExpr<'a>,
}

/// Unary expression operator.
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum UnaryExprOp {
    /// Pos.
    Pos,
    /// Neg.
    Neg,
}

impl_nom_parser! {
    fn UnaryExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let (input, operators) = many0(preceded(
            blanks,
            alt((
                tag("+").map(|_| UnaryExprOp::Pos),
                tag("-").map(|_| UnaryExprOp::Neg),
            )),
        ))
        .parse(input)?;
        let (input, expr) = ValueExpr::nom(input)?;

        Ok((input, Self { operators, expr }))
    }
}

/// Implementation of [`ValueExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ValueExpr).
///
/// ```text
/// [31] ValueExpr ::= SimpleMapExpr
/// ```
pub(crate) type ValueExpr<'a> = SimpleMapExpr<'a>;

/// Implementation of [`SimpleMapExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleMapExpr).
///
/// ```text
/// [35] SimpleMapExpr ::= PathExpr ("!" PathExpr)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct SimpleMapExpr<'a>(pub(crate) Vec<PathExpr<'a>>);

impl_nom_parser! {
    fn SimpleMapExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        separated_list1(trim0(tag("!")), PathExpr::nom)
            .map(Self)
            .parse(input)
    }
}
