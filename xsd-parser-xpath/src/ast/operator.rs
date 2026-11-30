//! Operator expressions from `or` down to unary and simple map expressions.

use std::fmt::{Display, Formatter, Result as FmtResult};

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::multispace0,
    combinator::opt,
    multi::{many0, separated_list1},
    sequence::preceded,
    IResult, Parser,
};

use super::{trim0, ArgumentList, ArrowFunctionSpecifier, PathExpr, SequenceType, SingleType};

/// Implementation of [`OrExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-OrExpr).
///
/// ```text
/// [16] OrExpr ::= AndExpr ( "or" AndExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct OrExpr<'a>(pub Vec<AndExpr<'a>>);

impl OrExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> OrExpr<'static> {
        OrExpr(self.0.into_iter().map(AndExpr::into_owned).collect())
    }
}

impl_deref_mut!(OrExpr<'a>, Vec<AndExpr<'a>>);

impl_nom_parser! {
    fn OrExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        separated_list1(trim0(tag("or")), AndExpr::nom).map(Self).parse(rest)
    }
}

impl Display for OrExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        for (i, expr) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, " or {expr}")?;
            } else {
                expr.fmt(f)?;
            }
        }

        Ok(())
    }
}

/// Implementation of [`AndExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AndExpr).
///
/// ```text
/// [17] AndExpr ::= ComparisonExpr ( "and" ComparisonExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AndExpr<'a>(pub Vec<ComparisonExpr<'a>>);

impl AndExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> AndExpr<'static> {
        AndExpr(self.0.into_iter().map(ComparisonExpr::into_owned).collect())
    }
}

impl_deref_mut!(AndExpr<'a>, Vec<ComparisonExpr<'a>>);

impl_nom_parser! {
    fn AndExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        separated_list1(trim0(tag("and")), ComparisonExpr::nom).map(Self).parse(rest)
    }
}

impl Display for AndExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        for (i, expr) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, " and {expr}")?;
            } else {
                expr.fmt(f)?;
            }
        }

        Ok(())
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
pub struct ComparisonExpr<'a> {
    /// Left-most operand.
    pub head: StringConcatExpr<'a>,
    /// Remaining operands (with their operators), in source order.
    pub tail: Vec<(ComparisonExprOp, StringConcatExpr<'a>)>,
}

impl ComparisonExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ComparisonExpr<'static> {
        ComparisonExpr {
            head: self.head.into_owned(),
            tail: self
                .tail
                .into_iter()
                .map(|(op, expr)| (op, expr.into_owned()))
                .collect(),
        }
    }
}

/// Comparison expression operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ComparisonExprOp {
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

impl Display for ComparisonExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { head, tail } = self;

        head.fmt(f)?;

        for (op, expr) in tail {
            write!(f, " {op} {expr}")?;
        }

        Ok(())
    }
}

impl Display for ComparisonExprOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Equal => write!(f, "="),
            Self::NotEqual => write!(f, "!="),
            Self::LowerThan => write!(f, "<"),
            Self::LowerEqual => write!(f, "<="),
            Self::GreaterThan => write!(f, ">"),
            Self::GreaterEqual => write!(f, ">="),
            Self::ValueEqual => write!(f, "eq"),
            Self::ValueNotEqual => write!(f, "ne"),
            Self::ValueLowerThan => write!(f, "lt"),
            Self::ValueLowerEqual => write!(f, "le"),
            Self::ValueGreaterThan => write!(f, "gt"),
            Self::ValueGreaterEqual => write!(f, "ge"),
            Self::Is => write!(f, "is"),
            Self::Precedes => write!(f, "<<"),
            Self::Follows => write!(f, ">>"),
        }
    }
}

/// Implementation of [`StringConcatExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-StringConcatExpr).
///
/// ```text
/// [19] StringConcatExpr ::= RangeExpr ( "||" RangeExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct StringConcatExpr<'a>(pub Vec<RangeExpr<'a>>);

impl StringConcatExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> StringConcatExpr<'static> {
        StringConcatExpr(self.0.into_iter().map(RangeExpr::into_owned).collect())
    }
}

impl_deref_mut!(StringConcatExpr<'a>, Vec<RangeExpr<'a>>);

impl_nom_parser! {
    fn StringConcatExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        separated_list1(trim0(tag("||")), RangeExpr::nom).map(Self).parse(rest)
    }
}

impl Display for StringConcatExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        for (i, expr) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, " || {expr}")?;
            } else {
                expr.fmt(f)?;
            }
        }

        Ok(())
    }
}

/// Implementation of [`RangeExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-RangeExpr).
///
/// ```text
/// [20] RangeExpr ::= AdditiveExpr ( "to" AdditiveExpr )?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum RangeExpr<'a> {
    /// Single.
    Single(AdditiveExpr<'a>),
    /// Range.
    Range(AdditiveExpr<'a>, AdditiveExpr<'a>),
}

impl RangeExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> RangeExpr<'static> {
        match self {
            Self::Single(x) => RangeExpr::Single(x.into_owned()),
            Self::Range(a, b) => RangeExpr::Range(a.into_owned(), b.into_owned()),
        }
    }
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

impl Display for RangeExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Single(x) => x.fmt(f),
            Self::Range(a, b) => write!(f, "{a} to {b}"),
        }
    }
}

/// Implementation of [`AdditiveExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AdditiveExpr).
///
/// ```text
/// [21] AdditiveExpr ::= MultiplicativeExpr ( ( "+" | "-" ) MultiplicativeExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AdditiveExpr<'a> {
    /// Left-most operand.
    pub head: MultiplicativeExpr<'a>,
    /// Remaining operands (with their operators), in source order.
    pub tail: Vec<(AdditiveExprOp, MultiplicativeExpr<'a>)>,
}

/// Additive expression operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AdditiveExprOp {
    /// Add.
    Add,
    /// Sub.
    Sub,
}

impl AdditiveExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> AdditiveExpr<'static> {
        AdditiveExpr {
            head: self.head.into_owned(),
            tail: self
                .tail
                .into_iter()
                .map(|(op, expr)| (op, expr.into_owned()))
                .collect(),
        }
    }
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

impl Display for AdditiveExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { head, tail } = self;

        head.fmt(f)?;

        for (op, expr) in tail {
            write!(f, " {op} {expr}")?;
        }

        Ok(())
    }
}

impl Display for AdditiveExprOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Add => write!(f, "+"),
            Self::Sub => write!(f, "-"),
        }
    }
}

/// Implementation of [`MultiplicativeExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-MultiplicativeExpr).
///
/// ```text
/// [22] MultiplicativeExpr ::= UnionExpr ( ( "*" | "div" | "idiv" | "mod" ) UnionExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct MultiplicativeExpr<'a> {
    /// Left-most operand.
    pub head: UnionExpr<'a>,
    /// Remaining operands (with their operators), in source order.
    pub tail: Vec<(MultiplicativeExprOp, UnionExpr<'a>)>,
}

/// Multiplicative expression operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum MultiplicativeExprOp {
    /// Mul.
    Mul,
    /// Div.
    Div,
    /// I div.
    IDiv,
    /// Mod.
    Mod,
}

impl MultiplicativeExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> MultiplicativeExpr<'static> {
        MultiplicativeExpr {
            head: self.head.into_owned(),
            tail: self
                .tail
                .into_iter()
                .map(|(op, expr)| (op, expr.into_owned()))
                .collect(),
        }
    }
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

impl Display for MultiplicativeExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { head, tail } = self;

        head.fmt(f)?;

        for (op, expr) in tail {
            write!(f, " {op} {expr}")?;
        }

        Ok(())
    }
}

impl Display for MultiplicativeExprOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Mul => write!(f, "*"),
            Self::Div => write!(f, "div"),
            Self::IDiv => write!(f, "idiv"),
            Self::Mod => write!(f, "mod"),
        }
    }
}

/// Implementation of [`UnionExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-UnionExpr).
///
/// ```text
/// [23] UnionExpr ::= IntersectExceptExpr ( ( "union" | "|" ) IntersectExceptExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UnionExpr<'a>(pub Vec<IntersectExceptExpr<'a>>);

impl UnionExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> UnionExpr<'static> {
        UnionExpr(
            self.0
                .into_iter()
                .map(IntersectExceptExpr::into_owned)
                .collect(),
        )
    }
}

impl_deref_mut!(UnionExpr<'a>, Vec<IntersectExceptExpr<'a>>);

impl_nom_parser! {
    fn UnionExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        separated_list1(trim0(alt((tag("union"), tag("|")))), IntersectExceptExpr::nom)
            .map(Self)
            .parse(rest)
    }
}

impl Display for UnionExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        for (i, expr) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, " | {expr}")?;
            } else {
                expr.fmt(f)?;
            }
        }

        Ok(())
    }
}

/// Implementation of [`IntersectExceptExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-IntersectExceptExpr).
///
/// ```text
/// [24] IntersectExceptExpr ::= InstanceofExpr ( ( "intersect" | "except" ) InstanceofExpr )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct IntersectExceptExpr<'a> {
    /// Left-most operand.
    pub head: InstanceOfExpr<'a>,
    /// Remaining operands (with their operators), in source order.
    pub tail: Vec<(IntersectExceptExprOp, InstanceOfExpr<'a>)>,
}

/// Intersect except expression operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum IntersectExceptExprOp {
    /// Except.
    Except,
    /// Intersect.
    Intersect,
}

impl IntersectExceptExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> IntersectExceptExpr<'static> {
        IntersectExceptExpr {
            head: self.head.into_owned(),
            tail: self
                .tail
                .into_iter()
                .map(|(op, expr)| (op, expr.into_owned()))
                .collect(),
        }
    }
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

impl Display for IntersectExceptExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { head, tail } = self;

        head.fmt(f)?;

        for (op, expr) in tail {
            write!(f, " {op} {expr}")?;
        }

        Ok(())
    }
}

impl Display for IntersectExceptExprOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Except => write!(f, "except"),
            Self::Intersect => write!(f, "intersect"),
        }
    }
}

/// Implementation of [`InstanceofExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-InstanceofExpr).
///
/// ```text
/// [25] InstanceofExpr ::= TreatExpr ( "instance" "of" SequenceType )?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct InstanceOfExpr<'a> {
    /// Expression.
    pub expr: TreatExpr<'a>,
    /// Type.
    pub type_: Option<SequenceType<'a>>,
}

impl InstanceOfExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> InstanceOfExpr<'static> {
        InstanceOfExpr {
            expr: self.expr.into_owned(),
            type_: self.type_.map(SequenceType::into_owned),
        }
    }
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

impl Display for InstanceOfExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { expr, type_ } = self;

        expr.fmt(f)?;

        if let Some(type_) = type_ {
            write!(f, " instance of {type_}")?;
        }

        Ok(())
    }
}

/// Implementation of [`TreatExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-TreatExpr).
///
/// ```text
/// [26] TreatExpr ::= CastableExpr ( "treat" "as" SequenceType )?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TreatExpr<'a> {
    /// Expression.
    pub expr: CastableExpr<'a>,
    /// Type.
    pub type_: Option<SequenceType<'a>>,
}

impl TreatExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> TreatExpr<'static> {
        TreatExpr {
            expr: self.expr.into_owned(),
            type_: self.type_.map(SequenceType::into_owned),
        }
    }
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

impl Display for TreatExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { expr, type_ } = self;

        expr.fmt(f)?;

        if let Some(type_) = type_ {
            write!(f, " treat as {type_}")?;
        }

        Ok(())
    }
}

/// Implementation of [`CastableExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-CastableExpr).
///
/// ```text
/// [27] CastableExpr ::= CastExpr ( "castable" "as" SingleType )?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CastableExpr<'a> {
    /// Expression.
    pub expr: CastExpr<'a>,
    /// Type.
    pub type_: Option<SingleType<'a>>,
}

impl CastableExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> CastableExpr<'static> {
        CastableExpr {
            expr: self.expr.into_owned(),
            type_: self.type_.map(SingleType::into_owned),
        }
    }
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

impl Display for CastableExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { expr, type_ } = self;

        expr.fmt(f)?;

        if let Some(type_) = type_ {
            write!(f, " castable as {type_}")?;
        }

        Ok(())
    }
}

/// Implementation of [`CastExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-CastExpr).
///
/// ```text
/// [28] CastExpr ::= ArrowExpr ( "cast" "as" SingleType )?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CastExpr<'a> {
    /// Expression.
    pub expr: ArrowExpr<'a>,
    /// Type.
    pub type_: Option<SingleType<'a>>,
}

impl CastExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> CastExpr<'static> {
        CastExpr {
            expr: self.expr.into_owned(),
            type_: self.type_.map(SingleType::into_owned),
        }
    }
}

impl_nom_parser! {
    fn CastExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, expr) = ArrowExpr::nom(rest)?;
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

impl Display for CastExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { expr, type_ } = self;

        expr.fmt(f)?;

        if let Some(type_) = type_ {
            write!(f, " cast as {type_}")?;
        }

        Ok(())
    }
}

/// Implementation of [`ArrowExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ArrowExpr).
///
/// ```text
/// [29] ArrowExpr ::= UnaryExpr ( "=>" ArrowFunctionSpecifier ArgumentList )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ArrowExpr<'a> {
    /// Expression.
    pub expr: UnaryExpr<'a>,
    /// Functions.
    pub functions: Vec<(ArrowFunctionSpecifier<'a>, ArgumentList<'a>)>,
}

impl ArrowExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ArrowExpr<'static> {
        ArrowExpr {
            expr: self.expr.into_owned(),
            functions: self
                .functions
                .into_iter()
                .map(|(a, b)| (a.into_owned(), b.into_owned()))
                .collect(),
        }
    }
}

impl_nom_parser! {
    fn ArrowExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, expr) = UnaryExpr::nom(rest)?;
        let (rest, functions) = many0((
            preceded(trim0(tag("=>")), trim0(ArrowFunctionSpecifier::nom)),
            trim0(ArgumentList::nom),
        ))
        .parse(rest)?;

        Ok((rest, Self { expr, functions }))
    }
}

impl Display for ArrowExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}", self.expr)?;

        for (func, args) in &self.functions {
            write!(f, " => {func}{args}")?;
        }

        Ok(())
    }
}

/// Implementation of [`UnaryExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-UnaryExpr).
///
/// ```text
/// [30] UnaryExpr ::= ("-" | "+")* ValueExpr
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UnaryExpr<'a> {
    /// Operators.
    pub operators: Vec<UnaryExprOp>,
    /// Expression.
    pub expr: ValueExpr<'a>,
}

/// Unary expression operator.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum UnaryExprOp {
    /// Pos.
    Pos,
    /// Neg.
    Neg,
}

impl UnaryExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> UnaryExpr<'static> {
        UnaryExpr {
            operators: self.operators,
            expr: self.expr.into_owned(),
        }
    }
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

impl Display for UnaryExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        for op in &self.operators {
            write!(f, "{op}")?;
        }

        write!(f, "{}", self.expr)
    }
}

impl Display for UnaryExprOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Pos => write!(f, "+"),
            Self::Neg => write!(f, "-"),
        }
    }
}

/// Implementation of [`ValueExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ValueExpr).
///
/// ```text
/// [31] ValueExpr ::= SimpleMapExpr
/// ```
pub type ValueExpr<'a> = SimpleMapExpr<'a>;

/// Implementation of [`SimpleMapExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleMapExpr).
///
/// ```text
/// [35] SimpleMapExpr ::= PathExpr ("!" PathExpr)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SimpleMapExpr<'a>(pub Vec<PathExpr<'a>>);

impl SimpleMapExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> SimpleMapExpr<'static> {
        SimpleMapExpr(self.0.into_iter().map(PathExpr::into_owned).collect())
    }
}

impl_deref_mut!(SimpleMapExpr<'a>, Vec<PathExpr<'a>>);

impl_nom_parser! {
    fn SimpleMapExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        separated_list1(trim0(tag("!")), PathExpr::nom)
            .map(Self)
            .parse(rest)
    }
}

impl Display for SimpleMapExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        for (i, expr) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, "!{expr}")?;
            } else {
                expr.fmt(f)?;
            }
        }

        Ok(())
    }
}
