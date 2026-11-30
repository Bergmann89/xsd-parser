//! Sequence types, item types and kind tests.

use std::fmt::{Display, Formatter, Result as FmtResult};

use nom::{
    branch::alt,
    bytes::complete::{tag, tag_no_case},
    character::complete::multispace0,
    combinator::opt,
    error::Error,
    multi::separated_list0,
    sequence::{delimited, preceded},
    IResult, Parser,
};

use super::{trim0, EQName, NCName, StringLiteral};

/// Implementation of [`SingleType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SingleType).
///
/// ```text
/// [77] SingleType ::= SimpleTypeName "?"?
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SingleType<'a> {
    /// Name.
    pub name: SimpleTypeName<'a>,
    /// Optional.
    pub optional: bool,
}

impl SingleType<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> SingleType<'static> {
        SingleType {
            name: self.name.into_owned(),
            optional: self.optional,
        }
    }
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

impl Display for SingleType<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        if self.optional {
            write!(f, "{}?", self.name)
        } else {
            write!(f, "{}", self.name)
        }
    }
}

/// Implementation of [`TypeDeclaration`](https://www.w3.org/TR/xpath-31/#prod-xpath31-TypeDeclaration).
///
/// ```text
/// [78] TypeDeclaration ::= "as" SequenceType
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TypeDeclaration<'a>(pub SequenceType<'a>);

impl TypeDeclaration<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> TypeDeclaration<'static> {
        TypeDeclaration(self.0.into_owned())
    }
}

impl_deref_mut!(TypeDeclaration<'a>, SequenceType<'a>);

impl_nom_parser! {
    fn TypeDeclaration<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        preceded(tag_no_case("as"), SequenceType::nom)
            .map(Self)
            .parse(rest)
    }
}

impl Display for TypeDeclaration<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "as {}", self.0)
    }
}

/// Implementation of [`SequenceType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SequenceType).
///
/// ```text
/// [79] SequenceType ::= ("empty-sequence" "(" ")") | (ItemType OccurrenceIndicator?)
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum SequenceType<'a> {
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

impl SequenceType<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> SequenceType<'static> {
        match self {
            Self::Empty => SequenceType::Empty,
            Self::Typed {
                item_type,
                occurrence,
            } => SequenceType::Typed {
                item_type: item_type.into_owned(),
                occurrence,
            },
        }
    }
}

impl_nom_parser! {
    fn SequenceType<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            (
                trim0(tag_no_case("empty-sequence")),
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

impl Display for SequenceType<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Empty => write!(f, "empty-sequence()"),
            Self::Typed {
                item_type,
                occurrence,
            } => {
                write!(f, "{}", item_type)?;
                if let Some(ind) = occurrence {
                    write!(f, "{}", ind)?;
                }
                Ok(())
            }
        }
    }
}

/// Implementation of [`OccurrenceIndicator`](https://www.w3.org/TR/xpath-31/#prod-xpath31-OccurrenceIndicator).
///
/// ```text
/// [80] OccurrenceIndicator ::= "?" | "*" | "+"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum OccurrenceIndicator {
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

impl Display for OccurrenceIndicator {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Optional => write!(f, "?"),
            Self::ZeroOrMore => write!(f, "*"),
            Self::OneOrMore => write!(f, "+"),
        }
    }
}

/// Implementation of [`ItemType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ItemType).
///
/// ```text
/// [81] ItemType ::= KindTest
///                | "item" "(" ")"
///                | FunctionTest
///                | MapTest
///                | ArrayTest
///                | AtomicOrUnionType
///                | ParenthesizedItemType
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ItemType<'a> {
    /// Any item.
    AnyItem,
    /// Kind test.
    KindTest(Box<KindTest<'a>>),
    /// Function.
    Function(Box<FunctionTest<'a>>),
    /// Map.
    Map(Box<MapTest<'a>>),
    /// Array.
    Array(Box<ArrayTest<'a>>),
    /// Atomic or union.
    AtomicOrUnion(Box<AtomicOrUnionType<'a>>),
    /// Parens.
    Parens(Box<ParenthesizedItemType<'a>>),
}

impl ItemType<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ItemType<'static> {
        match self {
            Self::AnyItem => ItemType::AnyItem,
            Self::KindTest(x) => ItemType::KindTest(Box::new(x.into_owned())),
            Self::Function(x) => ItemType::Function(Box::new(x.into_owned())),
            Self::Map(x) => ItemType::Map(Box::new(x.into_owned())),
            Self::Array(x) => ItemType::Array(Box::new(x.into_owned())),
            Self::AtomicOrUnion(x) => ItemType::AtomicOrUnion(Box::new(x.into_owned())),
            Self::Parens(x) => ItemType::Parens(Box::new(x.into_owned())),
        }
    }
}

impl_nom_parser! {
    fn ItemType<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            (trim0(tag_no_case("item")), trim0(tag("(")), trim0(tag(")"))).map(|_| Self::AnyItem),
            KindTest::nom.map(Box::new).map(Self::KindTest),
            FunctionTest::nom.map(Box::new).map(Self::Function),
            MapTest::nom.map(Box::new).map(Self::Map),
            ArrayTest::nom.map(Box::new).map(Self::Array),
            AtomicOrUnionType::nom
                .map(Box::new)
                .map(Self::AtomicOrUnion),
            ParenthesizedItemType::nom.map(Box::new).map(Self::Parens),
        ))
        .parse(rest)
    }
}

impl Display for ItemType<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::AnyItem => write!(f, "item()"),
            Self::KindTest(k) => k.fmt(f),
            Self::Function(ft) => ft.fmt(f),
            Self::Map(mt) => mt.fmt(f),
            Self::Array(at) => at.fmt(f),
            Self::AtomicOrUnion(a) => a.fmt(f),
            Self::Parens(inner) => write!(f, "({})", inner),
        }
    }
}

/// Implementation of [`AtomicOrUnionType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AtomicOrUnionType).
///
/// ```text
/// [82] AtomicOrUnionType ::= EQName
/// ```
pub type AtomicOrUnionType<'a> = EQName<'a>;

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
pub enum KindTest<'a> {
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

impl KindTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> KindTest<'static> {
        match self {
            Self::Document(x) => KindTest::Document(x.into_owned()),
            Self::Element(x) => KindTest::Element(x.into_owned()),
            Self::Attribute(x) => KindTest::Attribute(x.into_owned()),
            Self::SchemaElement(x) => KindTest::SchemaElement(x.into_owned()),
            Self::SchemaAttribute(x) => KindTest::SchemaAttribute(x.into_owned()),
            Self::PI(x) => KindTest::PI(x.into_owned()),
            Self::AnyKind => KindTest::AnyKind,
            Self::NamespaceNode => KindTest::NamespaceNode,
            Self::Comment => KindTest::Comment,
            Self::Text => KindTest::Text,
        }
    }
}

impl_nom_parser! {
    fn KindTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        fn test(s: &str) -> impl Parser<&[u8], Output = (), Error = Error<&[u8]>> {
            (
                multispace0,
                tag_no_case(s),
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

impl Display for KindTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Document(k) => k.fmt(f),
            Self::Element(k) => k.fmt(f),
            Self::Attribute(k) => k.fmt(f),
            Self::SchemaElement(k) => k.fmt(f),
            Self::SchemaAttribute(k) => k.fmt(f),
            Self::PI(k) => k.fmt(f),
            Self::NamespaceNode => write!(f, "namespace-node()"),
            Self::AnyKind => write!(f, "node()"),
            Self::Comment => write!(f, "comment()"),
            Self::Text => write!(f, "text()"),
        }
    }
}

/// ```text
/// [85] DocumentTest ::= "document-node" "(" (ElementTest | SchemaElementTest)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct DocumentTest<'a>(pub Option<DocumentTestEntry<'a>>);

/// Document test entry.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DocumentTestEntry<'a> {
    /// Element.
    Element(ElementTest<'a>),
    /// Schema element.
    SchemaElement(SchemaElementTest<'a>),
}

impl DocumentTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> DocumentTest<'static> {
        DocumentTest(self.0.map(DocumentTestEntry::into_owned))
    }
}

impl_deref_mut!(DocumentTest<'a>, Option<DocumentTestEntry<'a>>);

impl_nom_parser! {
    fn DocumentTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag_no_case("document-node")),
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

impl Display for DocumentTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "document-node(")?;
        if let Some(entry) = &self.0 {
            write!(f, "{entry}")?;
        }
        write!(f, ")")
    }
}

impl DocumentTestEntry<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> DocumentTestEntry<'static> {
        match self {
            Self::Element(x) => DocumentTestEntry::Element(x.into_owned()),
            Self::SchemaElement(x) => DocumentTestEntry::SchemaElement(x.into_owned()),
        }
    }
}

impl Display for DocumentTestEntry<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Element(e) => e.fmt(f),
            Self::SchemaElement(s) => s.fmt(f),
        }
    }
}

/// Implementation of [`PITest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-PITest).
///
/// ```text
/// [89] PITest ::= "processing-instruction" "(" (NCName | StringLiteral)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum PITest<'a> {
    /// Simple.
    Simple,
    /// Nc name.
    NCName(NCName<'a>),
    /// String.
    String(StringLiteral<'a>),
}

impl PITest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> PITest<'static> {
        match self {
            Self::Simple => PITest::Simple,
            Self::NCName(x) => PITest::NCName(x.into_owned()),
            Self::String(x) => PITest::String(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn PITest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(
            (
                trim0(tag_no_case("processing-instruction")),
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

impl Display for PITest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "processing-instruction(")?;

        match self {
            Self::Simple => (),
            Self::NCName(x) => x.fmt(f)?,
            Self::String(x) => x.fmt(f)?,
        }

        write!(f, ")")?;

        Ok(())
    }
}

/// Implementation of [`AttributeTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AttributeTest).
///
/// ```text
/// [90] AttributeTest ::= "attribute" "(" (AttribNameOrWildcard ("," TypeName)?)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AttributeTest<'a> {
    /// Name.
    pub name: Option<AttribNameOrWildcard<'a>>,
    /// Type name.
    pub type_name: Option<TypeName<'a>>,
}

impl AttributeTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> AttributeTest<'static> {
        AttributeTest {
            name: self.name.map(AttribNameOrWildcard::into_owned),
            type_name: self.type_name.map(TypeName::into_owned),
        }
    }
}

impl_nom_parser! {
    fn AttributeTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag_no_case("attribute")),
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

impl Display for AttributeTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "attribute(")?;

        if let Some(name) = &self.name {
            name.fmt(f)?;

            if let Some(ty) = &self.type_name {
                write!(f, ", {}", ty)?;
            }
        }

        write!(f, ")")?;

        Ok(())
    }
}

/// Implementation of [`AttribNameOrWildcard`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AttribNameOrWildcard).
///
/// ```text
/// [91] AttribNameOrWildcard ::= AttributeName | "*"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum AttribNameOrWildcard<'a> {
    /// Name.
    Name(AttributeName<'a>),
    /// Wildcard.
    Wildcard,
}

impl AttribNameOrWildcard<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> AttribNameOrWildcard<'static> {
        match self {
            Self::Name(x) => AttribNameOrWildcard::Name(x.into_owned()),
            Self::Wildcard => AttribNameOrWildcard::Wildcard,
        }
    }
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

impl Display for AttribNameOrWildcard<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Name(n) => n.fmt(f),
            Self::Wildcard => write!(f, "*"),
        }
    }
}

/// Implementation of [`SchemaAttributeTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SchemaAttributeTest).
///
/// ```text
/// [92] SchemaAttributeTest ::= "schema-attribute" "(" AttributeDeclaration ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SchemaAttributeTest<'a>(pub AttributeDeclaration<'a>);

impl SchemaAttributeTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> SchemaAttributeTest<'static> {
        SchemaAttributeTest(self.0.into_owned())
    }
}

impl_deref_mut!(SchemaAttributeTest<'a>, AttributeDeclaration<'a>);

impl_nom_parser! {
    fn SchemaAttributeTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag_no_case("schema-attribute")),
            trim0(tag("(")),
            AttributeDeclaration::nom,
            trim0(tag(")")),
        )
            .map(|(_, _, decl, _)| Self(decl))
            .parse(rest)
    }
}

impl Display for SchemaAttributeTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "schema-attribute({})", self.0)
    }
}

/// Implementation of [`AttributeDeclaration`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AttributeDeclaration).
///
/// ```text
/// [93] AttributeDeclaration ::= AttributeName
/// ```
pub type AttributeDeclaration<'a> = AttributeName<'a>;

/// Implementation of [`ElementTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ElementTest).
///
/// ```text
/// [94] ElementTest ::= "element" "(" (ElementNameOrWildcard ("," TypeName "?"?)?)? ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ElementTest<'a> {
    /// Name.
    pub name: Option<ElementNameOrWildcard<'a>>,
    /// Type name.
    pub type_name: Option<(TypeName<'a>, bool)>, // bool = is_optional
}

impl ElementTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ElementTest<'static> {
        ElementTest {
            name: self.name.map(ElementNameOrWildcard::into_owned),
            type_name: self.type_name.map(|(x, b)| (x.into_owned(), b)),
        }
    }
}

impl_nom_parser! {
    fn ElementTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag_no_case("element")),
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

impl Display for ElementTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "element(")?;

        if let Some(name) = &self.name {
            name.fmt(f)?;

            if let Some((ty, opt)) = &self.type_name {
                write!(f, ", {}", ty)?;

                if *opt {
                    write!(f, "?")?;
                }
            }
        }

        write!(f, ")")?;

        Ok(())
    }
}

/// Implementation of [`ElementNameOrWildcard`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ElementNameOrWildcard).
///
/// ```text
/// [95] ElementNameOrWildcard ::= ElementName | "*"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ElementNameOrWildcard<'a> {
    /// Name.
    Name(ElementName<'a>),
    /// Wildcard.
    Wildcard,
}

impl ElementNameOrWildcard<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ElementNameOrWildcard<'static> {
        match self {
            Self::Name(x) => ElementNameOrWildcard::Name(x.into_owned()),
            Self::Wildcard => ElementNameOrWildcard::Wildcard,
        }
    }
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

impl Display for ElementNameOrWildcard<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Name(n) => n.fmt(f),
            Self::Wildcard => write!(f, "*"),
        }
    }
}

/// Implementation of [`SchemaElementTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SchemaElementTest).
///
/// ```text
/// [96] SchemaElementTest ::= "schema-element" "(" ElementDeclaration ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SchemaElementTest<'a>(pub ElementDeclaration<'a>);

impl SchemaElementTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> SchemaElementTest<'static> {
        SchemaElementTest(self.0.into_owned())
    }
}

impl_deref_mut!(SchemaElementTest<'a>, ElementDeclaration<'a>);

impl_nom_parser! {
    fn SchemaElementTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag_no_case("schema-element")),
            trim0(tag("(")),
            ElementDeclaration::nom,
            trim0(tag(")")),
        )
            .map(|(_, _, decl, _)| Self(decl))
            .parse(rest)
    }
}

impl Display for SchemaElementTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "schema-element({})", self.0)
    }
}

/// Implementation of [`ElementDeclaration`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ElementDeclaration).
///
/// ```text
/// [97] ElementDeclaration ::= ElementName
/// ```
pub type ElementDeclaration<'a> = ElementName<'a>;

/// Implementation of [`AttributeName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-AttributeName).
///
/// ```text
/// [98] AttributeName ::= EQName
/// ```
pub type AttributeName<'a> = EQName<'a>;

/// Implementation of [`ElementName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ElementName).
///
/// ```text
/// [99] ElementName ::= EQName
/// ```
pub type ElementName<'a> = EQName<'a>;

/// Implementation of [`SimpleTypeName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-SimpleTypeName).
///
/// ```text
/// [100] SimpleTypeName ::= TypeName
/// ```
pub type SimpleTypeName<'a> = TypeName<'a>;

/// Implementation of [`TypeName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-TypeName).
///
/// ```text
/// [101] TypeName ::= EQName
/// ```
pub type TypeName<'a> = EQName<'a>;

/// Implementation of [`FunctionTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-FunctionTest).
///
/// ```text
/// [102] FunctionTest    ::= AnyFunctionTest | TypedFunctionTest
/// [103] AnyFunctionTest ::= "function" "(" "*" ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum FunctionTest<'a> {
    /// Any.
    Any,
    /// Typed.
    Typed(TypedFunctionTest<'a>),
}

impl FunctionTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> FunctionTest<'static> {
        match self {
            Self::Any => FunctionTest::Any,
            Self::Typed(x) => FunctionTest::Typed(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn FunctionTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            (
                multispace0,
                tag_no_case("function"),
                multispace0,
                tag("("),
                multispace0,
                tag("*"),
                multispace0,
                tag(")"),
                multispace0,
            )
                .map(|_| Self::Any),
            TypedFunctionTest::nom.map(Self::Typed),
        ))
        .parse(rest)
    }
}

impl Display for FunctionTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Any => write!(f, "function(*)"),
            Self::Typed(t) => t.fmt(f),
        }
    }
}

/// Implementation of [`TypedFunctionTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-TypedFunctionTest).
///
/// ```text
/// [104] TypedFunctionTest ::= "function" "(" (SequenceType ("," SequenceType)*)? ")" "as" SequenceType
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TypedFunctionTest<'a> {
    /// Param types.
    pub param_types: Vec<SequenceType<'a>>,
    /// Return type.
    pub return_type: SequenceType<'a>,
}

impl TypedFunctionTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> TypedFunctionTest<'static> {
        TypedFunctionTest {
            param_types: self
                .param_types
                .into_iter()
                .map(SequenceType::into_owned)
                .collect(),
            return_type: self.return_type.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn TypedFunctionTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag_no_case("function")),
            trim0(tag("(")),
            separated_list0(trim0(tag(",")), SequenceType::nom),
            trim0(tag(")")),
            trim0(tag_no_case("as")),
            SequenceType::nom,
        )
            .map(|(_, _, param_types, _, _, return_type)| Self {
                param_types,
                return_type,
            })
            .parse(rest)
    }
}

impl Display for TypedFunctionTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "function(")?;
        for (i, ty) in self.param_types.iter().enumerate() {
            if i > 0 {
                write!(f, ", {}", ty)?;
            } else {
                write!(f, "{}", ty)?;
            }
        }
        write!(f, ") as {}", self.return_type)
    }
}

/// Implementation of [`MapTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-MapTest).
///
/// ```text
/// [105] MapTest    ::= AnyMapTest | TypedMapTest
/// [106] AnyMapTest ::= "map" "(" "*" ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum MapTest<'a> {
    /// Any.
    Any,
    /// Typed.
    Typed(TypedMapTest<'a>),
}

impl MapTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> MapTest<'static> {
        match self {
            Self::Any => MapTest::Any,
            Self::Typed(x) => MapTest::Typed(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn MapTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            (
                multispace0,
                tag_no_case("map"),
                multispace0,
                tag("("),
                multispace0,
                tag("*"),
                multispace0,
                tag(")"),
                multispace0,
            )
                .map(|_| Self::Any),
            TypedMapTest::nom.map(Self::Typed),
        ))
        .parse(rest)
    }
}

impl Display for MapTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Any => write!(f, "map(*)"),
            Self::Typed(t) => t.fmt(f),
        }
    }
}

/// Implementation of [`TypedMapTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-TypedMapTest).
///
/// ```text
/// [107] TypedMapTest ::= "map" "(" AtomicOrUnionType "," SequenceType ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TypedMapTest<'a> {
    /// Key type.
    pub key_type: AtomicOrUnionType<'a>,
    /// Value type.
    pub value_type: SequenceType<'a>,
}

impl TypedMapTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> TypedMapTest<'static> {
        TypedMapTest {
            key_type: self.key_type.into_owned(),
            value_type: self.value_type.into_owned(),
        }
    }
}

impl_nom_parser! {
    fn TypedMapTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag_no_case("map")),
            trim0(tag("(")),
            AtomicOrUnionType::nom,
            trim0(tag(",")),
            SequenceType::nom,
            trim0(tag(")")),
        )
            .map(|(_, _, key_type, _, value_type, _)| Self {
                key_type,
                value_type,
            })
            .parse(rest)
    }
}

impl Display for TypedMapTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "map({}, {})", self.key_type, self.value_type)
    }
}

/// Implementation of [`ArrayTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ArrayTest).
///
/// ```text
/// [108] ArrayTest    ::= AnyArrayTest | TypedArrayTest
/// [109] AnyArrayTest ::= "array" "(" "*" ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ArrayTest<'a> {
    /// Any.
    Any,
    /// Typed.
    Typed(TypedArrayTest<'a>),
}

impl ArrayTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ArrayTest<'static> {
        match self {
            Self::Any => ArrayTest::Any,
            Self::Typed(x) => ArrayTest::Typed(x.into_owned()),
        }
    }
}

impl_nom_parser! {
    fn ArrayTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            (
                multispace0,
                tag_no_case("array"),
                multispace0,
                tag("("),
                multispace0,
                tag("*"),
                multispace0,
                tag(")"),
                multispace0,
            )
                .map(|_| Self::Any),
            TypedArrayTest::nom.map(Self::Typed),
        ))
        .parse(rest)
    }
}

impl Display for ArrayTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Any => write!(f, "array(*)"),
            Self::Typed(t) => t.fmt(f),
        }
    }
}

/// Implementation of [`TypedArrayTest`](https://www.w3.org/TR/xpath-31/#prod-xpath31-TypedArrayTest).
///
/// ```text
/// [110] TypedArrayTest ::= "array" "(" SequenceType ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TypedArrayTest<'a>(pub SequenceType<'a>);

impl TypedArrayTest<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> TypedArrayTest<'static> {
        TypedArrayTest(self.0.into_owned())
    }
}

impl_deref_mut!(TypedArrayTest<'a>, SequenceType<'a>);

impl_nom_parser! {
    fn TypedArrayTest<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (
            trim0(tag_no_case("array")),
            trim0(tag("(")),
            SequenceType::nom,
            trim0(tag(")")),
        )
            .map(|(_, _, ty, _)| Self(ty))
            .parse(rest)
    }
}

impl Display for TypedArrayTest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "array({})", self.0)
    }
}

/// Implementation of [`ParenthesizedItemType`](https://www.w3.org/TR/xpath-31/#prod-xpath31-ParenthesizedItemType).
///
/// ```text
/// [111] ParenthesizedItemType ::= "(" ItemType ")"
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ParenthesizedItemType<'a>(pub ItemType<'a>);

impl ParenthesizedItemType<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> ParenthesizedItemType<'static> {
        ParenthesizedItemType(self.0.into_owned())
    }
}

impl_deref_mut!(ParenthesizedItemType<'a>, ItemType<'a>);

impl_nom_parser! {
    fn ParenthesizedItemType<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(trim0(tag("(")), ItemType::nom, trim0(tag(")")))
            .map(Self)
            .parse(rest)
    }
}

impl Display for ParenthesizedItemType<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "({})", self.0)
    }
}
