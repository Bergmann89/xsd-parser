//! Sequence types, item types and kind tests.

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::multispace0,
    combinator::opt,
    error::Error,
    sequence::{delimited, preceded},
    IResult, Parser,
};

use super::{trim0, DepthGuard, EQName, NCName, StringLiteral};

/// Implementation of [`SingleType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SingleType).
///
/// ```text
/// [77] SingleType ::= SimpleTypeName "?"?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct SingleType<'a> {
    /// Name.
    pub(crate) name: SimpleTypeName<'a>,
    /// Optional.
    pub(crate) optional: bool,
}

impl_nom_parser! {
    fn SingleType<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (SimpleTypeName::nom, opt(tag("?")))
            .map(|(name, opt)| Self {
                name,
                optional: opt.is_some(),
            })
            .parse(rest)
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
        let rest = input.trim_ascii();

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
        .parse(rest)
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
        let rest = input.trim_ascii();

        alt((
            tag("?").map(|_| Self::Optional),
            tag("*").map(|_| Self::ZeroOrMore),
            tag("+").map(|_| Self::OneOrMore),
        ))
        .parse(rest)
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
    AtomicOrUnion(Box<AtomicOrUnionType<'a>>),
    /// Parens.
    Parens(Box<ParenthesizedItemType<'a>>),
}

impl_nom_parser! {
    fn ItemType<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let _guard = DepthGuard::enter(input)?;
        let rest = input.trim_ascii();

        alt((
            (trim0(tag("item")), trim0(tag("(")), trim0(tag(")"))).map(|_| Self::AnyItem),
            KindTest::nom.map(Box::new).map(Self::KindTest),
            AtomicOrUnionType::nom
                .map(Box::new)
                .map(Self::AtomicOrUnion),
            ParenthesizedItemType::nom.map(Box::new).map(Self::Parens),
        ))
        .parse(rest)
    }
}

/// Implementation of [`AtomicOrUnionType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AtomicOrUnionType).
///
/// ```text
/// [82] AtomicOrUnionType ::= EQName
/// ```
pub(crate) type AtomicOrUnionType<'a> = EQName<'a>;

/// Implementation of [`KindTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-KindTest).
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
/// [86] TextTest          ::= "text" "(" ")"
/// [87] CommentTest       ::= "comment" "(" ")"
/// [88] NamespaceNodeTest ::= "namespace-node" "(" ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum KindTest<'a> {
    /// Document.
    Document(DocumentTest<'a>),
    /// Element.
    Element(ElementTest<'a>),
    /// Attribute.
    Attribute(AttributeTest<'a>),
    /// Schema element.
    SchemaElement(SchemaElementTest<'a>),
    /// Schema attribute.
    SchemaAttribute(SchemaAttributeTest<'a>),
    /// Pi.
    PI(PITest<'a>),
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
                multispace0,
                tag(s),
                multispace0,
                tag("("),
                multispace0,
                tag(")"),
                multispace0,
            )
                .map(|_| ())
        }

        let rest = input.trim_ascii();

        alt((
            DocumentTest::nom.map(Self::Document),
            ElementTest::nom.map(Self::Element),
            AttributeTest::nom.map(Self::Attribute),
            SchemaElementTest::nom.map(Self::SchemaElement),
            SchemaAttributeTest::nom.map(Self::SchemaAttribute),
            PITest::nom.map(Self::PI),
            test("namespace-node").map(|()| Self::NamespaceNode),
            test("comment").map(|()| Self::Comment),
            test("text").map(|()| Self::Text),
            test("node").map(|()| Self::AnyKind),
        ))
        .parse(rest)
    }
}

/// ```text
/// [85] DocumentTest ::= "document-node" "(" (ElementTest | SchemaElementTest)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DocumentTest<'a>(pub(crate) Option<DocumentTestEntry<'a>>);

/// Document test entry.
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum DocumentTestEntry<'a> {
    /// Element.
    Element(ElementTest<'a>),
    /// Schema element.
    SchemaElement(SchemaElementTest<'a>),
}

impl_nom_parser! {
    fn DocumentTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag("document-node")),
            trim0(tag("(")),
            opt(alt((
                ElementTest::nom.map(DocumentTestEntry::Element),
                SchemaElementTest::nom.map(DocumentTestEntry::SchemaElement),
            ))),
            trim0(tag(")")),
        )
            .map(|(_, _, entry, _)| Self(entry))
            .parse(rest)
    }
}

/// Implementation of [`PITest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-PITest).
///
/// ```text
/// [89] PITest ::= "processing-instruction" "(" (NCName | StringLiteral)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum PITest<'a> {
    /// Simple.
    Simple,
    /// Nc name.
    NCName(NCName<'a>),
    /// String.
    String(StringLiteral<'a>),
}

impl_nom_parser! {
    fn PITest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(
            (
                trim0(tag("processing-instruction")),
                trim0(tag("(")),
            ),
            opt(alt((
                NCName::nom.map(Self::NCName),
                StringLiteral::nom.map(Self::String),
            )))
            .map(|o| o.unwrap_or(Self::Simple)),
            trim0(tag(")")),
        )
        .parse(rest)
    }
}

/// Implementation of [`AttributeTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AttributeTest).
///
/// ```text
/// [90] AttributeTest ::= "attribute" "(" (AttribNameOrWildcard ("," TypeName)?)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct AttributeTest<'a> {
    /// Name.
    pub(crate) name: Option<AttribNameOrWildcard<'a>>,
    /// Type name.
    pub(crate) type_name: Option<TypeName<'a>>,
}

impl_nom_parser! {
    fn AttributeTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag("attribute")),
            trim0(tag("(")),
            opt((
                AttribNameOrWildcard::nom,
                opt(preceded(tag(","), TypeName::nom)),
            )),
            trim0(tag(")")),
        )
            .map(|(_, _, inner, _)| {
                if let Some((name, type_name)) = inner {
                    Self {
                        name: Some(name),
                        type_name,
                    }
                } else {
                    Self {
                        name: None,
                        type_name: None,
                    }
                }
            })
            .parse(rest)
    }
}

/// Implementation of [`AttribNameOrWildcard`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AttribNameOrWildcard).
///
/// ```text
/// [91] AttribNameOrWildcard ::= AttributeName | "*"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum AttribNameOrWildcard<'a> {
    /// Name.
    Name(AttributeName<'a>),
    /// Wildcard.
    Wildcard,
}

impl_nom_parser! {
    fn AttribNameOrWildcard<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            tag("*").map(|_| Self::Wildcard),
            AttributeName::nom.map(Self::Name),
        ))
        .parse(rest)
    }
}

/// Implementation of [`SchemaAttributeTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SchemaAttributeTest).
///
/// ```text
/// [92] SchemaAttributeTest ::= "schema-attribute" "(" AttributeDeclaration ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct SchemaAttributeTest<'a>(pub(crate) AttributeDeclaration<'a>);

impl_nom_parser! {
    fn SchemaAttributeTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag("schema-attribute")),
            trim0(tag("(")),
            AttributeDeclaration::nom,
            trim0(tag(")")),
        )
            .map(|(_, _, decl, _)| Self(decl))
            .parse(rest)
    }
}

/// Implementation of [`AttributeDeclaration`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AttributeDeclaration).
///
/// ```text
/// [93] AttributeDeclaration ::= AttributeName
/// ```
pub(crate) type AttributeDeclaration<'a> = AttributeName<'a>;

/// Implementation of [`ElementTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ElementTest).
///
/// ```text
/// [94] ElementTest ::= "element" "(" (ElementNameOrWildcard ("," TypeName "?"?)?)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ElementTest<'a> {
    /// Name.
    pub(crate) name: Option<ElementNameOrWildcard<'a>>,
    /// Type name.
    pub(crate) type_name: Option<(TypeName<'a>, bool)>, // bool = is_optional
}

impl_nom_parser! {
    fn ElementTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag("element")),
            trim0(tag("(")),
            opt((
                ElementNameOrWildcard::nom,
                opt((tag(","), TypeName::nom, opt(tag("?")))
                    .map(|(_, t, opt_q)| (t, opt_q.is_some()))),
            )),
            trim0(tag(")")),
        )
            .map(|(_, _, inner, _)| {
                if let Some((name, type_info)) = inner {
                    Self {
                        name: Some(name),
                        type_name: type_info,
                    }
                } else {
                    Self {
                        name: None,
                        type_name: None,
                    }
                }
            })
            .parse(rest)
    }
}

/// Implementation of [`ElementNameOrWildcard`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ElementNameOrWildcard).
///
/// ```text
/// [95] ElementNameOrWildcard ::= ElementName | "*"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum ElementNameOrWildcard<'a> {
    /// Name.
    Name(ElementName<'a>),
    /// Wildcard.
    Wildcard,
}

impl_nom_parser! {
    fn ElementNameOrWildcard<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            tag("*").map(|_| Self::Wildcard),
            ElementName::nom.map(Self::Name),
        ))
        .parse(rest)
    }
}

/// Implementation of [`SchemaElementTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SchemaElementTest).
///
/// ```text
/// [96] SchemaElementTest ::= "schema-element" "(" ElementDeclaration ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct SchemaElementTest<'a>(pub(crate) ElementDeclaration<'a>);

impl_nom_parser! {
    fn SchemaElementTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag("schema-element")),
            trim0(tag("(")),
            ElementDeclaration::nom,
            trim0(tag(")")),
        )
            .map(|(_, _, decl, _)| Self(decl))
            .parse(rest)
    }
}

/// Implementation of [`ElementDeclaration`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ElementDeclaration).
///
/// ```text
/// [97] ElementDeclaration ::= ElementName
/// ```
pub(crate) type ElementDeclaration<'a> = ElementName<'a>;

/// Implementation of [`AttributeName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AttributeName).
///
/// ```text
/// [98] AttributeName ::= EQName
/// ```
pub(crate) type AttributeName<'a> = EQName<'a>;

/// Implementation of [`ElementName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ElementName).
///
/// ```text
/// [99] ElementName ::= EQName
/// ```
pub(crate) type ElementName<'a> = EQName<'a>;

/// Implementation of [`SimpleTypeName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleTypeName).
///
/// ```text
/// [100] SimpleTypeName ::= TypeName
/// ```
pub(crate) type SimpleTypeName<'a> = TypeName<'a>;

/// Implementation of [`TypeName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-TypeName).
///
/// ```text
/// [101] TypeName ::= EQName
/// ```
pub(crate) type TypeName<'a> = EQName<'a>;

/// Implementation of [`ParenthesizedItemType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ParenthesizedItemType).
///
/// ```text
/// [111] ParenthesizedItemType ::= "(" ItemType ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ParenthesizedItemType<'a>(pub(crate) ItemType<'a>);

impl_nom_parser! {
    fn ParenthesizedItemType<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(trim0(tag("(")), ItemType::nom, trim0(tag(")")))
            .map(Self)
            .parse(rest)
    }
}
