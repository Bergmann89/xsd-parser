//! Expression syntax, see the [official specification](https://www.w3.org/TR/xpath-31/#prod-xpath31-Expr).

use std::fmt::{Display, Formatter, Result as FmtResult};

use nom::{
    branch::alt,
    bytes::complete::tag,
    combinator::opt,
    error::Error,
    multi::separated_list1,
    sequence::{delimited, preceded},
    IResult, Parser,
};

use super::{
    trim0, DepthGuard, EQName, ForExpr, IfExpr, LetExpr, OrExpr, QuantifiedExpr, TypeDeclaration,
};

/// Implementation of [`ParamList`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ParamList).
///
/// ```text
/// [2] ParamList ::= Param ("," Param)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ParamList<'a>(pub Vec<Param<'a>>);

impl ParamList<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ParamList<'static> {
        ParamList(self.0.into_iter().map(Param::into_owned).collect())
    }
}

impl_deref_mut!(ParamList<'a>, Vec<Param<'a>>);

impl_nom_parser! {
    fn ParamList<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        separated_list1(trim0(tag(",")), Param::nom)
            .map(Self)
            .parse(rest)
    }
}

impl Display for ParamList<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        for (index, param) in self.0.iter().enumerate() {
            if index > 0 {
                write!(f, ", {param}")?;
            } else {
                write!(f, "{param}")?;
            }
        }

        Ok(())
    }
}

/// Implementation of [`ParamList`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Param).
///
/// ```text
/// [3] Param ::= "$" EQName TypeDeclaration?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Param<'a> {
    /// Name.
    pub name: EQName<'a>,
    /// Type.
    pub type_: Option<TypeDeclaration<'a>>,
}

impl Param<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> Param<'static> {
        Param {
            name: self.name.into_owned(),
            type_: self.type_.map(TypeDeclaration::into_owned),
        }
    }
}

impl_nom_parser! {
    fn Param<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, (name, type_)) =
            preceded(tag("$"), (EQName::nom, opt(TypeDeclaration::nom))).parse(rest)?;

        Ok((rest, Self { name, type_ }))
    }
}

impl Display for Param<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { name, type_ } = self;

        write!(f, "${name}")?;
        if let Some(type_) = type_ {
            write!(f, "{type_}")?;
        }

        Ok(())
    }
}

/// Implementation of [`FunctionBody`](https://www.w3.org/TR/xpath-31/#prod-xpath31-FunctionBody).
///
/// ```text
/// [4] FunctionBody ::= EnclosedExpr
/// ```
pub type FunctionBody<'a> = EnclosedExpr<'a>;

/// Implementation of [`EnclosedExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-EnclosedExpr).
///
/// ```text
/// [5] EnclosedExpr ::= "{" Expr? "}"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct EnclosedExpr<'a>(pub Option<Expr<'a>>);

impl EnclosedExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> EnclosedExpr<'static> {
        EnclosedExpr(self.0.map(Expr::into_owned))
    }
}

impl_deref_mut!(EnclosedExpr<'a>, Option<Expr<'a>>);

impl_nom_parser! {
    fn EnclosedExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(trim0(tag("{")), opt(Expr::nom), trim0(tag("}")))
            .map(Self)
            .parse(rest)
    }
}

impl Display for EnclosedExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match &self.0 {
            Some(expr) => write!(f, "{{{expr}}}"),
            None => write!(f, "{{}}"),
        }
    }
}

/// Implementation of [`Expr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Expr).
///
/// ```text
/// [6] Expr ::= ExprSingle ("," ExprSingle)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Expr<'a>(pub Vec<ExprSingle<'a>>);

impl Expr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> Expr<'static> {
        Expr(self.0.into_iter().map(ExprSingle::into_owned).collect())
    }
}

impl_deref_mut!(Expr<'a>, Vec<ExprSingle<'a>>);

impl_nom_parser! {
    fn Expr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        separated_list1(trim0(tag(",")), ExprSingle::nom)
            .map(Self)
            .parse(rest)
    }
}

impl Display for Expr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        for (index, expr) in self.0.iter().enumerate() {
            if index > 0 {
                write!(f, ", {expr}")?;
            } else {
                write!(f, "{expr}")?;
            }
        }
        Ok(())
    }
}

/// Implementation of [`ExprSingle`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ExprSingle).
///
/// ```text
/// [7] ExprSingle ::= ForExpr | LetExpr | QuantifiedExpr | IfExpr | OrExpr
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ExprSingle<'a> {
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

impl ExprSingle<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ExprSingle<'static> {
        match self {
            Self::For(x) => ExprSingle::For(Box::new(x.into_owned())),
            Self::Let(x) => ExprSingle::Let(Box::new(x.into_owned())),
            Self::Quantified(x) => ExprSingle::Quantified(Box::new(x.into_owned())),
            Self::If(x) => ExprSingle::If(Box::new(x.into_owned())),
            Self::Or(x) => ExprSingle::Or(Box::new(x.into_owned())),
        }
    }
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

impl Display for ExprSingle<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::For(expr) => write!(f, "{expr}"),
            Self::Let(expr) => write!(f, "{expr}"),
            Self::Quantified(expr) => write!(f, "{expr}"),
            Self::If(expr) => write!(f, "{expr}"),
            Self::Or(expr) => write!(f, "{expr}"),
        }
    }
}
