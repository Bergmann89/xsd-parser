//! Operator expressions from `or` down to unary and simple map expressions.

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::multispace0,
    combinator::opt,
    multi::{many0, separated_list1},
    sequence::preceded,
    IResult, Parser,
};

use super::{trim0, PathExpr, SequenceType, SingleType};

/// Implementation of [`OrExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-OrExpr).
///
/// ```text
/// [16] OrExpr ::= AndExpr ( "or" AndExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct OrExpr<'a>(pub(crate) Vec<AndExpr<'a>>);

impl_nom_parser! {
    fn OrExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        separated_list1(trim0(tag("or")), AndExpr::nom).map(Self).parse(rest)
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
        let rest = input.trim_ascii();

        separated_list1(trim0(tag("and")), ComparisonExpr::nom).map(Self).parse(rest)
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
    pub(crate) tail: Vec<(ComparisonExprOp, StringConcatExpr<'a>)>,
}

/// Comparison expression operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum ComparisonExprOp {
    /// Equal.
    Equal,
    /// Not equal.
    NotEqual,
    /// Lower than.
    LowerThan,
    /// Lower equal.
    LowerEqual,
    /// Greater than.
    GreaterThan,
    /// Greater equal.
    GreaterEqual,
    /// Value comparison `eq`.
    ValueEqual,
    /// Value comparison `ne`.
    ValueNotEqual,
    /// Value comparison `lt`.
    ValueLowerThan,
    /// Value comparison `le`.
    ValueLowerEqual,
    /// Value comparison `gt`.
    ValueGreaterThan,
    /// Value comparison `ge`.
    ValueGreaterEqual,
    /// Node comparison `is`.
    Is,
    /// Node comparison `<<`.
    Precedes,
    /// Node comparison `>>`.
    Follows,
}

impl_nom_parser! {
    fn ComparisonExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, head) = StringConcatExpr::nom.parse(rest)?;
        let (rest, tail) = many0((
            ComparisonExprOp::nom,
            StringConcatExpr::nom,
        )).parse(rest)?;

        Ok((rest, Self {
            head,
            tail,
        }))
    }
}

impl_nom_parser! {
    fn ComparisonExprOp::nom(input: &[u8]) -> IResult<&[u8], Self> {
        let rest = input.trim_ascii();

        alt((
            tag("!=").map(|_| Self::NotEqual),
            tag("<=").map(|_| Self::LowerEqual),
            tag(">=").map(|_| Self::GreaterEqual),
            tag("<<").map(|_| Self::Precedes),
            tag(">>").map(|_| Self::Follows),
            tag("=").map(|_| Self::Equal),
            tag("<").map(|_| Self::LowerThan),
            tag(">").map(|_| Self::GreaterThan),
            tag("eq").map(|_| Self::ValueEqual),
            tag("ne").map(|_| Self::ValueNotEqual),
            tag("lt").map(|_| Self::ValueLowerThan),
            tag("le").map(|_| Self::ValueLowerEqual),
            tag("gt").map(|_| Self::ValueGreaterThan),
            tag("ge").map(|_| Self::ValueGreaterEqual),
            tag("is").map(|_| Self::Is),
        )).parse(rest)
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
        let rest = input.trim_ascii();

        separated_list1(trim0(tag("||")), RangeExpr::nom).map(Self).parse(rest)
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
        let rest = input.trim_ascii();

        let (rest, first) = AdditiveExpr::nom(rest)?;
        let (rest, second) =
            opt(preceded(trim0(tag("to")), AdditiveExpr::nom)).parse(rest)?;

        let ret = match second {
            Some(second) => Self::Range(first, second),
            None => Self::Single(first),
        };

        Ok((rest, ret))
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
    pub(crate) tail: Vec<(AdditiveExprOp, MultiplicativeExpr<'a>)>,
}

/// Additive expression operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum AdditiveExprOp {
    /// Add.
    Add,
    /// Sub.
    Sub,
}

impl_nom_parser! {
    fn AdditiveExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, head) = MultiplicativeExpr::nom.parse(rest)?;
        let (rest, tail) = many0((
            AdditiveExprOp::nom,
            MultiplicativeExpr::nom,
        )).parse(rest)?;

        Ok((rest, Self {
            head,
            tail,
        }))
    }
}

impl_nom_parser! {
    fn AdditiveExprOp::nom(input: &[u8]) -> IResult<&[u8], Self> {
        let rest = input.trim_ascii();

        alt((
            tag("+").map(|_| Self::Add),
            tag("-").map(|_| Self::Sub),
        )).parse(rest)
    }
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
    pub(crate) tail: Vec<(MultiplicativeExprOp, UnionExpr<'a>)>,
}

/// Multiplicative expression operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum MultiplicativeExprOp {
    /// Mul.
    Mul,
    /// Div.
    Div,
    /// I div.
    IDiv,
    /// Mod.
    Mod,
}

impl_nom_parser! {
    fn MultiplicativeExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, head) = UnionExpr::nom.parse(rest)?;
        let (rest, tail) = many0((
            MultiplicativeExprOp::nom,
            UnionExpr::nom,
        )).parse(rest)?;

        Ok((rest, Self {
            head,
            tail,
        }))
    }
}

impl_nom_parser! {
    fn MultiplicativeExprOp::nom(input: &[u8]) -> IResult<&[u8], Self> {
        let rest = input.trim_ascii();

        alt((
            tag("*").map(|_| Self::Mul),
            tag("div").map(|_| Self::Div),
            tag("idiv").map(|_| Self::IDiv),
            tag("mod").map(|_| Self::Mod),
        )).parse(rest)
    }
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
        let rest = input.trim_ascii();

        separated_list1(trim0(alt((tag("union"), tag("|")))), IntersectExceptExpr::nom)
            .map(Self)
            .parse(rest)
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
    pub(crate) tail: Vec<(IntersectExceptExprOp, InstanceOfExpr<'a>)>,
}

/// Intersect except expression operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum IntersectExceptExprOp {
    /// Except.
    Except,
    /// Intersect.
    Intersect,
}

impl_nom_parser! {
    fn IntersectExceptExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, head) = InstanceOfExpr::nom.parse(rest)?;
        let (rest, tail) = many0((
            IntersectExceptExprOp::nom,
            InstanceOfExpr::nom,
        )).parse(rest)?;

        Ok((rest, Self {
            head,
            tail,
        }))
    }
}

impl_nom_parser! {
    fn IntersectExceptExprOp::nom(input: &[u8]) -> IResult<&[u8], Self> {
        let rest = input.trim_ascii();

        alt((
            tag("except").map(|_| Self::Except),
            tag("intersect").map(|_| Self::Intersect),
        )).parse(rest)
    }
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
        let rest = input.trim_ascii();

        let (rest, expr) = TreatExpr::nom(rest)?;
        let (rest, type_) = opt(preceded(
            (
                trim0(tag("instance")),
                trim0(tag("of")),
            ),
            SequenceType::nom,
        ))
        .parse(rest)?;

        Ok((rest, Self { expr, type_ }))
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
        let rest = input.trim_ascii();

        let (rest, expr) = CastableExpr::nom(rest)?;
        let (rest, type_) = opt(preceded(
            (
            trim0(tag("treat")),
            trim0(tag("as")),
            ),
            SequenceType::nom,
        ))
        .parse(rest)?;

        Ok((rest, Self { expr, type_ }))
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
        let rest = input.trim_ascii();

        let (rest, expr) = CastExpr::nom(rest)?;
        let (rest, type_) = opt(preceded(
            (
                trim0(tag("castable")),
                trim0(tag("as")),
            ),
            SingleType::nom,
        ))
        .parse(rest)?;

        Ok((rest, Self { expr, type_ }))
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
        let rest = input.trim_ascii();

        let (rest, expr) = UnaryExpr::nom(rest)?;
        let (rest, type_) = opt(preceded(
            (
            trim0(tag("cast")),
            trim0(tag("as")),
            ),
            SingleType::nom,
        ))
        .parse(rest)?;

        Ok((rest, Self { expr, type_ }))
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
        let rest = input.trim_ascii();

        let (rest, operators) = many0(preceded(
            multispace0,
            alt((
                tag("+").map(|_| UnaryExprOp::Pos),
                tag("-").map(|_| UnaryExprOp::Neg),
            )),
        ))
        .parse(rest)?;
        let (rest, expr) = ValueExpr::nom(rest)?;

        Ok((rest, Self { operators, expr }))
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
        let rest = input.trim_ascii();

        separated_list1(trim0(tag("!")), PathExpr::nom)
            .map(Self)
            .parse(rest)
    }
}
