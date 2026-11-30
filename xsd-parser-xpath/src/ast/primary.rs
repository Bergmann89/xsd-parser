//! Primary expressions: literals, variables, function calls and constructors.

use std::fmt::{Display, Formatter, Result as FmtResult};

use nom::{
    branch::alt,
    bytes::complete::tag,
    combinator::{opt, verify},
    multi::separated_list0,
    sequence::{delimited, preceded},
    IResult, Parser,
};

use super::{
    is_reserved_function_name, trim0, DecimalLiteral, DoubleLiteral, EQName, EnclosedExpr, Expr,
    ExprSingle, FunctionBody, IntegerLiteral, ParamList, SequenceType, StringLiteral, UnaryLookup,
};

/// Implementation of [`ArgumentList`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ArgumentList).
///
/// ```text
/// [50] ArgumentList ::= "(" (Argument ("," Argument)*)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ArgumentList<'a>(pub Vec<Argument<'a>>);

impl ArgumentList<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ArgumentList<'static> {
        ArgumentList(self.0.into_iter().map(Argument::into_owned).collect())
    }
}

impl_deref_mut!(ArgumentList<'a>, Vec<Argument<'a>>);

impl_nom_parser! {
    fn ArgumentList<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(
            trim0(tag("(")),
            separated_list0(trim0(tag(",")), Argument::nom),
            trim0(tag(")")),
        )
        .map(Self)
        .parse(rest)
    }
}

impl Display for ArgumentList<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "(")?;

        for (i, arg) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", {}", arg)?;
            } else {
                write!(f, "{}", arg)?;
            }
        }

        write!(f, ")")?;

        Ok(())
    }
}

/// Implementation of [`ArrowFunctionSpecifier`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ArrowFunctionSpecifier).
///
/// ```text
/// [55] ArrowFunctionSpecifier ::= EQName | VarRef | ParenthesizedExpr
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ArrowFunctionSpecifier<'a> {
    /// Eq name.
    EQName(EQName<'a>),
    /// Var ref.
    VarRef(VarRef<'a>),
    /// Parens.
    Parens(ParenthesizedExpr<'a>),
}

impl ArrowFunctionSpecifier<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ArrowFunctionSpecifier<'static> {
        match self {
            Self::EQName(x) => ArrowFunctionSpecifier::EQName(x.into_owned()),
            Self::VarRef(x) => ArrowFunctionSpecifier::VarRef(x.into_owned()),
            Self::Parens(x) => ArrowFunctionSpecifier::Parens(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn ArrowFunctionSpecifier<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            VarRef::nom.map(Self::VarRef),
            ParenthesizedExpr::nom.map(Self::Parens),
            EQName::nom.map(Self::EQName),
        ))
        .parse(rest)
    }
}

impl Display for ArrowFunctionSpecifier<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::EQName(x) => x.fmt(f),
            Self::VarRef(x) => x.fmt(f),
            Self::Parens(x) => x.fmt(f),
        }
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
///                          | FunctionItemExpr
///                          | MapConstructor
///                          | ArrayConstructor
///                          | UnaryLookup`
/// [62] ContextItemExpr ::= "."
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum PrimaryExpr<'a> {
    /// Literal.
    Literal(Literal<'a>),
    /// Var ref.
    VarRef(VarRef<'a>),
    /// Parens.
    Parens(ParenthesizedExpr<'a>),
    /// Function call.
    FunctionCall(FunctionCall<'a>),
    /// Function item.
    FunctionItem(FunctionItemExpr<'a>),
    /// Map constructor.
    MapConstructor(MapConstructor<'a>),
    /// Array constructor.
    ArrayConstructor(ArrayConstructor<'a>),
    /// Unary lookup.
    UnaryLookup(UnaryLookup<'a>),
    /// Context item.
    ContextItem,
}

impl PrimaryExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> PrimaryExpr<'static> {
        match self {
            Self::Literal(x) => PrimaryExpr::Literal(x.into_owned()),
            Self::VarRef(x) => PrimaryExpr::VarRef(x.into_owned()),
            Self::Parens(x) => PrimaryExpr::Parens(x.into_owned()),
            Self::FunctionCall(x) => PrimaryExpr::FunctionCall(x.into_owned()),
            Self::FunctionItem(x) => PrimaryExpr::FunctionItem(x.into_owned()),
            Self::MapConstructor(x) => PrimaryExpr::MapConstructor(x.into_owned()),
            Self::ArrayConstructor(x) => PrimaryExpr::ArrayConstructor(x.into_owned()),
            Self::UnaryLookup(x) => PrimaryExpr::UnaryLookup(x.into_owned()),
            Self::ContextItem => PrimaryExpr::ContextItem,
        }
    }
}

impl_nom_parser! {
    fn PrimaryExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            Literal::nom.map(Self::Literal),
            VarRef::nom.map(Self::VarRef),
            ParenthesizedExpr::nom.map(Self::Parens),
            FunctionCall::nom.map(Self::FunctionCall),
            FunctionItemExpr::nom.map(Self::FunctionItem),
            MapConstructor::nom.map(Self::MapConstructor),
            ArrayConstructor::nom.map(Self::ArrayConstructor),
            UnaryLookup::nom.map(Self::UnaryLookup),
            tag(".").map(|_| Self::ContextItem),
        ))
        .parse(rest)
    }
}

impl Display for PrimaryExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Literal(x) => x.fmt(f),
            Self::VarRef(x) => x.fmt(f),
            Self::Parens(x) => x.fmt(f),
            Self::FunctionCall(x) => x.fmt(f),
            Self::FunctionItem(x) => x.fmt(f),
            Self::MapConstructor(x) => x.fmt(f),
            Self::ArrayConstructor(x) => x.fmt(f),
            Self::UnaryLookup(x) => x.fmt(f),
            Self::ContextItem => write!(f, "."),
        }
    }
}

/// Implementation of [`Literal`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Literal).
///
/// ```text
/// [57] Literal ::= NumericLiteral | StringLiteral
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Literal<'a> {
    /// String.
    String(StringLiteral<'a>),
    /// Numeric.
    Numeric(NumericLiteral),
}

impl Literal<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> Literal<'static> {
        match self {
            Self::String(x) => Literal::String(x.into_owned()),
            Self::Numeric(x) => Literal::Numeric(x),
        }
    }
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

impl Display for Literal<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::String(s) => s.fmt(f),
            Self::Numeric(n) => n.fmt(f),
        }
    }
}

/// Implementation of [`NumericLiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-NumericLiteral).
///
/// ```text
/// [58] NumericLiteral ::= IntegerLiteral | DecimalLiteral | DoubleLiteral
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum NumericLiteral {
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

impl Display for NumericLiteral {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Integer(i) => i.fmt(f),
            Self::Decimal(d) => d.fmt(f),
            Self::Double(x) => x.fmt(f),
        }
    }
}

/// Implementation of [`VarRef`](https://www.w3.org/TR/xpath-31/#prod-xpath31-VarRef).
///
/// ```text
/// [59] VarRef ::= "$" VarName
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct VarRef<'a>(pub VarName<'a>);

impl VarRef<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> VarRef<'static> {
        VarRef(self.0.into_owned())
    }
}

impl_deref_mut!(VarRef<'a>, VarName<'a>);

impl_nom_parser! {
    fn VarRef<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        preceded(tag("$"), VarName::nom).map(Self).parse(rest)
    }
}

impl Display for VarRef<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "${}", self.0)
    }
}

/// Implementation of [`VarName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-VarName).
///
/// ```text
/// [60] VarName ::= EQName
/// ```
pub type VarName<'a> = EQName<'a>;

/// Implementation of [`ParenthesizedExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ParenthesizedExpr).
///
/// ```text
/// [61] ParenthesizedExpr ::= "(" Expr? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ParenthesizedExpr<'a>(pub Option<Expr<'a>>);

impl ParenthesizedExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ParenthesizedExpr<'static> {
        ParenthesizedExpr(self.0.map(Expr::into_owned))
    }
}

impl_deref_mut!(ParenthesizedExpr<'a>, Option<Expr<'a>>);

impl_nom_parser! {
    fn ParenthesizedExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(trim0(tag("(")), opt(Expr::nom), trim0(tag(")")))
            .map(Self)
            .parse(rest)
    }
}

impl Display for ParenthesizedExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match &self.0 {
            Some(expr) => write!(f, "({})", expr),
            None => write!(f, "()"),
        }
    }
}

/// Implementation of [`FunctionCall`](https://www.w3.org/TR/xpath-31/#prod-xpath31-FunctionCall).
///
/// ```text
/// [63] FunctionCall ::= EQName ArgumentList
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FunctionCall<'a> {
    /// Name.
    pub name: EQName<'a>,
    /// Arguments.
    pub arguments: ArgumentList<'a>,
}

impl FunctionCall<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> FunctionCall<'static> {
        FunctionCall {
            name: self.name.into_owned(),
            arguments: self.arguments.into_owned(),
        }
    }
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

impl Display for FunctionCall<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}{}", self.name, self.arguments)
    }
}

/// Implementation of [`Argument`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Argument).
///
/// ```text
/// [64] Argument ::= ExprSingle | ArgumentPlaceholder
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Argument<'a> {
    /// Expression.
    Expr(ExprSingle<'a>),
    /// Placeholder.
    Placeholder,
}

impl Argument<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> Argument<'static> {
        match self {
            Self::Expr(x) => Argument::Expr(x.into_owned()),
            Self::Placeholder => Argument::Placeholder,
        }
    }
}

impl_nom_parser! {
    fn Argument<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            tag("?").map(|_| Self::Placeholder),
            ExprSingle::nom.map(Self::Expr),
        ))
        .parse(rest)
    }
}

impl Display for Argument<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Expr(e) => e.fmt(f),
            Self::Placeholder => write!(f, "?"),
        }
    }
}

/// Implementation of [`FunctionItemExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-FunctionItemExpr).
///
/// ```text
/// [66] FunctionItemExpr ::= NamedFunctionRef | InlineFunctionExpr
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum FunctionItemExpr<'a> {
    /// Named.
    Named(NamedFunctionRef<'a>),
    /// Inline.
    Inline(InlineFunctionExpr<'a>),
}

impl FunctionItemExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> FunctionItemExpr<'static> {
        match self {
            Self::Named(x) => FunctionItemExpr::Named(x.into_owned()),
            Self::Inline(x) => FunctionItemExpr::Inline(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn FunctionItemExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            NamedFunctionRef::nom.map(Self::Named),
            InlineFunctionExpr::nom.map(Self::Inline),
        ))
        .parse(rest)
    }
}

impl Display for FunctionItemExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Named(n) => n.fmt(f),
            Self::Inline(i) => i.fmt(f),
        }
    }
}

/// Implementation of [`NamedFunctionRef`](https://www.w3.org/TR/xpath-31/#prod-xpath31-NamedFunctionRef).
///
/// ```text
/// [67] NamedFunctionRef ::= EQName "#" IntegerLiteral
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct NamedFunctionRef<'a> {
    /// Name.
    pub name: EQName<'a>,
    /// Arity.
    pub arity: IntegerLiteral,
}

impl NamedFunctionRef<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> NamedFunctionRef<'static> {
        NamedFunctionRef {
            name: self.name.into_owned(),
            arity: self.arity,
        }
    }
}

impl_nom_parser! {
    fn NamedFunctionRef<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (EQName::nom, tag("#"), IntegerLiteral::nom)
            .map(|(name, _, arity)| Self { name, arity })
            .parse(rest)
    }
}

impl Display for NamedFunctionRef<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}#{}", self.name, self.arity)
    }
}

/// Implementation of [`InlineFunctionExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-InlineFunctionExpr).
///
/// ```text
/// [68] InlineFunctionExpr ::= "function" "(" ParamList? ")" ("as" SequenceType)? FunctionBody
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct InlineFunctionExpr<'a> {
    /// Parameters.
    pub parameters: Option<ParamList<'a>>,
    /// Return type.
    pub return_type: Option<SequenceType<'a>>,
    /// Body.
    pub body: FunctionBody<'a>,
}

impl InlineFunctionExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> InlineFunctionExpr<'static> {
        InlineFunctionExpr {
            parameters: self.parameters.map(ParamList::into_owned),
            return_type: self.return_type.map(SequenceType::into_owned),
            body: self.body.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn InlineFunctionExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            tag("function"),
            trim0(tag("(")),
            opt(ParamList::nom),
            trim0(tag(")")),
            opt((trim0(tag("as")), SequenceType::nom).map(|(_, t)| t)),
            FunctionBody::nom,
        )
            .map(|(_, _, parameters, _, return_type, body)| Self {
                parameters,
                return_type,
                body,
            })
            .parse(rest)
    }
}

impl Display for InlineFunctionExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "function(")?;

        if let Some(params) = &self.parameters {
            write!(f, "{params}")?;
        }

        write!(f, ")")?;

        if let Some(ty) = &self.return_type {
            write!(f, " as {ty}")?;
        }

        write!(f, " {}", self.body)?;

        Ok(())
    }
}

/// Implementation of [`MapConstructor`](https://www.w3.org/TR/xpath-31/#prod-xpath31-MapConstructor).
///
/// ```text
/// [69] MapConstructor ::= "map" "{" (MapConstructorEntry ("," MapConstructorEntry)*)? "}"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct MapConstructor<'a>(pub Vec<MapConstructorEntry<'a>>);

impl MapConstructor<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> MapConstructor<'static> {
        MapConstructor(
            self.0
                .into_iter()
                .map(MapConstructorEntry::into_owned)
                .collect(),
        )
    }
}

impl_deref_mut!(MapConstructor<'a>, Vec<MapConstructorEntry<'a>>);

impl_nom_parser! {
    fn MapConstructor<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag("map")),
            trim0(tag("{")),
            separated_list0(trim0(tag(",")), MapConstructorEntry::nom),
            trim0(tag("}")),
        )
            .map(|(_, _, entries, _)| Self(entries))
            .parse(rest)
    }
}

impl Display for MapConstructor<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "map{{")?;
        for (i, entry) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", {}", entry)?;
            } else {
                write!(f, "{}", entry)?;
            }
        }
        write!(f, "}}")
    }
}

/// Implementation of [`MapConstructorEntry`](https://www.w3.org/TR/xpath-31/#prod-xpath31-MapConstructorEntry).
///
/// ```text
/// [70] MapConstructorEntry ::= MapKeyExpr ":" MapValueExpr
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct MapConstructorEntry<'a> {
    /// Key.
    pub key: MapKeyExpr<'a>,
    /// Value.
    pub value: MapValueExpr<'a>,
}

impl MapConstructorEntry<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> MapConstructorEntry<'static> {
        MapConstructorEntry {
            key: self.key.into_owned(),
            value: self.value.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn MapConstructorEntry<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (MapKeyExpr::nom, trim0(tag(":")), MapValueExpr::nom)
            .map(|(key, _, value)| Self { key, value })
            .parse(rest)
    }
}

impl Display for MapConstructorEntry<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}: {}", self.key, self.value)
    }
}

/// Implementation of [`MapKeyExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-MapKeyExpr).
///
/// ```text
/// [71] MapKeyExpr ::= ExprSingle
/// ```
pub type MapKeyExpr<'a> = ExprSingle<'a>;

/// Implementation of [`MapValueExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-MapValueExpr).
///
/// ```text
/// [72] MapValueExpr ::= ExprSingle
/// ```
pub type MapValueExpr<'a> = ExprSingle<'a>;

/// Implementation of [`ArrayConstructor`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ArrayConstructor).
///
/// ```text
/// [73] ArrayConstructor ::= SquareArrayConstructor | CurlyArrayConstructor
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ArrayConstructor<'a> {
    /// Square.
    Square(SquareArrayConstructor<'a>),
    /// Curly.
    Curly(CurlyArrayConstructor<'a>),
}

impl<'a> ArrayConstructor<'a> {
    /// Returns the member expressions, or `None` for an empty curly array.
    #[must_use]
    pub fn items(&self) -> Option<&Vec<ExprSingle<'a>>> {
        match self {
            Self::Curly(x) => x.0 .0.as_ref().map(|x| &x.0),
            Self::Square(x) => Some(&x.0),
        }
    }

    /// Mutable variant of [`items`](Self::items).
    #[must_use]
    pub fn items_mut(&mut self) -> Option<&mut Vec<ExprSingle<'a>>> {
        match self {
            Self::Curly(x) => x.0 .0.as_mut().map(|x| &mut x.0),
            Self::Square(x) => Some(&mut x.0),
        }
    }

    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ArrayConstructor<'static> {
        match self {
            Self::Square(x) => ArrayConstructor::Square(x.into_owned()),
            Self::Curly(x) => ArrayConstructor::Curly(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn ArrayConstructor<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            SquareArrayConstructor::nom.map(Self::Square),
            CurlyArrayConstructor::nom.map(Self::Curly),
        ))
        .parse(rest)
    }
}

impl Display for ArrayConstructor<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Square(a) => a.fmt(f),
            Self::Curly(a) => a.fmt(f),
        }
    }
}

/// Implementation of [`SquareArrayConstructor`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SquareArrayConstructor).
///
/// ```text
/// [74] SquareArrayConstructor ::= "[" (ExprSingle ("," ExprSingle)*)? "]"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SquareArrayConstructor<'a>(pub Vec<ExprSingle<'a>>);

impl SquareArrayConstructor<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> SquareArrayConstructor<'static> {
        SquareArrayConstructor(self.0.into_iter().map(ExprSingle::into_owned).collect())
    }
}

impl_deref_mut!(SquareArrayConstructor<'a>, Vec<ExprSingle<'a>>);

impl_nom_parser! {
    fn SquareArrayConstructor<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(
            trim0(tag("[")),
            separated_list0(trim0(tag(",")), ExprSingle::nom),
            trim0(tag("]")),
        )
        .map(Self)
        .parse(rest)
    }
}

impl Display for SquareArrayConstructor<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "[")?;
        for (i, expr) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", {}", expr)?;
            } else {
                write!(f, "{}", expr)?;
            }
        }
        write!(f, "]")
    }
}

/// Implementation of [`CurlyArrayConstructor`](https://www.w3.org/TR/xpath-31/#prod-xpath31-CurlyArrayConstructor).
///
/// ```text
/// [75] CurlyArrayConstructor ::= "array" EnclosedExpr
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CurlyArrayConstructor<'a>(pub EnclosedExpr<'a>);

impl CurlyArrayConstructor<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> CurlyArrayConstructor<'static> {
        CurlyArrayConstructor(self.0.into_owned())
    }
}

impl_deref_mut!(CurlyArrayConstructor<'a>, EnclosedExpr<'a>);

impl_nom_parser! {
    fn CurlyArrayConstructor<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        preceded(tag("array"), EnclosedExpr::nom)
            .map(Self)
            .parse(rest)
    }
}

impl Display for CurlyArrayConstructor<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "array{}", self.0)
    }
}
