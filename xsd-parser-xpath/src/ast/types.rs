//! Sequence types, item types and kind tests.

use nom::{
    branch::alt,
    bytes::complete::tag,
    combinator::{cond, opt},
    error::Error,
    sequence::{delimited, preceded, terminated},
    IResult, Parser,
};

use super::{blanks, trim0, DepthGuard, EQName, NCName, StringLiteral};

/// Implementation of [`SingleType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SingleType).
///
/// ```text
/// [77] SingleType ::= SimpleTypeName "?"?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct SingleType<'a> {
    /// Name.
    pub(crate) name: EQName<'a>,
    /// Optional.
    pub(crate) optional: bool,
}

impl_nom_parser! {
    fn SingleType<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        (EQName::nom, opt(trim0(tag("?"))))
            .map(|(name, opt)| Self {
                name,
                optional: opt.is_some(),
            })
            .parse(input)
    }
}

/// Implementation of [`SequenceType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SequenceType).
///
/// ```text
/// [79] SequenceType ::= ("empty-sequence" "(" ")") | (ItemType OccurrenceIndicator?)
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum SequenceType<'a> {
    /// Empty.
    Empty,
    /// Typed.
    Typed {
        /// Item type.
        item_type: ItemType<'a>,
        /// Occurrence.
        occurrence: Option<OccurrenceIndicator>,
    },
}

impl_nom_parser! {
    fn SequenceType<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        alt((
            (
                trim0(tag("empty-sequence")),
                trim0(tag("(")),
                trim0(tag(")")),
            )
                .map(|_| Self::Empty),
            (ItemType::nom, opt(OccurrenceIndicator::nom)).map(|(item_type, occurrence)| {
                Self::Typed {
                    item_type,
                    occurrence,
                }
            }),
        ))
        .parse(input)
    }
}

/// Implementation of [`OccurrenceIndicator`](https://www.w3.org/TR/xpath-31/#prod-xpath31-OccurrenceIndicator).
///
/// ```text
/// [80] OccurrenceIndicator ::= "?" | "*" | "+"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum OccurrenceIndicator {
    /// Optional.
    Optional, // ?
    /// Zero or more.
    ZeroOrMore, // *
    /// One or more.
    OneOrMore, // +
}

impl_nom_parser! {
    fn OccurrenceIndicator::nom(input: &[u8]) -> IResult<&[u8], Self> {
        alt((
            tag("?").map(|_| Self::Optional),
            tag("*").map(|_| Self::ZeroOrMore),
            tag("+").map(|_| Self::OneOrMore),
        ))
        .parse(input)
    }
}

/// Implementation of [`ItemType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ItemType).
///
/// ```text
/// [81] ItemType ::= KindTest
///                | "item" "(" ")"
///                | AtomicOrUnionType
///                | ParenthesizedItemType
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum ItemType<'a> {
    /// Any item.
    AnyItem,
    /// Kind test.
    KindTest(Box<KindTest<'a>>),
    /// Atomic or union.
    AtomicOrUnion(Box<EQName<'a>>),
    /// Parens.
    Parens(Box<ParenthesizedItemType<'a>>),
}

impl_nom_parser! {
    fn ItemType<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let _guard = DepthGuard::enter(input)?;

        alt((
            (trim0(tag("item")), trim0(tag("(")), trim0(tag(")"))).map(|_| Self::AnyItem),
            KindTest::nom.map(Box::new).map(Self::KindTest),
            EQName::nom.map(Box::new).map(Self::AtomicOrUnion),
            ParenthesizedItemType::nom.map(Box::new).map(Self::Parens),
        ))
        .parse(input)
    }
}

/// Implementation of [`KindTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-KindTest).
///
/// The names and types inside the tests are parsed, but only what the compiler asks is kept.
///
/// ```text
/// [83] KindTest          ::= DocumentTest
///                              | ElementTest
///                              | AttributeTest
///                              | SchemaElementTest
///                              | SchemaAttributeTest
///                              | PITest
///                              | CommentTest
///                              | TextTest
///                              | NamespaceNodeTest
///                              | AnyKindTest
/// [84] AnyKindTest       ::= "node" "(" ")"
/// [85] DocumentTest      ::= "document-node" "(" (ElementTest | SchemaElementTest)? ")"
/// [86] TextTest          ::= "text" "(" ")"
/// [87] CommentTest       ::= "comment" "(" ")"
/// [88] NamespaceNodeTest ::= "namespace-node" "(" ")"
/// [89] PITest            ::= "processing-instruction" "(" (NCName | StringLiteral)? ")"
/// [92] SchemaAttributeTest ::= "schema-attribute" "(" AttributeName ")"
/// [96] SchemaElementTest ::= "schema-element" "(" ElementName ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum KindTest<'a> {
    /// Document, `true` if it holds an element or schema element test.
    Document(bool),
    /// Element.
    Element(NamedTest<'a>),
    /// Attribute.
    Attribute(NamedTest<'a>),
    /// Schema element.
    SchemaElement,
    /// Schema attribute.
    SchemaAttribute,
    /// Pi.
    PI,
    /// Any kind.
    AnyKind,
    /// Namespace node.
    NamespaceNode,
    /// Comment.
    Comment,
    /// Text.
    Text,
}

impl_nom_parser! {
    fn KindTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        fn test(s: &str) -> impl Parser<&[u8], Output = (), Error = Error<&[u8]>> {
            (
                blanks,
                tag(s),
                blanks,
                tag("("),
                blanks,
                tag(")"),
                blanks,
            )
                .map(|_| ())
        }

        fn schema_test(s: &str) -> impl Parser<&[u8], Output = (), Error = Error<&[u8]>> {
            (
                trim0(tag(s)),
                trim0(tag("(")),
                EQName::nom,
                trim0(tag(")")),
            )
                .map(|_| ())
        }

        alt((
            (
                trim0(tag("document-node")),
                trim0(tag("(")),
                opt(alt((
                    named_test("element", true).map(|_| ()),
                    schema_test("schema-element"),
                ))),
                trim0(tag(")")),
            )
                .map(|(_, _, inner, _)| Self::Document(inner.is_some())),
            named_test("element", true).map(Self::Element),
            named_test("attribute", false).map(Self::Attribute),
            schema_test("schema-element").map(|()| Self::SchemaElement),
            schema_test("schema-attribute").map(|()| Self::SchemaAttribute),
            (
                trim0(tag("processing-instruction")),
                trim0(tag("(")),
                opt(alt((NCName::nom.map(|_| ()), StringLiteral::nom.map(|_| ())))),
                trim0(tag(")")),
            )
                .map(|_| Self::PI),
            test("namespace-node").map(|()| Self::NamespaceNode),
            test("comment").map(|()| Self::Comment),
            test("text").map(|()| Self::Text),
            test("node").map(|()| Self::AnyKind),
        ))
        .parse(input)
    }
}

/// The name of an element or attribute test and whether it names a type.
///
/// ```text
/// [90] AttributeTest ::= "attribute" "(" (AttribNameOrWildcard ("," TypeName)?)? ")"
/// [94] ElementTest   ::= "element" "(" (ElementNameOrWildcard ("," TypeName "?"?)?)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct NamedTest<'a> {
    /// The name, `None` for a wildcard and for no name.
    pub(crate) name: Option<EQName<'a>>,
    /// Whether the test names a type.
    pub(crate) typed: bool,
}

/// `keyword(` with an optional name or `*`, which an optional type name follows. The type name of
/// an element test may end in a `?`, `nillable` allows it.
fn named_test<'a>(
    keyword: &'static str,
    nillable: bool,
) -> impl Parser<&'a [u8], Output = NamedTest<'a>, Error = Error<&'a [u8]>> {
    let type_name = preceded(
        trim0(tag(",")),
        terminated(EQName::nom, cond(nillable, opt(trim0(tag("?"))))),
    );
    let name = alt((trim0(tag("*")).map(|_| None), EQName::nom.map(Some)));

    delimited(
        (trim0(tag(keyword)), trim0(tag("("))),
        opt((name, opt(type_name))),
        trim0(tag(")")),
    )
    .map(|inner| match inner {
        Some((name, typed)) => NamedTest {
            name,
            typed: typed.is_some(),
        },
        None => NamedTest {
            name: None,
            typed: false,
        },
    })
}

/// Implementation of [`ParenthesizedItemType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ParenthesizedItemType).
///
/// ```text
/// [111] ParenthesizedItemType ::= "(" ItemType ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ParenthesizedItemType<'a>(pub(crate) ItemType<'a>);

impl_nom_parser! {
    fn ParenthesizedItemType<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        delimited(trim0(tag("(")), ItemType::nom, trim0(tag(")")))
            .map(Self)
            .parse(input)
    }
}
