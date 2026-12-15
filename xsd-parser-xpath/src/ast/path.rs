//! Path expressions, steps, node tests, predicates and lookups.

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
    is_reserved_function_name, trim0, BracedURILiteral, EQName, Expr, KindTest, NCName,
    PrimaryExpr, QName,
};

/// Implementation of [`PathExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-PathExpr).
///
/// ```text
/// [36] PathExpr ::= ("/" RelativePathExpr?) | ("//" RelativePathExpr) | RelativePathExpr
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum PathExpr<'a> {
    /// Root.
    Root(Option<RelativePathExpr<'a>>),
    /// Descendant.
    Descendant(RelativePathExpr<'a>),
    /// Relative.
    Relative(RelativePathExpr<'a>),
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

/// Implementation of [`RelativePathExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-RelativePathExpr).
///
/// ```text
/// [37] RelativePathExpr ::= StepExpr (("/" | "//") StepExpr)*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct RelativePathExpr<'a> {
    /// Left-most operand.
    pub(crate) head: StepExpr<'a>,
    /// Remaining operands (with their operators), in source order.
    pub(crate) tail: Vec<(RelativePathExprOp, StepExpr<'a>)>,
}

/// Relative path expression operator.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum RelativePathExprOp {
    /// Child.
    Child,
    /// Descendant.
    Descendant,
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

/// Implementation of [`StepExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-StepExpr).
///
/// ```text
/// [38] StepExpr ::= PostfixExpr | AxisStep
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum StepExpr<'a> {
    /// Axis.
    Axis(AxisStep<'a>),
    /// Postfix.
    Postfix(PostfixExpr<'a>),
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
pub(crate) struct AxisStep<'a> {
    /// Operator.
    pub(crate) op: AxisStepOp,
    /// Test.
    pub(crate) test: NodeTest<'a>,
    /// Predicates.
    pub(crate) predicates: PredicateList<'a>,
}

/// Helper type for [`AxisStep`].
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum AxisStepOp {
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

/// Implementation of [`NodeTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-NodeTest).
///
/// ```text
/// [46] NodeTest ::= KindTest | NameTest
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum NodeTest<'a> {
    /// Kind.
    Kind(KindTest<'a>),
    /// Name.
    Name(NameTest<'a>),
}

impl NodeTest<'_> {
    /// The `node()` kind test.
    #[must_use]
    pub(crate) fn node() -> Self {
        Self::Kind(KindTest::AnyKind)
    }
}

impl_nom_parser! {
    fn NodeTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((KindTest::nom.map(Self::Kind), NameTest::nom.map(Self::Name))).parse(rest)
    }
}

/// Implementation of [`NameTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-NameTest).
///
/// ```text
/// [47] NameTest ::= EQName | Wildcard
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum NameTest<'a> {
    /// Eq name.
    EQName(EQName<'a>),
    /// Wildcard.
    Wildcard(Wildcard<'a>),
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

/// Implementation of [`Wildcard`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Wildcard).
///
/// ```text
/// [48] Wildcard ::= "*" | (NCName ":*") | ("*:" NCName) | (BracedURILiteral "*")
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum Wildcard<'a> {
    /// Any: `*`
    Any,

    /// Suffix: `NCName:*`
    Suffix(NCName<'a>),

    /// Prefix: `*:NCName`
    Prefix(NCName<'a>),

    /// URI qualified `Q{uri}*`
    UriQualified(BracedURILiteral<'a>),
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

/// Implementation of [`PostfixExpr`](https://www.w3.org/TR/xpath-31/#prod-xpath31-PostfixExpr).
///
/// ```text
/// [49] PostfixExpr ::= PrimaryExpr Predicate*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct PostfixExpr<'a> {
    /// Primary.
    pub(crate) primary: PrimaryExpr<'a>,
    /// Predicates.
    pub(crate) predicates: Vec<Predicate<'a>>,
}

impl_nom_parser! {
    fn PostfixExpr<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, primary) = PrimaryExpr::nom(rest)?;
        let (rest, predicates) = many0(Predicate::nom).parse(rest)?;

        Ok((rest, Self { primary, predicates }))
    }
}

/// Implementation of [`PredicateList`](https://www.w3.org/TR/xpath-31/#prod-xpath31-PredicateList).
///
/// ```text
/// [51] PredicateList ::= Predicate*
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct PredicateList<'a>(pub(crate) Vec<Predicate<'a>>);

impl_nom_parser! {
    fn PredicateList<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        many0(Predicate::nom).map(Self).parse(rest)
    }
}

/// Implementation of [`Predicate`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Predicate).
///
/// ```text
/// [52] Predicate ::= "[" Expr "]"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct Predicate<'a>(pub(crate) Expr<'a>);

impl_nom_parser! {
    fn Predicate<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(trim0(tag("[")), Expr::nom, trim0(tag("]")))
            .map(Self)
            .parse(rest)
    }
}
