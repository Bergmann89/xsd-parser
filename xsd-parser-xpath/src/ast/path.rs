//! Path expressions, steps, node tests, predicates and lookups.

use std::fmt::{Display, Formatter, Result as FmtResult};

use nom::{
    branch::alt,
    bytes::complete::{tag, take},
    character::complete::multispace0,
    combinator::{opt, verify},
    error::{Error, ErrorKind},
    multi::many0,
    sequence::{delimited, preceded, terminated},
    Err, IResult, Parser,
};

use super::{
    is_reserved_function_name, trim0, ArgumentList, BracedURILiteral, EQName, Expr, IntegerLiteral,
    KindTest, NCName, ParenthesizedExpr, PrimaryExpr, QName,
};

/// Implementation of [`PathExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-PathExpr).
///
/// ```text
/// [36] PathExpr ::= ("/" RelativePathExpr?) | ("//" RelativePathExpr) | RelativePathExpr
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum PathExpr<'a> {
    /// Root.
    Root(Option<RelativePathExpr<'a>>),
    /// Descendant.
    Descendant(RelativePathExpr<'a>),
    /// Relative.
    Relative(RelativePathExpr<'a>),
}

impl PathExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> PathExpr<'static> {
        match self {
            Self::Root(x) => PathExpr::Root(x.map(RelativePathExpr::into_owned)),
            Self::Descendant(x) => PathExpr::Descendant(x.into_owned()),
            Self::Relative(x) => PathExpr::Relative(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn PathExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            // Match "//" RelativePathExpr
            preceded(tag("//"), RelativePathExpr::nom.map(Self::Descendant)),
            // Match "/" [RelativePathExpr]
            preceded(tag("/"), opt(RelativePathExpr::nom).map(Self::Root)),
            // Match RelativePathExpr
            RelativePathExpr::nom.map(Self::Relative),
        ))
        .parse(rest)
    }
}

impl Display for PathExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Root(None) => write!(f, "/"),
            Self::Root(Some(expr)) => write!(f, "/{}", expr),
            Self::Descendant(expr) => write!(f, "//{}", expr),
            Self::Relative(expr) => write!(f, "{}", expr),
        }
    }
}

/// Implementation of [`RelativePathExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-RelativePathExpr).
///
/// ```text
/// [37] RelativePathExpr ::= StepExpr (("/" | "//") StepExpr)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct RelativePathExpr<'a> {
    /// Left-most operand.
    pub head: StepExpr<'a>,
    /// Remaining operands (with their operators), in source order.
    pub tail: Vec<(RelativePathExprOp, StepExpr<'a>)>,
}

/// Relative path expression operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum RelativePathExprOp {
    /// Child.
    Child,
    /// Descendant.
    Descendant,
}

impl RelativePathExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> RelativePathExpr<'static> {
        RelativePathExpr {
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
    fn RelativePathExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, head) = StepExpr::nom.parse(rest)?;
        let (rest, tail) = many0((
            RelativePathExprOp::nom,
            StepExpr::nom,
        )).parse(rest)?;

        Ok((rest, Self {
            head,
            tail,
        }))
    }
}

impl_nom_parser! {
    fn RelativePathExprOp::nom(input: &[u8]) -> IResult<&[u8], Self> {
        let rest = input.trim_ascii();

        alt((
            tag("//").map(|_| Self::Descendant),
            tag("/").map(|_| Self::Child),
        ))
        .parse(rest)
    }
}

impl Display for RelativePathExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { head, tail } = self;

        head.fmt(f)?;

        for (op, step) in tail {
            write!(f, "{op}{step}")?;
        }

        Ok(())
    }
}

impl Display for RelativePathExprOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Child => write!(f, "/"),
            Self::Descendant => write!(f, "//"),
        }
    }
}

/// Implementation of [`StepExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-StepExpr).
///
/// ```text
/// [38] StepExpr ::= PostfixExpr | AxisStep
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum StepExpr<'a> {
    /// Axis.
    Axis(AxisStep<'a>),
    /// Postfix.
    Postfix(PostfixExpr<'a>),
}

impl StepExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> StepExpr<'static> {
        match self {
            Self::Axis(x) => StepExpr::Axis(x.into_owned()),
            Self::Postfix(x) => StepExpr::Postfix(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn StepExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        /// What the lookahead decided about the kind of step.
        enum Preview {
            /// The lookahead is not conclusive.
            Unknown,
            /// The input starts an axis step.
            Axis,
            /// The input starts a postfix expression.
            Postfix
        }

        let rest = input.trim_ascii();

        let preview = alt((
            // ".." => Axis
            (tag("..")).map(|_| Preview::Axis),

            // "." AnyChar => Postfix
            (tag("."), verify(take(1usize), |b: &[u8]| b != b".")).map(|_| Preview::Postfix),

            // QName "[" => Axis
            // QName "/" => Axis
            // QName "(" => Postfix
            (QName::nom, multispace0, alt((
                tag("[").map(|_| Preview::Axis),
                tag("/").map(|_| Preview::Axis),
                tag("(").map(|_| Preview::Postfix),
            ))).map(|(name, _, preview)| match preview {
                Preview::Postfix if is_reserved_function_name(&name) => Preview::Unknown,
                preview => preview,
            }),
        )).parse(rest).map_or(Preview::Unknown, |(_, p)| p);

        match preview {
            Preview::Axis => AxisStep::nom.map(Self::Axis).parse(rest),
            Preview::Postfix => PostfixExpr::nom.map(Self::Postfix).parse(rest),
            Preview::Unknown => {
                let ret_axis = AxisStep::nom.map(Self::Axis).parse(rest);
                let ret_postfix = PostfixExpr::nom.map(Self::Postfix).parse(rest);

                match (ret_axis, ret_postfix) {
                    (Err(Err::Failure(error)), _) | (_, Err(Err::Failure(error))) => {
                        Err(Err::Failure(error))
                    },
                    (Ok((rest_axis, axis)), Ok((rest_postfix, postfix))) => {
                        if rest_axis.len() < rest_postfix.len() {
                            Ok((rest_axis, axis))
                        } else {
                            Ok((rest_postfix, postfix))
                        }
                    },
                    (Ok((rest_axis, axis)), Err(_)) => Ok((rest_axis, axis)),
                    (Err(_), Ok((rest_postfix, postfix))) => Ok((rest_postfix, postfix)),
                    (Err(_), Err(_)) => Err(Err::Error(Error::new(rest, ErrorKind::Alt))),
                }
            }
        }
    }
}

impl Display for StepExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            StepExpr::Axis(expr) => expr.fmt(f),
            StepExpr::Postfix(expr) => expr.fmt(f),
        }
    }
}

/// Implementation of [`AxisStep`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AxisStep).
///
/// ```text
/// [39] AxisStep          ::= (ReverseStep | ForwardStep) PredicateList
/// [40] ForwardStep       ::= (ForwardAxis NodeTest) | AbbrevForwardStep
/// [41] ForwardAxis       ::= ("child" "::")
///                                | ("descendant" "::")
///                                | ("attribute" "::")
///                                | ("self" "::")
///                                | ("descendant-or-self" "::")
///                                | ("following-sibling" "::")
///                                | ("following" "::")
///                                | ("namespace" "::")
/// [42] AbbrevForwardStep ::= "@"? NodeTest
/// [43] ReverseStep       ::= (ReverseAxis NodeTest) | AbbrevReverseStep
/// [44] ReverseAxis       ::= ("parent" "::")
///                                | ("ancestor" "::")
///                                | ("preceding-sibling" "::")
///                                | ("preceding" "::")
///                                | ("ancestor-or-self" "::")
/// [45] AbbrevReverseStep ::= ".."
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AxisStep<'a> {
    /// Operator.
    pub op: AxisStepOp,
    /// Test.
    pub test: NodeTest<'a>,
    /// Predicates.
    pub predicates: PredicateList<'a>,
}

/// Helper type for [`AxisStep`].
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AxisStepOp {
    /* Forward */
    /// Child.
    Child,
    /// Descendant.
    Descendant,
    /// Attribute.
    Attribute,
    /// Self.
    Self_,
    /// Descendant or self.
    DescendantOrSelf,
    /// Following sibling.
    FollowingSibling,
    /// Following.
    Following,
    /// Namespace.
    Namespace,

    /* Backward */
    /// Parent.
    Parent,
    /// Ancestor.
    Ancestor,
    /// Preceding sibling.
    PrecedingSibling,
    /// Preceding.
    Preceding,
    /// Ancestor or self.
    AncestorOrSelf,
}

impl AxisStep<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> AxisStep<'static> {
        AxisStep {
            op: self.op,
            test: self.test.into_owned(),
            predicates: self.predicates.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn AxisStep<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        fn test(
            s: &str,
            op: AxisStepOp,
        ) -> impl Parser<&[u8], Output = AxisStepOp, Error = Error<&[u8]>> {
            (multispace0, tag(s), multispace0, tag("::"), multispace0).map(move |_| op)
        }

        let rest = input.trim_ascii();

        #[rustfmt::skip]
        let (rest, (op, test)) = alt((
            /* ForwardAxis */
            (test("self", AxisStepOp::Self_), NodeTest::nom),
            (test("child", AxisStepOp::Child), NodeTest::nom),
            (test("namespace", AxisStepOp::Namespace), NodeTest::nom),
            (test("attribute", AxisStepOp::Attribute), NodeTest::nom),
            (test("descendant", AxisStepOp::Descendant), NodeTest::nom),
            (test("descendant-or-self", AxisStepOp::DescendantOrSelf), NodeTest::nom),
            (test("following", AxisStepOp::Following), NodeTest::nom),
            (test("following-sibling", AxisStepOp::FollowingSibling), NodeTest::nom),

            /* ReverseAxis */
            (test("parent", AxisStepOp::Parent), NodeTest::nom),
            (test("ancestor", AxisStepOp::Ancestor), NodeTest::nom),
            (test("ancestor-or-self", AxisStepOp::AncestorOrSelf), NodeTest::nom),
            (test("preceding", AxisStepOp::Preceding), NodeTest::nom),
            (test("preceding-sibling", AxisStepOp::PrecedingSibling), NodeTest::nom),

            /* AbbrevForwardStep */
            (opt((multispace0, tag("@"))), NodeTest::nom).map(|(at, test)| {
                // An attribute test selects along the attribute axis by default.
                let attribute = at.is_some()
                    || matches!(test, NodeTest::Kind(KindTest::Attribute(_)));
                let op = if attribute {
                    AxisStepOp::Attribute
                } else {
                    AxisStepOp::Child
                };

                (op, test)
            }),

            /* AbbrevReverseStep */
            tag("..").map(|_| (AxisStepOp::Parent, NodeTest::node())),
        ))
        .parse(rest)?;
        let (rest, predicates) = PredicateList::nom(rest)?;

        let ret = Self {
            op,
            test,
            predicates,
        };

        Ok((rest, ret))
    }
}

impl Display for AxisStep<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self {
            op,
            test,
            predicates,
        } = self;

        match op {
            // Abbreviated reverse
            AxisStepOp::Parent
                if matches!(test, NodeTest::Kind(KindTest::AnyKind)) && predicates.is_empty() =>
            {
                write!(f, "..")
            }

            // Abbreviated forward
            AxisStepOp::Attribute if matches!(test, NodeTest::Name(NameTest::EQName(_))) => {
                write!(f, "@{test}{predicates}")
            }
            AxisStepOp::Child if matches!(self.test, NodeTest::Name(_)) => {
                write!(f, "{test}{predicates}")
            }

            // Full form
            op => write!(f, "{op}::{test}{predicates}"),
        }
    }
}

impl Display for AxisStepOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Self_ => write!(f, "self"),
            Self::Child => write!(f, "child"),
            Self::Attribute => write!(f, "attribute"),
            Self::Descendant => write!(f, "descendant"),
            Self::DescendantOrSelf => write!(f, "descendant-or-self"),
            Self::Following => write!(f, "following"),
            Self::FollowingSibling => write!(f, "following-sibling"),
            Self::Namespace => write!(f, "namespace"),
            Self::Parent => write!(f, "parent"),
            Self::Ancestor => write!(f, "ancestor"),
            Self::Preceding => write!(f, "preceding"),
            Self::PrecedingSibling => write!(f, "preceding-sibling"),
            Self::AncestorOrSelf => write!(f, "ancestor-or-self"),
        }
    }
}

/// Implementation of [`NodeTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-NodeTest).
///
/// ```text
/// [46] NodeTest ::= KindTest | NameTest
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum NodeTest<'a> {
    /// Kind.
    Kind(KindTest<'a>),
    /// Name.
    Name(NameTest<'a>),
}

impl NodeTest<'_> {
    /// The `node()` kind test.
    #[must_use]
    pub fn node() -> Self {
        Self::Kind(KindTest::AnyKind)
    }

    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> NodeTest<'static> {
        match self {
            Self::Kind(x) => NodeTest::Kind(x.into_owned()),
            Self::Name(x) => NodeTest::Name(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn NodeTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((KindTest::nom.map(Self::Kind), NameTest::nom.map(Self::Name))).parse(rest)
    }
}

impl Display for NodeTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Kind(x) => x.fmt(f),
            Self::Name(x) => x.fmt(f),
        }
    }
}

/// Implementation of [`NameTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-NameTest).
///
/// ```text
/// [47] NameTest ::= EQName | Wildcard
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum NameTest<'a> {
    /// Eq name.
    EQName(EQName<'a>),
    /// Wildcard.
    Wildcard(Wildcard<'a>),
}

impl NameTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> NameTest<'static> {
        match self {
            Self::EQName(x) => NameTest::EQName(x.into_owned()),
            Self::Wildcard(x) => NameTest::Wildcard(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn NameTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            Wildcard::nom.map(Self::Wildcard),
            EQName::nom.map(Self::EQName),
        ))
        .parse(rest)
    }
}

impl Display for NameTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            NameTest::EQName(x) => x.fmt(f),
            NameTest::Wildcard(x) => x.fmt(f),
        }
    }
}

/// Implementation of [`Wildcard`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Wildcard).
///
/// ```text
/// [48] Wildcard ::= "*" | (NCName ":*") | ("*:" NCName) | (BracedURILiteral "*")
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Wildcard<'a> {
    /// Any: `*`
    Any,

    /// Suffix: `NCName:*`
    Suffix(NCName<'a>),

    /// Prefix: `*:NCName`
    Prefix(NCName<'a>),

    /// URI qualified `Q{uri}*`
    UriQualified(BracedURILiteral<'a>),
}

impl Wildcard<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> Wildcard<'static> {
        match self {
            Self::Any => Wildcard::Any,
            Self::Suffix(x) => Wildcard::Suffix(x.into_owned()),
            Self::Prefix(x) => Wildcard::Prefix(x.into_owned()),
            Self::UriQualified(x) => Wildcard::UriQualified(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn Wildcard<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            // BracedURILiteral "*"
            terminated(BracedURILiteral::nom, tag("*")).map(Self::UriQualified),
            // NCName:*
            terminated(NCName::nom, tag(":*")).map(Self::Suffix),
            // *:NCName
            preceded(tag("*:"), NCName::nom).map(Self::Prefix),
            // *
            tag("*").map(|_| Self::Any),
        ))
        .parse(rest)
    }
}

impl Display for Wildcard<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Any => write!(f, "*"),
            Self::Suffix(x) => write!(f, "{x}:*"),
            Self::Prefix(x) => write!(f, "*:{x}"),
            Self::UriQualified(x) => write!(f, "{x}*"),
        }
    }
}

/// Implementation of [`PostfixExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-PostfixExpr).
///
/// ```text
/// [49] PostfixExpr ::= PrimaryExpr ( Predicate | ArgumentList | Lookup )*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PostfixExpr<'a> {
    /// Primary.
    pub primary: PrimaryExpr<'a>,
    /// Suffixes.
    pub suffixes: Vec<PostfixExprOp<'a>>,
}

/// Postfix expression operator.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum PostfixExprOp<'a> {
    /// Lookup.
    Lookup(Lookup<'a>),
    /// Predicate.
    Predicate(Predicate<'a>),
    /// Argument list.
    ArgumentList(ArgumentList<'a>),
}

impl PostfixExpr<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> PostfixExpr<'static> {
        PostfixExpr {
            primary: self.primary.into_owned(),
            suffixes: self
                .suffixes
                .into_iter()
                .map(PostfixExprOp::into_owned)
                .collect(),
        }
    }
}

impl_nom_parser! {
    fn PostfixExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, primary) = PrimaryExpr::nom(rest)?;
        let (rest, suffixes) = many0(alt((
            Predicate::nom.map(PostfixExprOp::Predicate),
            ArgumentList::nom.map(PostfixExprOp::ArgumentList),
            Lookup::nom.map(PostfixExprOp::Lookup),
        )))
        .parse(rest)?;

        Ok((rest, Self { primary, suffixes }))
    }
}

impl Display for PostfixExpr<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        self.primary.fmt(f)?;

        for suffix in &self.suffixes {
            match suffix {
                PostfixExprOp::Predicate(x) => x.fmt(f)?,
                PostfixExprOp::ArgumentList(x) => x.fmt(f)?,
                PostfixExprOp::Lookup(x) => x.fmt(f)?,
            }
        }

        Ok(())
    }
}

impl PostfixExprOp<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> PostfixExprOp<'static> {
        match self {
            Self::Lookup(x) => PostfixExprOp::Lookup(x.into_owned()),
            Self::Predicate(x) => PostfixExprOp::Predicate(x.into_owned()),
            Self::ArgumentList(x) => PostfixExprOp::ArgumentList(x.into_owned()),
        }
    }
}

/// Implementation of [`PredicateList`](https://www.w3.org/TR/xpath-31/#prod-xpath31-PredicateList).
///
/// ```text
/// [51] PredicateList ::= Predicate*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PredicateList<'a>(pub Vec<Predicate<'a>>);

impl PredicateList<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> PredicateList<'static> {
        PredicateList(self.0.into_iter().map(Predicate::into_owned).collect())
    }
}

impl_deref_mut!(PredicateList<'a>, Vec<Predicate<'a>>);

impl_nom_parser! {
    fn PredicateList<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        many0(Predicate::nom).map(Self).parse(rest)
    }
}

impl Display for PredicateList<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        for pred in &self.0 {
            write!(f, "{pred}")?;
        }
        Ok(())
    }
}

/// Implementation of [`Predicate`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Predicate).
///
/// ```text
/// [52] Predicate ::= "[" Expr "]"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Predicate<'a>(pub Expr<'a>);

impl Predicate<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> Predicate<'static> {
        Predicate(self.0.into_owned())
    }
}

impl_deref_mut!(Predicate<'a>, Expr<'a>);

impl_nom_parser! {
    fn Predicate<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(trim0(tag("[")), Expr::nom, trim0(tag("]")))
            .map(Self)
            .parse(rest)
    }
}

impl Display for Predicate<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "[{}]", self.0)
    }
}

/// Implementation of [`Lookup`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Lookup).
///
/// ```text
/// [53] Lookup ::= "?" KeySpecifier
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Lookup<'a>(pub KeySpecifier<'a>);

impl Lookup<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> Lookup<'static> {
        Lookup(self.0.into_owned())
    }
}

impl_deref_mut!(Lookup<'a>, KeySpecifier<'a>);

impl_nom_parser! {
    fn Lookup<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        preceded(tag("?"), KeySpecifier::nom).map(Self).parse(rest)
    }
}

impl Display for Lookup<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "?{}", self.0)
    }
}

/// Implementation of [`KeySpecifier`](https://www.w3.org/TR/xpath-31/#prod-xpath31-KeySpecifier).
///
/// ```text
/// [54] KeySpecifier ::= NCName | IntegerLiteral | ParenthesizedExpr | "*"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum KeySpecifier<'a> {
    /// Wildcard.
    Wildcard,
    /// Nc name.
    NCName(NCName<'a>),
    /// Integer.
    Integer(IntegerLiteral),
    /// Parens.
    Parens(ParenthesizedExpr<'a>),
}

impl KeySpecifier<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> KeySpecifier<'static> {
        match self {
            Self::Wildcard => KeySpecifier::Wildcard,
            Self::NCName(x) => KeySpecifier::NCName(x.into_owned()),
            Self::Integer(x) => KeySpecifier::Integer(x),
            Self::Parens(x) => KeySpecifier::Parens(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn KeySpecifier<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            tag("*").map(|_| Self::Wildcard),
            ParenthesizedExpr::nom.map(Self::Parens),
            IntegerLiteral::nom.map(Self::Integer),
            NCName::nom.map(Self::NCName),
        ))
        .parse(rest)
    }
}

impl Display for KeySpecifier<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::NCName(x) => x.fmt(f),
            Self::Integer(x) => x.fmt(f),
            Self::Parens(x) => x.fmt(f),
            Self::Wildcard => write!(f, "*"),
        }
    }
}

/// Implementation of [`UnaryLookup`](https://www.w3.org/TR/xpath-31/#prod-xpath31-UnaryLookup).
///
/// ```text
/// [76] UnaryLookup ::= "?" KeySpecifier
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UnaryLookup<'a>(pub KeySpecifier<'a>);

impl UnaryLookup<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> UnaryLookup<'static> {
        UnaryLookup(self.0.into_owned())
    }
}

impl_deref_mut!(UnaryLookup<'a>, KeySpecifier<'a>);

impl_nom_parser! {
    fn UnaryLookup<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        preceded(tag("?"), KeySpecifier::nom).map(Self).parse(rest)
    }
}

impl Display for UnaryLookup<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "?{}", self.0)
    }
}
