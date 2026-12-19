use core::{ops::Deref, str::from_utf8};
use xsd_parser_runtime::{
    facets::ValidateError,
    misc::Namespace,
    quick_xml::{
        whitespace_collapse, DeserializeBytes, DeserializeHelper, Error, ErrorKind, RawByteStr,
        RootNames, WithDeserializer, WithDeserializerFromBytes,
    },
    xml::{AnyAttributes, AnyElement, Mixed, Text, Token},
};
pub const NS_XS: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema");
pub const NS_XML: Namespace = Namespace::new_const(b"http://www.w3.org/XML/1998/namespace");
pub const NS_XSI: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema-instance");
pub type Schema = SchemaElementType;
#[derive(Debug)]
pub struct SchemaElementType {
    pub any_attribute: AnyAttributes,
    pub target_namespace: Option<Token>,
    pub version: Option<Token>,
    pub final_default: FullDerivationSetType,
    pub block_default: BlockSetType,
    pub attribute_form_default: FormChoiceType,
    pub element_form_default: FormChoiceType,
    pub default_attributes: Option<Token>,
    pub xpath_default_namespace: XpathDefaultNamespaceType,
    pub id: Option<Token>,
    pub lang: Option<Lang>,
    pub content: Vec<SchemaElementTypeContent>,
}
#[derive(Debug)]
pub enum SchemaElementTypeContent {
    Include(IncludeElementType),
    Import(ImportElementType),
    Redefine(RedefineElementType),
    Override(OverrideElementType),
    Annotation(AnnotationElementType),
    DefaultOpenContent(DefaultOpenContentElementType),
    SimpleType(SimpleBaseTypeDyn),
    ComplexType(ComplexBaseTypeDyn),
    Group(GroupDyn),
    AttributeGroup(AttributeGroupDyn),
    Element(ElementDyn),
    Attribute(AttributeType),
    Notation(NotationElementType),
}
impl SchemaElementType {
    #[must_use]
    pub fn default_final_default() -> FullDerivationSetType {
        FullDerivationSetType::BlockSetItemList(BlockSetItemList(Vec::new()))
    }
    #[must_use]
    pub fn default_block_default() -> BlockSetType {
        BlockSetType::BlockSetItemList(BlockSetItemList(Vec::new()))
    }
    #[must_use]
    pub fn default_attribute_form_default() -> FormChoiceType {
        FormChoiceType::Unqualified
    }
    #[must_use]
    pub fn default_element_form_default() -> FormChoiceType {
        FormChoiceType::Unqualified
    }
    #[must_use]
    pub fn default_xpath_default_namespace() -> XpathDefaultNamespaceType {
        XpathDefaultNamespaceType::Token(Token::new_const("##local"))
    }
}
impl WithDeserializer for SchemaElementType {
    type Deserializer = quick_xml_deserialize::SchemaElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"schema")];
}
impl WithDeserializer for SchemaElementTypeContent {
    type Deserializer = quick_xml_deserialize::SchemaElementTypeContentDeserializer;
}
///A utility type, not for public use
///
///#all or (possibly empty) subset of {extension, restriction, list, union}
#[derive(Debug)]
pub enum FullDerivationSetType {
    All,
    BlockSetItemList(BlockSetItemList),
}
impl DeserializeBytes for FullDerivationSetType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"#all" => Ok(Self::All),
            x => Ok(Self::BlockSetItemList(BlockSetItemList::deserialize_bytes(
                helper, x,
            )?)),
        }
    }
}
impl WithDeserializerFromBytes for FullDerivationSetType {}
#[derive(Debug, Default)]
pub struct BlockSetItemList(pub Vec<BlockSetItemType>);
impl DeserializeBytes for BlockSetItemList {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(helper.deserialize_list(bytes)?))
    }
}
impl WithDeserializerFromBytes for BlockSetItemList {}
///A utility type, not for public use
///
///#all or (possibly empty) subset of {substitution, extension,
///restriction}
#[derive(Debug)]
pub enum BlockSetType {
    All,
    BlockSetItemList(BlockSetItemList),
}
impl DeserializeBytes for BlockSetType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"#all" => Ok(Self::All),
            x => Ok(Self::BlockSetItemList(BlockSetItemList::deserialize_bytes(
                helper, x,
            )?)),
        }
    }
}
impl WithDeserializerFromBytes for BlockSetType {}
///A utility type, not for public use
#[derive(Debug)]
pub enum FormChoiceType {
    Qualified,
    Unqualified,
}
impl DeserializeBytes for FormChoiceType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"qualified" => Ok(Self::Qualified),
            b"unqualified" => Ok(Self::Unqualified),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for FormChoiceType {}
#[derive(Debug)]
pub enum XpathDefaultNamespaceType {
    Token(Token),
    DefaultNamespace,
    TargetNamespace,
    Local,
}
impl DeserializeBytes for XpathDefaultNamespaceType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"##defaultNamespace" => Ok(Self::DefaultNamespace),
            b"##targetNamespace" => Ok(Self::TargetNamespace),
            b"##local" => Ok(Self::Local),
            x => Ok(Self::Token(Token::deserialize_bytes(helper, x)?)),
        }
    }
}
impl WithDeserializerFromBytes for XpathDefaultNamespaceType {}
#[derive(Debug)]
pub enum Lang {
    Token(Token),
    String(String),
}
impl DeserializeBytes for Lang {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let mut errors = Vec::new();
        match Token::deserialize_bytes(helper, bytes) {
            Ok(value) => return Ok(Self::Token(value)),
            Err(error) => errors.push(Box::new(error)),
        }
        match String::deserialize_bytes(helper, bytes) {
            Ok(value) => return Ok(Self::String(value)),
            Err(error) => errors.push(Box::new(error)),
        }
        Err(Error::from(ErrorKind::InvalidUnion(errors.into())))
    }
}
impl WithDeserializerFromBytes for Lang {}
#[derive(Debug)]
pub struct IncludeElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub schema_location: Token,
    pub annotation: Option<AnnotationElementType>,
}
impl WithDeserializer for IncludeElementType {
    type Deserializer = quick_xml_deserialize::IncludeElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"include")];
}
#[derive(Debug)]
pub struct ImportElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub namespace: Option<Token>,
    pub schema_location: Option<Token>,
    pub annotation: Option<AnnotationElementType>,
}
impl WithDeserializer for ImportElementType {
    type Deserializer = quick_xml_deserialize::ImportElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"import")];
}
#[derive(Debug)]
pub struct RedefineElementType {
    pub any_attribute: AnyAttributes,
    pub schema_location: Token,
    pub id: Option<Token>,
    pub content: Vec<RedefineElementTypeContent>,
}
#[derive(Debug)]
pub enum RedefineElementTypeContent {
    Annotation(AnnotationElementType),
    SimpleType(SimpleBaseTypeDyn),
    ComplexType(ComplexBaseTypeDyn),
    Group(GroupDyn),
    AttributeGroup(AttributeGroupDyn),
}
impl WithDeserializer for RedefineElementType {
    type Deserializer = quick_xml_deserialize::RedefineElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"redefine")];
}
impl WithDeserializer for RedefineElementTypeContent {
    type Deserializer = quick_xml_deserialize::RedefineElementTypeContentDeserializer;
}
#[derive(Debug)]
pub struct OverrideElementType {
    pub any_attribute: AnyAttributes,
    pub schema_location: Token,
    pub id: Option<Token>,
    pub content: Vec<OverrideElementTypeContent>,
}
#[derive(Debug)]
pub enum OverrideElementTypeContent {
    Annotation(AnnotationElementType),
    SimpleType(SimpleBaseTypeDyn),
    ComplexType(ComplexBaseTypeDyn),
    Group(GroupDyn),
    AttributeGroup(AttributeGroupDyn),
    Element(ElementDyn),
    Attribute(AttributeType),
    Notation(NotationElementType),
}
impl WithDeserializer for OverrideElementType {
    type Deserializer = quick_xml_deserialize::OverrideElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"override")];
}
impl WithDeserializer for OverrideElementTypeContent {
    type Deserializer = quick_xml_deserialize::OverrideElementTypeContentDeserializer;
}
#[derive(Debug)]
pub struct AnnotationElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub content: Vec<AnnotationElementTypeContent>,
}
#[derive(Debug)]
pub enum AnnotationElementTypeContent {
    Appinfo(AppinfoElementType),
    Documentation(DocumentationElementType),
}
impl WithDeserializer for AnnotationElementType {
    type Deserializer = quick_xml_deserialize::AnnotationElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"annotation")];
}
impl WithDeserializer for AnnotationElementTypeContent {
    type Deserializer = quick_xml_deserialize::AnnotationElementTypeContentDeserializer;
}
#[derive(Debug)]
pub struct DefaultOpenContentElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub applies_to_empty: bool,
    pub mode: DefaultOpenContentModeType,
    pub annotation: Option<AnnotationElementType>,
    pub any: WildcardType,
}
impl DefaultOpenContentElementType {
    #[must_use]
    pub fn default_applies_to_empty() -> bool {
        false
    }
    #[must_use]
    pub fn default_mode() -> DefaultOpenContentModeType {
        DefaultOpenContentModeType::Interleave
    }
}
impl WithDeserializer for DefaultOpenContentElementType {
    type Deserializer = quick_xml_deserialize::DefaultOpenContentElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(
        Some(b"http://www.w3.org/2001/XMLSchema"),
        b"defaultOpenContent",
    )];
}
#[derive(Debug)]
pub struct SimpleBaseTypeDyn {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub final_: Option<SimpleDerivationSetType>,
    ///Can be restricted to required or forbidden
    pub name: Option<Token>,
    pub content: Vec<SimpleBaseTypeDynContent>,
}
#[derive(Debug)]
pub enum SimpleBaseTypeDynContent {
    Annotation(AnnotationElementType),
    Restriction(RestrictionElementType),
    List(ListElementType),
    Union(UnionElementType),
}
impl WithDeserializer for SimpleBaseTypeDyn {
    type Deserializer = quick_xml_deserialize::SimpleBaseTypeDynDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"simpleType")];
}
impl WithDeserializer for SimpleBaseTypeDynContent {
    type Deserializer = quick_xml_deserialize::SimpleBaseTypeDynContentDeserializer;
}
#[derive(Debug)]
pub struct ComplexBaseTypeDyn {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    ///Will be restricted to required or prohibited
    pub name: Option<Token>,
    ///Not allowed if simpleContent child is chosen.
    ///May be overridden by setting on complexContent child.
    pub mixed: Option<bool>,
    pub abstract_: bool,
    pub final_: Option<DerivationSetType>,
    pub block: Option<DerivationSetType>,
    pub default_attributes_apply: bool,
    pub content: Vec<ComplexBaseTypeDynContent>,
}
#[derive(Debug)]
pub enum ComplexBaseTypeDynContent {
    Annotation(AnnotationElementType),
    SimpleContent(SimpleContentElementType),
    ComplexContent(ComplexContentElementType),
    OpenContent(OpenContentElementType),
    Group(GroupDyn),
    All(GroupDyn),
    Choice(GroupDyn),
    Sequence(GroupDyn),
    Attribute(AttributeType),
    AttributeGroup(AttributeGroupDyn),
    AnyAttribute(AnyAttributeElementType),
    Assert(AssertionType),
}
impl ComplexBaseTypeDyn {
    #[must_use]
    pub fn default_abstract_() -> bool {
        false
    }
    #[must_use]
    pub fn default_default_attributes_apply() -> bool {
        true
    }
}
impl WithDeserializer for ComplexBaseTypeDyn {
    type Deserializer = quick_xml_deserialize::ComplexBaseTypeDynDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"complexType")];
}
impl WithDeserializer for ComplexBaseTypeDynContent {
    type Deserializer = quick_xml_deserialize::ComplexBaseTypeDynContentDeserializer;
}
///group type for explicit groups, named top-level groups and
///group references
///
///for element, group and attributeGroup,
///which both define and reference
///
///for all particles
#[derive(Debug)]
pub struct GroupDyn {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub name: Option<Token>,
    pub ref_: Option<Token>,
    pub min_occurs: usize,
    pub max_occurs: AllNniType,
    pub content: Vec<GroupDynContent>,
}
///group type for explicit groups, named top-level groups and
///group references
///
///for element, group and attributeGroup,
///which both define and reference
///
///for all particles
#[derive(Debug)]
pub enum GroupDynContent {
    Annotation(AnnotationElementType),
    Element(ElementDyn),
    Group(GroupDyn),
    All(GroupDyn),
    Choice(GroupDyn),
    Sequence(GroupDyn),
    Any(AnyElementType),
}
impl GroupDyn {
    #[must_use]
    pub fn default_min_occurs() -> usize {
        1usize
    }
    #[must_use]
    pub fn default_max_occurs() -> AllNniType {
        AllNniType::Usize(1usize)
    }
}
impl WithDeserializer for GroupDyn {
    type Deserializer = quick_xml_deserialize::GroupDynDeserializer;
    const ROOT_NAMES: RootNames = &[
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"all"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"choice"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"group"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"sequence"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"Group"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"NamedGroupAll"),
    ];
}
impl WithDeserializer for GroupDynContent {
    type Deserializer = quick_xml_deserialize::GroupDynContentDeserializer;
}
///for element, group and attributeGroup,
///which both define and reference
#[derive(Debug)]
pub struct AttributeGroupDyn {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub name: Option<Token>,
    pub ref_: Option<Token>,
    pub content: Vec<AttributeGroupDynContent>,
}
///for element, group and attributeGroup,
///which both define and reference
#[derive(Debug)]
pub enum AttributeGroupDynContent {
    Annotation(AnnotationElementType),
    Attribute(AttributeType),
    AttributeGroup(AttributeGroupDyn),
    AnyAttribute(AnyAttributeElementType),
}
impl WithDeserializer for AttributeGroupDyn {
    type Deserializer = quick_xml_deserialize::AttributeGroupDynDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"attributeGroup")];
}
impl WithDeserializer for AttributeGroupDynContent {
    type Deserializer = quick_xml_deserialize::AttributeGroupDynContentDeserializer;
}
///The element element can be used either
///at the top level to define an element-type binding globally,
///or within a content model to either reference a globally-defined
///element or type or declare an element-type binding locally.
///The ref form is not allowed at the top level.
///
///for element, group and attributeGroup,
///which both define and reference
///
///for all particles
#[derive(Debug)]
pub struct ElementDyn {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub name: Option<Token>,
    pub ref_: Option<Token>,
    pub type_: Option<Token>,
    pub substitution_group: Option<EntitiesType>,
    pub min_occurs: usize,
    pub max_occurs: AllNniType,
    pub default: Option<String>,
    pub fixed: Option<String>,
    pub nillable: Option<bool>,
    pub abstract_: bool,
    pub final_: Option<DerivationSetType>,
    pub block: Option<BlockSetType>,
    pub form: Option<FormChoiceType>,
    pub target_namespace: Option<Token>,
    pub content: Vec<ElementDynContent>,
}
///The element element can be used either
///at the top level to define an element-type binding globally,
///or within a content model to either reference a globally-defined
///element or type or declare an element-type binding locally.
///The ref form is not allowed at the top level.
///
///for element, group and attributeGroup,
///which both define and reference
///
///for all particles
#[derive(Debug)]
pub enum ElementDynContent {
    Annotation(AnnotationElementType),
    SimpleType(SimpleBaseTypeDyn),
    ComplexType(ComplexBaseTypeDyn),
    Alternative(AltType),
    Unique(KeybaseType),
    Key(KeybaseType),
    Keyref(KeyrefElementType),
}
impl ElementDyn {
    #[must_use]
    pub fn default_min_occurs() -> usize {
        1usize
    }
    #[must_use]
    pub fn default_max_occurs() -> AllNniType {
        AllNniType::Usize(1usize)
    }
    #[must_use]
    pub fn default_abstract_() -> bool {
        false
    }
}
impl WithDeserializer for ElementDyn {
    type Deserializer = quick_xml_deserialize::ElementDynDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"element")];
}
impl WithDeserializer for ElementDynContent {
    type Deserializer = quick_xml_deserialize::ElementDynContentDeserializer;
}
///for element, group and attributeGroup,
///which both define and reference
#[derive(Debug)]
pub struct AttributeType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub name: Option<Token>,
    pub ref_: Option<Token>,
    pub type_: Option<Token>,
    pub use_: AttributeUseType,
    pub default: Option<String>,
    pub fixed: Option<String>,
    pub form: Option<FormChoiceType>,
    pub target_namespace: Option<Token>,
    pub inheritable: Option<bool>,
    pub annotation: Option<AnnotationElementType>,
    pub simple_type: Option<SimpleBaseTypeDyn>,
}
impl AttributeType {
    #[must_use]
    pub fn default_use_() -> AttributeUseType {
        AttributeUseType::Optional
    }
}
impl WithDeserializer for AttributeType {
    type Deserializer = quick_xml_deserialize::AttributeTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"attribute")];
}
#[derive(Debug)]
pub struct NotationElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub name: Token,
    pub public: Option<Token>,
    pub system: Option<Token>,
    pub annotation: Option<AnnotationElementType>,
}
impl WithDeserializer for NotationElementType {
    type Deserializer = quick_xml_deserialize::NotationElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"notation")];
}
pub type BlockSetItemType = DerivationControlType;
#[derive(Debug)]
pub struct AppinfoElementType {
    pub source: Option<Token>,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub content: Vec<AppinfoElementTypeContent>,
}
#[derive(Debug)]
pub struct AppinfoElementTypeContent {
    pub any: Mixed<AnyElement>,
}
impl WithDeserializer for AppinfoElementType {
    type Deserializer = quick_xml_deserialize::AppinfoElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"appinfo")];
}
impl WithDeserializer for AppinfoElementTypeContent {
    type Deserializer = quick_xml_deserialize::AppinfoElementTypeContentDeserializer;
}
#[derive(Debug)]
pub struct DocumentationElementType {
    pub source: Option<Token>,
    pub lang: Option<Lang>,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub content: Vec<DocumentationElementTypeContent>,
}
#[derive(Debug)]
pub struct DocumentationElementTypeContent {
    pub any: Mixed<AnyElement>,
}
impl WithDeserializer for DocumentationElementType {
    type Deserializer = quick_xml_deserialize::DocumentationElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"documentation")];
}
impl WithDeserializer for DocumentationElementTypeContent {
    type Deserializer = quick_xml_deserialize::DocumentationElementTypeContentDeserializer;
}
#[derive(Debug)]
pub enum DefaultOpenContentModeType {
    Interleave,
    Suffix,
}
impl DeserializeBytes for DefaultOpenContentModeType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"interleave" => Ok(Self::Interleave),
            b"suffix" => Ok(Self::Suffix),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for DefaultOpenContentModeType {}
#[derive(Debug)]
pub struct WildcardType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub namespace: Option<NamespaceListType>,
    pub not_namespace: Option<NotNamespaceType>,
    pub process_contents: ProcessContentsType,
    pub annotation: Option<AnnotationElementType>,
}
impl WildcardType {
    #[must_use]
    pub fn default_process_contents() -> ProcessContentsType {
        ProcessContentsType::Strict
    }
}
impl WithDeserializer for WildcardType {
    type Deserializer = quick_xml_deserialize::WildcardTypeDeserializer;
}
///#all or (possibly empty) subset of {restriction, extension, union, list}
///
///A utility type, not for public use
#[derive(Debug)]
pub enum SimpleDerivationSetType {
    All,
    BlockSetItemList(BlockSetItemList),
}
impl DeserializeBytes for SimpleDerivationSetType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"#all" => Ok(Self::All),
            x => Ok(Self::BlockSetItemList(BlockSetItemList::deserialize_bytes(
                helper, x,
            )?)),
        }
    }
}
impl WithDeserializerFromBytes for SimpleDerivationSetType {}
///base attribute and simpleType child are mutually
///exclusive, but one or other is required
#[derive(Debug)]
pub struct RestrictionElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub base: Option<Token>,
    pub content: Vec<RestrictionElementTypeContent>,
}
///base attribute and simpleType child are mutually
///exclusive, but one or other is required
#[derive(Debug)]
pub enum RestrictionElementTypeContent {
    Annotation(AnnotationElementType),
    SimpleType(SimpleBaseTypeDyn),
    Facet(Facet),
    Any(AnyElement),
}
impl WithDeserializer for RestrictionElementType {
    type Deserializer = quick_xml_deserialize::RestrictionElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"restriction")];
}
impl WithDeserializer for RestrictionElementTypeContent {
    type Deserializer = quick_xml_deserialize::RestrictionElementTypeContentDeserializer;
}
///itemType attribute and simpleType child are mutually
///exclusive, but one or other is required
#[derive(Debug)]
pub struct ListElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub item_type: Option<Token>,
    pub annotation: Option<AnnotationElementType>,
    pub simple_type: Option<Box<SimpleBaseTypeDyn>>,
}
impl WithDeserializer for ListElementType {
    type Deserializer = quick_xml_deserialize::ListElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"list")];
}
///memberTypes attribute must be non-empty or there must be
///at least one simpleType child
#[derive(Debug)]
pub struct UnionElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub member_types: Option<EntitiesType>,
    pub annotation: Option<AnnotationElementType>,
    pub simple_type: Vec<SimpleBaseTypeDyn>,
}
impl WithDeserializer for UnionElementType {
    type Deserializer = quick_xml_deserialize::UnionElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"union")];
}
///A utility type, not for public use
///
///#all or (possibly empty) subset of {extension, restriction}
#[derive(Debug)]
pub enum DerivationSetType {
    All,
    BlockSetItemList(BlockSetItemList),
}
impl DeserializeBytes for DerivationSetType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"#all" => Ok(Self::All),
            x => Ok(Self::BlockSetItemList(BlockSetItemList::deserialize_bytes(
                helper, x,
            )?)),
        }
    }
}
impl WithDeserializerFromBytes for DerivationSetType {}
#[derive(Debug)]
pub struct SimpleContentElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub content: Vec<SimpleContentElementTypeContent>,
}
#[derive(Debug)]
pub enum SimpleContentElementTypeContent {
    Annotation(AnnotationElementType),
    Restriction(RestrictionType),
    Extension(ExtensionType),
}
impl WithDeserializer for SimpleContentElementType {
    type Deserializer = quick_xml_deserialize::SimpleContentElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"simpleContent")];
}
impl WithDeserializer for SimpleContentElementTypeContent {
    type Deserializer = quick_xml_deserialize::SimpleContentElementTypeContentDeserializer;
}
#[derive(Debug)]
pub struct ComplexContentElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    ///Overrides any setting on complexType parent.
    pub mixed: Option<bool>,
    pub content: Vec<ComplexContentElementTypeContent>,
}
#[derive(Debug)]
pub enum ComplexContentElementTypeContent {
    Annotation(AnnotationElementType),
    Restriction(RestrictionType),
    Extension(ExtensionType),
}
impl WithDeserializer for ComplexContentElementType {
    type Deserializer = quick_xml_deserialize::ComplexContentElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"complexContent")];
}
impl WithDeserializer for ComplexContentElementTypeContent {
    type Deserializer = quick_xml_deserialize::ComplexContentElementTypeContentDeserializer;
}
#[derive(Debug)]
pub struct OpenContentElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub mode: OpenContentModeType,
    pub annotation: Option<AnnotationElementType>,
    pub any: Option<WildcardType>,
}
impl OpenContentElementType {
    #[must_use]
    pub fn default_mode() -> OpenContentModeType {
        OpenContentModeType::Interleave
    }
}
impl WithDeserializer for OpenContentElementType {
    type Deserializer = quick_xml_deserialize::OpenContentElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"openContent")];
}
#[derive(Debug)]
pub struct AnyAttributeElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub namespace: Option<NamespaceListType>,
    pub not_namespace: Option<NotNamespaceType>,
    pub process_contents: ProcessContentsType,
    pub not_q_name: Option<QnameListAType>,
    pub annotation: Option<AnnotationElementType>,
}
impl AnyAttributeElementType {
    #[must_use]
    pub fn default_process_contents() -> ProcessContentsType {
        ProcessContentsType::Strict
    }
}
impl WithDeserializer for AnyAttributeElementType {
    type Deserializer = quick_xml_deserialize::AnyAttributeElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"anyAttribute")];
}
#[derive(Debug)]
pub struct AssertionType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub test: Option<String>,
    pub xpath_default_namespace: Option<XpathDefaultNamespaceType>,
    pub annotation: Option<AnnotationElementType>,
}
impl WithDeserializer for AssertionType {
    type Deserializer = quick_xml_deserialize::AssertionTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"assertion")];
}
///for maxOccurs
#[derive(Debug)]
pub enum AllNniType {
    Usize(usize),
    Unbounded,
}
impl DeserializeBytes for AllNniType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"unbounded" => Ok(Self::Unbounded),
            x => Ok(Self::Usize(usize::deserialize_bytes(helper, x)?)),
        }
    }
}
impl WithDeserializerFromBytes for AllNniType {}
///for all particles
#[derive(Debug)]
pub struct AnyElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub namespace: Option<NamespaceListType>,
    pub not_namespace: Option<NotNamespaceType>,
    pub process_contents: ProcessContentsType,
    pub not_q_name: Option<QnameListType>,
    pub min_occurs: usize,
    pub max_occurs: AllNniType,
    pub annotation: Option<AnnotationElementType>,
}
impl AnyElementType {
    #[must_use]
    pub fn default_process_contents() -> ProcessContentsType {
        ProcessContentsType::Strict
    }
    #[must_use]
    pub fn default_min_occurs() -> usize {
        1usize
    }
    #[must_use]
    pub fn default_max_occurs() -> AllNniType {
        AllNniType::Usize(1usize)
    }
}
impl WithDeserializer for AnyElementType {
    type Deserializer = quick_xml_deserialize::AnyElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"any")];
}
#[derive(Debug, Default)]
pub struct EntitiesType(pub Vec<EntityType>);
impl DeserializeBytes for EntitiesType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(helper.deserialize_list(bytes)?))
    }
}
impl WithDeserializerFromBytes for EntitiesType {}
///This type is used for 'alternative' elements.
#[derive(Debug)]
pub struct AltType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub test: Option<String>,
    pub type_: Option<Token>,
    pub xpath_default_namespace: Option<XpathDefaultNamespaceType>,
    pub content: Vec<AltTypeContent>,
}
///This type is used for 'alternative' elements.
#[derive(Debug)]
pub enum AltTypeContent {
    Annotation(AnnotationElementType),
    SimpleType(SimpleBaseTypeDyn),
    ComplexType(ComplexBaseTypeDyn),
}
impl WithDeserializer for AltType {
    type Deserializer = quick_xml_deserialize::AltTypeDeserializer;
}
impl WithDeserializer for AltTypeContent {
    type Deserializer = quick_xml_deserialize::AltTypeContentDeserializer;
}
#[derive(Debug)]
pub struct KeybaseType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub name: Option<Token>,
    pub ref_: Option<Token>,
    pub annotation: Option<AnnotationElementType>,
    pub selector: Option<FieldElementType>,
    pub field: Vec<FieldElementType>,
}
impl WithDeserializer for KeybaseType {
    type Deserializer = quick_xml_deserialize::KeybaseTypeDeserializer;
    const ROOT_NAMES: RootNames = &[
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"key"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"unique"),
    ];
}
#[derive(Debug)]
pub struct KeyrefElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub name: Option<Token>,
    pub ref_: Option<Token>,
    pub refer: Option<Token>,
    pub annotation: Option<AnnotationElementType>,
    pub selector: Option<FieldElementType>,
    pub field: Vec<FieldElementType>,
}
impl WithDeserializer for KeyrefElementType {
    type Deserializer = quick_xml_deserialize::KeyrefElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://www.w3.org/2001/XMLSchema"), b"keyref")];
}
#[derive(Debug)]
pub enum AttributeUseType {
    Prohibited,
    Optional,
    Required,
}
impl DeserializeBytes for AttributeUseType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"prohibited" => Ok(Self::Prohibited),
            b"optional" => Ok(Self::Optional),
            b"required" => Ok(Self::Required),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for AttributeUseType {}
///A utility type, not for public use
#[derive(Debug)]
pub enum DerivationControlType {
    Substitution,
    Extension,
    Restriction,
    List,
    Union,
}
impl DeserializeBytes for DerivationControlType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"substitution" => Ok(Self::Substitution),
            b"extension" => Ok(Self::Extension),
            b"restriction" => Ok(Self::Restriction),
            b"list" => Ok(Self::List),
            b"union" => Ok(Self::Union),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for DerivationControlType {}
///A utility type, not for public use
#[derive(Debug)]
pub enum NamespaceListType {
    Any,
    Other,
    BasicNamespaceList(BasicNamespaceListType),
}
impl DeserializeBytes for NamespaceListType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"##any" => Ok(Self::Any),
            b"##other" => Ok(Self::Other),
            x => Ok(Self::BasicNamespaceList(
                BasicNamespaceListType::deserialize_bytes(helper, x)?,
            )),
        }
    }
}
impl WithDeserializerFromBytes for NamespaceListType {}
#[derive(Debug)]
pub struct NotNamespaceType(pub Vec<BasicNamespaceListItemType>);
impl NotNamespaceType {
    pub fn new(inner: Vec<BasicNamespaceListItemType>) -> Result<Self, ValidateError> {
        Self::validate_value(&inner)?;
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> Vec<BasicNamespaceListItemType> {
        self.0
    }
    pub fn validate_value(value: &Vec<BasicNamespaceListItemType>) -> Result<(), ValidateError> {
        if value.is_empty() {
            return Err(ValidateError::MinLength(1usize));
        }
        Ok(())
    }
}
impl From<NotNamespaceType> for Vec<BasicNamespaceListItemType> {
    fn from(value: NotNamespaceType) -> Vec<BasicNamespaceListItemType> {
        value.0
    }
}
impl TryFrom<Vec<BasicNamespaceListItemType>> for NotNamespaceType {
    type Error = ValidateError;
    fn try_from(value: Vec<BasicNamespaceListItemType>) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for NotNamespaceType {
    type Target = Vec<BasicNamespaceListItemType>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DeserializeBytes for NotNamespaceType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let inner = helper.deserialize_list(bytes)?;
        Ok(Self::new(inner).map_err(|error| (bytes, error))?)
    }
}
impl WithDeserializerFromBytes for NotNamespaceType {}
#[derive(Debug)]
pub enum ProcessContentsType {
    Skip,
    Lax,
    Strict,
}
impl DeserializeBytes for ProcessContentsType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"skip" => Ok(Self::Skip),
            b"lax" => Ok(Self::Lax),
            b"strict" => Ok(Self::Strict),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for ProcessContentsType {}
///An abstract element, representing facets in general.
///The facets defined by this spec are substitutable for
///this element, and implementation-defined facets should
///also name this as a substitution-group head.
#[derive(Debug)]
pub enum Facet {
    MinExclusive(FacetType),
    MinInclusive(FacetType),
    MaxExclusive(FacetType),
    MaxInclusive(FacetType),
    TotalDigits(FacetType),
    FractionDigits(FacetType),
    Length(FacetType),
    MinLength(FacetType),
    MaxLength(FacetType),
    Enumeration(FacetType),
    WhiteSpace(FacetType),
    Pattern(FacetType),
    Assertion(AssertionType),
    ExplicitTimezone(FacetType),
}
impl WithDeserializer for Facet {
    type Deserializer = quick_xml_deserialize::FacetDeserializer;
}
#[derive(Debug)]
pub struct RestrictionType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub base: Token,
    pub content: Vec<RestrictionTypeContent>,
}
#[derive(Debug)]
pub enum RestrictionTypeContent {
    Annotation(AnnotationElementType),
    OpenContent(OpenContentElementType),
    Group(GroupDyn),
    All(GroupDyn),
    Choice(GroupDyn),
    Sequence(GroupDyn),
    SimpleType(SimpleBaseTypeDyn),
    Facet(Facet),
    Any(AnyElement),
    Attribute(AttributeType),
    AttributeGroup(AttributeGroupDyn),
    AnyAttribute(AnyAttributeElementType),
    Assert(AssertionType),
}
impl WithDeserializer for RestrictionType {
    type Deserializer = quick_xml_deserialize::RestrictionTypeDeserializer;
}
impl WithDeserializer for RestrictionTypeContent {
    type Deserializer = quick_xml_deserialize::RestrictionTypeContentDeserializer;
}
#[derive(Debug)]
pub struct ExtensionType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub base: Token,
    pub content: Vec<ExtensionTypeContent>,
}
#[derive(Debug)]
pub enum ExtensionTypeContent {
    Annotation(AnnotationElementType),
    OpenContent(OpenContentElementType),
    Group(GroupDyn),
    All(GroupDyn),
    Choice(GroupDyn),
    Sequence(GroupDyn),
    Attribute(AttributeType),
    AttributeGroup(AttributeGroupDyn),
    AnyAttribute(AnyAttributeElementType),
    Assert(AssertionType),
}
impl WithDeserializer for ExtensionType {
    type Deserializer = quick_xml_deserialize::ExtensionTypeDeserializer;
}
impl WithDeserializer for ExtensionTypeContent {
    type Deserializer = quick_xml_deserialize::ExtensionTypeContentDeserializer;
}
#[derive(Debug)]
pub enum OpenContentModeType {
    None,
    Interleave,
    Suffix,
}
impl DeserializeBytes for OpenContentModeType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"none" => Ok(Self::None),
            b"interleave" => Ok(Self::Interleave),
            b"suffix" => Ok(Self::Suffix),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for OpenContentModeType {}
///A utility type, not for public use
#[derive(Debug, Default)]
pub struct QnameListAType(pub Vec<QnameListAItemType>);
impl DeserializeBytes for QnameListAType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(helper.deserialize_list(bytes)?))
    }
}
impl WithDeserializerFromBytes for QnameListAType {}
///A utility type, not for public use
#[derive(Debug, Default)]
pub struct QnameListType(pub Vec<QnameListItemType>);
impl DeserializeBytes for QnameListType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(helper.deserialize_list(bytes)?))
    }
}
impl WithDeserializerFromBytes for QnameListType {}
pub type EntityType = Token;
#[derive(Debug)]
pub struct FieldElementType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub xpath: Token,
    pub xpath_default_namespace: Option<XpathDefaultNamespaceType>,
    pub annotation: Option<AnnotationElementType>,
}
impl WithDeserializer for FieldElementType {
    type Deserializer = quick_xml_deserialize::FieldElementTypeDeserializer;
    const ROOT_NAMES: RootNames = &[
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"field"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"selector"),
    ];
}
///A utility type, not for public use
#[derive(Debug, Default)]
pub struct BasicNamespaceListType(pub Vec<BasicNamespaceListItemType>);
impl DeserializeBytes for BasicNamespaceListType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(helper.deserialize_list(bytes)?))
    }
}
impl WithDeserializerFromBytes for BasicNamespaceListType {}
#[derive(Debug)]
pub enum BasicNamespaceListItemType {
    Token(Token),
    TargetNamespace,
    Local,
}
impl DeserializeBytes for BasicNamespaceListItemType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"##targetNamespace" => Ok(Self::TargetNamespace),
            b"##local" => Ok(Self::Local),
            x => Ok(Self::Token(Token::deserialize_bytes(helper, x)?)),
        }
    }
}
impl WithDeserializerFromBytes for BasicNamespaceListItemType {}
#[derive(Debug)]
pub struct FacetType {
    pub any_attribute: AnyAttributes,
    pub id: Option<Token>,
    pub value: String,
    pub fixed: bool,
    pub annotation: Option<AnnotationElementType>,
}
impl FacetType {
    #[must_use]
    pub fn default_fixed() -> bool {
        false
    }
}
impl WithDeserializer for FacetType {
    type Deserializer = quick_xml_deserialize::FacetTypeDeserializer;
    const ROOT_NAMES: RootNames = &[
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"enumeration"),
        (
            Some(b"http://www.w3.org/2001/XMLSchema"),
            b"explicitTimezone",
        ),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"fractionDigits"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"length"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"maxExclusive"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"maxInclusive"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"maxLength"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"minExclusive"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"minInclusive"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"minLength"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"pattern"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"totalDigits"),
        (Some(b"http://www.w3.org/2001/XMLSchema"), b"whiteSpace"),
    ];
}
#[derive(Debug)]
pub enum QnameListAItemType {
    Token(Token),
    Defined,
}
impl DeserializeBytes for QnameListAItemType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"##defined" => Ok(Self::Defined),
            x => Ok(Self::Token(Token::deserialize_bytes(helper, x)?)),
        }
    }
}
impl WithDeserializerFromBytes for QnameListAItemType {}
#[derive(Debug)]
pub enum QnameListItemType {
    Token(Token),
    Defined,
    DefinedSibling,
}
impl DeserializeBytes for QnameListItemType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"##defined" => Ok(Self::Defined),
            b"##definedSibling" => Ok(Self::DefinedSibling),
            x => Ok(Self::Token(Token::deserialize_bytes(helper, x)?)),
        }
    }
}
impl WithDeserializerFromBytes for QnameListItemType {}
pub mod quick_xml_deserialize {
    use core::mem::replace;
    use xsd_parser_runtime::{
        quick_xml::{
            BytesStart, DeserializeHelper, Deserializer, DeserializerArtifact, DeserializerEvent,
            DeserializerOutput, DeserializerResult, ElementHandlerOutput, Error, ErrorKind, Event,
            RawByteStr, Wildcard, WildcardNamespaces, WithDeserializer,
        },
        xml::{AnyAttributes, AnyElement, Mixed, Text, Token},
    };
    #[derive(Debug)]
    pub struct SchemaElementTypeDeserializer {
        any_attribute: AnyAttributes,
        target_namespace: Option<Token>,
        version: Option<Token>,
        final_default: super::FullDerivationSetType,
        block_default: super::BlockSetType,
        attribute_form_default: super::FormChoiceType,
        element_form_default: super::FormChoiceType,
        default_attributes: Option<Token>,
        xpath_default_namespace: super::XpathDefaultNamespaceType,
        id: Option<Token>,
        lang: Option<super::Lang>,
        content: Vec<super::SchemaElementTypeContent>,
        state__: Box<SchemaElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SchemaElementTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::SchemaElementTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl SchemaElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut target_namespace: Option<Token> = None;
            let mut version: Option<Token> = None;
            let mut final_default: Option<super::FullDerivationSetType> = None;
            let mut block_default: Option<super::BlockSetType> = None;
            let mut attribute_form_default: Option<super::FormChoiceType> = None;
            let mut element_form_default: Option<super::FormChoiceType> = None;
            let mut default_attributes: Option<Token> = None;
            let mut xpath_default_namespace: Option<super::XpathDefaultNamespaceType> = None;
            let mut id: Option<Token> = None;
            let mut lang: Option<super::Lang> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"targetNamespace")
                ) {
                    helper.read_attrib(&mut target_namespace, b"targetNamespace", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"version")
                ) {
                    helper.read_attrib(&mut version, b"version", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"finalDefault")
                ) {
                    helper.read_attrib(&mut final_default, b"finalDefault", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"blockDefault")
                ) {
                    helper.read_attrib(&mut block_default, b"blockDefault", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"attributeFormDefault")
                ) {
                    helper.read_attrib(
                        &mut attribute_form_default,
                        b"attributeFormDefault",
                        &attrib.value,
                    )?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"elementFormDefault")
                ) {
                    helper.read_attrib(
                        &mut element_form_default,
                        b"elementFormDefault",
                        &attrib.value,
                    )?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"defaultAttributes")
                ) {
                    helper.read_attrib(
                        &mut default_attributes,
                        b"defaultAttributes",
                        &attrib.value,
                    )?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"xpathDefaultNamespace")
                ) {
                    helper.read_attrib(
                        &mut xpath_default_namespace,
                        b"xpathDefaultNamespace",
                        &attrib.value,
                    )?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"lang")
                ) {
                    helper.read_attrib(&mut lang, b"lang", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                target_namespace: target_namespace,
                version: version,
                final_default: final_default
                    .unwrap_or_else(super::SchemaElementType::default_final_default),
                block_default: block_default
                    .unwrap_or_else(super::SchemaElementType::default_block_default),
                attribute_form_default: attribute_form_default
                    .unwrap_or_else(super::SchemaElementType::default_attribute_form_default),
                element_form_default: element_form_default
                    .unwrap_or_else(super::SchemaElementType::default_element_form_default),
                default_attributes: default_attributes,
                xpath_default_namespace: xpath_default_namespace
                    .unwrap_or_else(super::SchemaElementType::default_xpath_default_namespace),
                id: id,
                lang: lang,
                content: Vec::new(),
                state__: Box::new(SchemaElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SchemaElementTypeDeserializerState,
        ) -> Result<(), Error> {
            if let SchemaElementTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::SchemaElementTypeContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SchemaElementTypeContent>,
            fallback: &mut Option<SchemaElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SchemaElementType> for SchemaElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SchemaElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SchemaElementType> {
            use SchemaElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output = <super::SchemaElementTypeContent as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::SchemaElementType, Error> {
            let state = replace(
                &mut *self.state__,
                SchemaElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SchemaElementType {
                any_attribute: self.any_attribute,
                target_namespace: self.target_namespace,
                version: self.version,
                final_default: self.final_default,
                block_default: self.block_default,
                attribute_form_default: self.attribute_form_default,
                element_form_default: self.element_form_default,
                default_attributes: self.default_attributes,
                xpath_default_namespace: self.xpath_default_namespace,
                id: self.id,
                lang: self.lang,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SchemaElementTypeContentDeserializer {
        state__: Box<SchemaElementTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum SchemaElementTypeContentDeserializerState {
        Init__,
        Include(
            Option<super::IncludeElementType>,
            Option<<super::IncludeElementType as WithDeserializer>::Deserializer>,
            Option<<super::IncludeElementType as WithDeserializer>::Deserializer>,
        ),
        Import(
            Option<super::ImportElementType>,
            Option<<super::ImportElementType as WithDeserializer>::Deserializer>,
            Option<<super::ImportElementType as WithDeserializer>::Deserializer>,
        ),
        Redefine(
            Option<super::RedefineElementType>,
            Option<<super::RedefineElementType as WithDeserializer>::Deserializer>,
            Option<<super::RedefineElementType as WithDeserializer>::Deserializer>,
        ),
        Override(
            Option<super::OverrideElementType>,
            Option<<super::OverrideElementType as WithDeserializer>::Deserializer>,
            Option<<super::OverrideElementType as WithDeserializer>::Deserializer>,
        ),
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        DefaultOpenContent(
            Option<super::DefaultOpenContentElementType>,
            Option<<super::DefaultOpenContentElementType as WithDeserializer>::Deserializer>,
            Option<<super::DefaultOpenContentElementType as WithDeserializer>::Deserializer>,
        ),
        SimpleType(
            Option<super::SimpleBaseTypeDyn>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        ComplexType(
            Option<super::ComplexBaseTypeDyn>,
            Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        Group(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        AttributeGroup(
            Option<super::AttributeGroupDyn>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
        ),
        Element(
            Option<super::ElementDyn>,
            Option<<super::ElementDyn as WithDeserializer>::Deserializer>,
            Option<<super::ElementDyn as WithDeserializer>::Deserializer>,
        ),
        Attribute(
            Option<super::AttributeType>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
        ),
        Notation(
            Option<super::NotationElementType>,
            Option<<super::NotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::NotationElementType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::SchemaElementTypeContent),
        Unknown__,
    }
    impl SchemaElementTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"include")
                ) {
                    let output =
                        <super::IncludeElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_include(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"import")
                ) {
                    let output =
                        <super::ImportElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_import(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"redefine")
                ) {
                    let output =
                        <super::RedefineElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_redefine(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"override")
                ) {
                    let output =
                        <super::OverrideElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_override_(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"defaultOpenContent")
                ) {
                    let output = <super::DefaultOpenContentElementType as WithDeserializer>::init(
                        helper, event,
                    )?;
                    return self.handle_default_open_content(
                        helper,
                        Default::default(),
                        None,
                        output,
                    );
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"simpleType")
                ) {
                    let output =
                        <super::SimpleBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_simple_type(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"complexType")
                ) {
                    let output =
                        <super::ComplexBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_complex_type(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"group")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attributeGroup")
                ) {
                    let output =
                        <super::AttributeGroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"element")
                ) {
                    let output = <super::ElementDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_element(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attribute")
                ) {
                    let output = <super::AttributeType as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"notation")
                ) {
                    let output =
                        <super::NotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_notation(helper, Default::default(), None, output);
                }
            }
            *self.state__ = SchemaElementTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: SchemaElementTypeContentDeserializerState,
        ) -> Result<super::SchemaElementTypeContent, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Include(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_include(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::Include(
                        helper.finish_element("include", values)?,
                    ))
                }
                S::Import(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_import(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::Import(
                        helper.finish_element("import", values)?,
                    ))
                }
                S::Redefine(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_redefine(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::Redefine(
                        helper.finish_element("redefine", values)?,
                    ))
                }
                S::Override(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_override_(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::Override(
                        helper.finish_element("override", values)?,
                    ))
                }
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::DefaultOpenContent(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_default_open_content(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::DefaultOpenContent(
                        helper.finish_element("defaultOpenContent", values)?,
                    ))
                }
                S::SimpleType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_simple_type(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::SimpleType(
                        helper.finish_element("simpleType", values)?,
                    ))
                }
                S::ComplexType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_complex_type(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::ComplexType(
                        helper.finish_element("complexType", values)?,
                    ))
                }
                S::Group(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_group(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::Group(
                        helper.finish_element("group", values)?,
                    ))
                }
                S::AttributeGroup(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute_group(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::AttributeGroup(
                        helper.finish_element("attributeGroup", values)?,
                    ))
                }
                S::Element(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_element(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::Element(
                        helper.finish_element("element", values)?,
                    ))
                }
                S::Attribute(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::Attribute(
                        helper.finish_element("attribute", values)?,
                    ))
                }
                S::Notation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_notation(&mut values, value)?;
                    }
                    Ok(super::SchemaElementTypeContent::Notation(
                        helper.finish_element("notation", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_include(
            values: &mut Option<super::IncludeElementType>,
            value: super::IncludeElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"include",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_import(
            values: &mut Option<super::ImportElementType>,
            value: super::ImportElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"import",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_redefine(
            values: &mut Option<super::RedefineElementType>,
            value: super::RedefineElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"redefine",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_override_(
            values: &mut Option<super::OverrideElementType>,
            value: super::OverrideElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"override",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_default_open_content(
            values: &mut Option<super::DefaultOpenContentElementType>,
            value: super::DefaultOpenContentElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"defaultOpenContent",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_simple_type(
            values: &mut Option<super::SimpleBaseTypeDyn>,
            value: super::SimpleBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"simpleType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_complex_type(
            values: &mut Option<super::ComplexBaseTypeDyn>,
            value: super::ComplexBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"complexType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_group(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"group",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute_group(
            values: &mut Option<super::AttributeGroupDyn>,
            value: super::AttributeGroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attributeGroup",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_element(
            values: &mut Option<super::ElementDyn>,
            value: super::ElementDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"element",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute(
            values: &mut Option<super::AttributeType>,
            value: super::AttributeType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attribute",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_notation(
            values: &mut Option<super::NotationElementType>,
            value: super::NotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"notation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_include<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::IncludeElementType>,
            fallback: Option<<super::IncludeElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::IncludeElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_include(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_include(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Include(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Include(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_import<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ImportElementType>,
            fallback: Option<<super::ImportElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ImportElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_import(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_import(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Import(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Import(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_redefine<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::RedefineElementType>,
            fallback: Option<<super::RedefineElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::RedefineElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_redefine(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_redefine(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Redefine(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Redefine(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_override_<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::OverrideElementType>,
            fallback: Option<<super::OverrideElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::OverrideElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_override_(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_override_(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Override(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Override(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_default_open_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::DefaultOpenContentElementType>,
            fallback: Option<
                <super::DefaultOpenContentElementType as WithDeserializer>::Deserializer,
            >,
            output: DeserializerOutput<'de, super::DefaultOpenContentElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_default_open_content(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_default_open_content(&mut values, data)?;
                    let data =
                        Self::finish_state(helper, S::DefaultOpenContent(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::DefaultOpenContent(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_simple_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::SimpleBaseTypeDyn>,
            fallback: Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_simple_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_simple_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::SimpleType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::SimpleType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_complex_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ComplexBaseTypeDyn>,
            fallback: Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ComplexBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_complex_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_complex_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::ComplexType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ComplexType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Group(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Group(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeGroupDyn>,
            fallback: Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeGroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AttributeGroup(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AttributeGroup(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_element<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ElementDyn>,
            fallback: Option<<super::ElementDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ElementDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_element(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_element(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Element(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Element(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeType>,
            fallback: Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Attribute(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Attribute(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_notation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::NotationElementType>,
            fallback: Option<<super::NotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::NotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_notation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_notation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Notation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Notation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SchemaElementTypeContent>
        for SchemaElementTypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SchemaElementTypeContent> {
            let deserializer = Self {
                state__: Box::new(SchemaElementTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        SchemaElementTypeContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SchemaElementTypeContent> {
            use SchemaElementTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Include(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Import(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_import(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Redefine(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_redefine(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Override(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_override_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::DefaultOpenContent(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_default_open_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::SimpleType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ComplexType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_complex_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Group(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AttributeGroup(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Element(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_element(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Attribute(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Notation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_notation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Include(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"include",
                            false,
                        )?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Import(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"import",
                            false,
                        )?;
                        match self.handle_import(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Redefine(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"redefine",
                            false,
                        )?;
                        match self.handle_redefine(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Override(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"override",
                            false,
                        )?;
                        match self.handle_override_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::DefaultOpenContent(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"defaultOpenContent",
                            false,
                        )?;
                        match self.handle_default_open_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::SimpleType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleType",
                            false,
                        )?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ComplexType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"complexType",
                            false,
                        )?;
                        match self.handle_complex_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Group(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"group",
                            false,
                        )?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AttributeGroup(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attributeGroup",
                            false,
                        )?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Element(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"element",
                            false,
                        )?;
                        match self.handle_element(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Attribute(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attribute",
                            false,
                        )?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Notation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"notation",
                            false,
                        )?;
                        match self.handle_notation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::SchemaElementTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct IncludeElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        schema_location: Token,
        annotation: Option<super::AnnotationElementType>,
        state__: Box<IncludeElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum IncludeElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl IncludeElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut schema_location: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"schemaLocation")
                ) {
                    helper.read_attrib(&mut schema_location, b"schemaLocation", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                schema_location: schema_location
                    .ok_or_else(|| ErrorKind::MissingAttribute("schemaLocation".into()))?,
                annotation: None,
                state__: Box::new(IncludeElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: IncludeElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use IncludeElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<IncludeElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use IncludeElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::IncludeElementType> for IncludeElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::IncludeElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::IncludeElementType> {
            use IncludeElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::IncludeElementType, Error> {
            let state = replace(
                &mut *self.state__,
                IncludeElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::IncludeElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                schema_location: self.schema_location,
                annotation: self.annotation,
            })
        }
    }
    #[derive(Debug)]
    pub struct ImportElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        namespace: Option<Token>,
        schema_location: Option<Token>,
        annotation: Option<super::AnnotationElementType>,
        state__: Box<ImportElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ImportElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ImportElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut namespace: Option<Token> = None;
            let mut schema_location: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"namespace")
                ) {
                    helper.read_attrib(&mut namespace, b"namespace", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"schemaLocation")
                ) {
                    helper.read_attrib(&mut schema_location, b"schemaLocation", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                namespace: namespace,
                schema_location: schema_location,
                annotation: None,
                state__: Box::new(ImportElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ImportElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use ImportElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<ImportElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ImportElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ImportElementType> for ImportElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ImportElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ImportElementType> {
            use ImportElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ImportElementType, Error> {
            let state = replace(
                &mut *self.state__,
                ImportElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ImportElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                namespace: self.namespace,
                schema_location: self.schema_location,
                annotation: self.annotation,
            })
        }
    }
    #[derive(Debug)]
    pub struct RedefineElementTypeDeserializer {
        any_attribute: AnyAttributes,
        schema_location: Token,
        id: Option<Token>,
        content: Vec<super::RedefineElementTypeContent>,
        state__: Box<RedefineElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum RedefineElementTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::RedefineElementTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl RedefineElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut schema_location: Option<Token> = None;
            let mut id: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"schemaLocation")
                ) {
                    helper.read_attrib(&mut schema_location, b"schemaLocation", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                schema_location: schema_location
                    .ok_or_else(|| ErrorKind::MissingAttribute("schemaLocation".into()))?,
                id: id,
                content: Vec::new(),
                state__: Box::new(RedefineElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: RedefineElementTypeDeserializerState,
        ) -> Result<(), Error> {
            if let RedefineElementTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::RedefineElementTypeContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::RedefineElementTypeContent>,
            fallback: &mut Option<RedefineElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RedefineElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RedefineElementType> for RedefineElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RedefineElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RedefineElementType> {
            use RedefineElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output = <super::RedefineElementTypeContent as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::RedefineElementType, Error> {
            let state = replace(
                &mut *self.state__,
                RedefineElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::RedefineElementType {
                any_attribute: self.any_attribute,
                schema_location: self.schema_location,
                id: self.id,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct RedefineElementTypeContentDeserializer {
        state__: Box<RedefineElementTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum RedefineElementTypeContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        SimpleType(
            Option<super::SimpleBaseTypeDyn>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        ComplexType(
            Option<super::ComplexBaseTypeDyn>,
            Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        Group(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        AttributeGroup(
            Option<super::AttributeGroupDyn>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
        ),
        Done__(super::RedefineElementTypeContent),
        Unknown__,
    }
    impl RedefineElementTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"simpleType")
                ) {
                    let output =
                        <super::SimpleBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_simple_type(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"complexType")
                ) {
                    let output =
                        <super::ComplexBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_complex_type(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"group")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attributeGroup")
                ) {
                    let output =
                        <super::AttributeGroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute_group(helper, Default::default(), None, output);
                }
            }
            *self.state__ = RedefineElementTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: RedefineElementTypeContentDeserializerState,
        ) -> Result<super::RedefineElementTypeContent, Error> {
            use RedefineElementTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::RedefineElementTypeContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::SimpleType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_simple_type(&mut values, value)?;
                    }
                    Ok(super::RedefineElementTypeContent::SimpleType(
                        helper.finish_element("simpleType", values)?,
                    ))
                }
                S::ComplexType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_complex_type(&mut values, value)?;
                    }
                    Ok(super::RedefineElementTypeContent::ComplexType(
                        helper.finish_element("complexType", values)?,
                    ))
                }
                S::Group(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_group(&mut values, value)?;
                    }
                    Ok(super::RedefineElementTypeContent::Group(
                        helper.finish_element("group", values)?,
                    ))
                }
                S::AttributeGroup(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute_group(&mut values, value)?;
                    }
                    Ok(super::RedefineElementTypeContent::AttributeGroup(
                        helper.finish_element("attributeGroup", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_simple_type(
            values: &mut Option<super::SimpleBaseTypeDyn>,
            value: super::SimpleBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"simpleType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_complex_type(
            values: &mut Option<super::ComplexBaseTypeDyn>,
            value: super::ComplexBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"complexType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_group(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"group",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute_group(
            values: &mut Option<super::AttributeGroupDyn>,
            value: super::AttributeGroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attributeGroup",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RedefineElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_simple_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::SimpleBaseTypeDyn>,
            fallback: Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RedefineElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_simple_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_simple_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::SimpleType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::SimpleType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_complex_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ComplexBaseTypeDyn>,
            fallback: Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ComplexBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RedefineElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_complex_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_complex_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::ComplexType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ComplexType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RedefineElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Group(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Group(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeGroupDyn>,
            fallback: Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeGroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RedefineElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AttributeGroup(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AttributeGroup(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RedefineElementTypeContent>
        for RedefineElementTypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RedefineElementTypeContent> {
            let deserializer = Self {
                state__: Box::new(RedefineElementTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        RedefineElementTypeContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RedefineElementTypeContent> {
            use RedefineElementTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::SimpleType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ComplexType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_complex_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Group(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AttributeGroup(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::SimpleType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleType",
                            false,
                        )?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ComplexType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"complexType",
                            false,
                        )?;
                        match self.handle_complex_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Group(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"group",
                            false,
                        )?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AttributeGroup(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attributeGroup",
                            false,
                        )?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::RedefineElementTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct OverrideElementTypeDeserializer {
        any_attribute: AnyAttributes,
        schema_location: Token,
        id: Option<Token>,
        content: Vec<super::OverrideElementTypeContent>,
        state__: Box<OverrideElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum OverrideElementTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::OverrideElementTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl OverrideElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut schema_location: Option<Token> = None;
            let mut id: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"schemaLocation")
                ) {
                    helper.read_attrib(&mut schema_location, b"schemaLocation", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                schema_location: schema_location
                    .ok_or_else(|| ErrorKind::MissingAttribute("schemaLocation".into()))?,
                id: id,
                content: Vec::new(),
                state__: Box::new(OverrideElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: OverrideElementTypeDeserializerState,
        ) -> Result<(), Error> {
            if let OverrideElementTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::OverrideElementTypeContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::OverrideElementTypeContent>,
            fallback: &mut Option<OverrideElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OverrideElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::OverrideElementType> for OverrideElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::OverrideElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::OverrideElementType> {
            use OverrideElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output = <super::OverrideElementTypeContent as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::OverrideElementType, Error> {
            let state = replace(
                &mut *self.state__,
                OverrideElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::OverrideElementType {
                any_attribute: self.any_attribute,
                schema_location: self.schema_location,
                id: self.id,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct OverrideElementTypeContentDeserializer {
        state__: Box<OverrideElementTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum OverrideElementTypeContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        SimpleType(
            Option<super::SimpleBaseTypeDyn>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        ComplexType(
            Option<super::ComplexBaseTypeDyn>,
            Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        Group(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        AttributeGroup(
            Option<super::AttributeGroupDyn>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
        ),
        Element(
            Option<super::ElementDyn>,
            Option<<super::ElementDyn as WithDeserializer>::Deserializer>,
            Option<<super::ElementDyn as WithDeserializer>::Deserializer>,
        ),
        Attribute(
            Option<super::AttributeType>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
        ),
        Notation(
            Option<super::NotationElementType>,
            Option<<super::NotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::NotationElementType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::OverrideElementTypeContent),
        Unknown__,
    }
    impl OverrideElementTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"simpleType")
                ) {
                    let output =
                        <super::SimpleBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_simple_type(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"complexType")
                ) {
                    let output =
                        <super::ComplexBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_complex_type(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"group")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attributeGroup")
                ) {
                    let output =
                        <super::AttributeGroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"element")
                ) {
                    let output = <super::ElementDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_element(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attribute")
                ) {
                    let output = <super::AttributeType as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"notation")
                ) {
                    let output =
                        <super::NotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_notation(helper, Default::default(), None, output);
                }
            }
            *self.state__ = OverrideElementTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: OverrideElementTypeContentDeserializerState,
        ) -> Result<super::OverrideElementTypeContent, Error> {
            use OverrideElementTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::OverrideElementTypeContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::SimpleType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_simple_type(&mut values, value)?;
                    }
                    Ok(super::OverrideElementTypeContent::SimpleType(
                        helper.finish_element("simpleType", values)?,
                    ))
                }
                S::ComplexType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_complex_type(&mut values, value)?;
                    }
                    Ok(super::OverrideElementTypeContent::ComplexType(
                        helper.finish_element("complexType", values)?,
                    ))
                }
                S::Group(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_group(&mut values, value)?;
                    }
                    Ok(super::OverrideElementTypeContent::Group(
                        helper.finish_element("group", values)?,
                    ))
                }
                S::AttributeGroup(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute_group(&mut values, value)?;
                    }
                    Ok(super::OverrideElementTypeContent::AttributeGroup(
                        helper.finish_element("attributeGroup", values)?,
                    ))
                }
                S::Element(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_element(&mut values, value)?;
                    }
                    Ok(super::OverrideElementTypeContent::Element(
                        helper.finish_element("element", values)?,
                    ))
                }
                S::Attribute(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute(&mut values, value)?;
                    }
                    Ok(super::OverrideElementTypeContent::Attribute(
                        helper.finish_element("attribute", values)?,
                    ))
                }
                S::Notation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_notation(&mut values, value)?;
                    }
                    Ok(super::OverrideElementTypeContent::Notation(
                        helper.finish_element("notation", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_simple_type(
            values: &mut Option<super::SimpleBaseTypeDyn>,
            value: super::SimpleBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"simpleType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_complex_type(
            values: &mut Option<super::ComplexBaseTypeDyn>,
            value: super::ComplexBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"complexType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_group(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"group",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute_group(
            values: &mut Option<super::AttributeGroupDyn>,
            value: super::AttributeGroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attributeGroup",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_element(
            values: &mut Option<super::ElementDyn>,
            value: super::ElementDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"element",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute(
            values: &mut Option<super::AttributeType>,
            value: super::AttributeType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attribute",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_notation(
            values: &mut Option<super::NotationElementType>,
            value: super::NotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"notation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OverrideElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_simple_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::SimpleBaseTypeDyn>,
            fallback: Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OverrideElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_simple_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_simple_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::SimpleType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::SimpleType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_complex_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ComplexBaseTypeDyn>,
            fallback: Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ComplexBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OverrideElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_complex_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_complex_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::ComplexType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ComplexType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OverrideElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Group(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Group(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeGroupDyn>,
            fallback: Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeGroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OverrideElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AttributeGroup(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AttributeGroup(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_element<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ElementDyn>,
            fallback: Option<<super::ElementDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ElementDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OverrideElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_element(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_element(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Element(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Element(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeType>,
            fallback: Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OverrideElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Attribute(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Attribute(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_notation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::NotationElementType>,
            fallback: Option<<super::NotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::NotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OverrideElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_notation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_notation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Notation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Notation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::OverrideElementTypeContent>
        for OverrideElementTypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::OverrideElementTypeContent> {
            let deserializer = Self {
                state__: Box::new(OverrideElementTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        OverrideElementTypeContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::OverrideElementTypeContent> {
            use OverrideElementTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::SimpleType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ComplexType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_complex_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Group(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AttributeGroup(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Element(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_element(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Attribute(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Notation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_notation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::SimpleType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleType",
                            false,
                        )?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ComplexType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"complexType",
                            false,
                        )?;
                        match self.handle_complex_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Group(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"group",
                            false,
                        )?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AttributeGroup(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attributeGroup",
                            false,
                        )?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Element(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"element",
                            false,
                        )?;
                        match self.handle_element(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Attribute(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attribute",
                            false,
                        )?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Notation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"notation",
                            false,
                        )?;
                        match self.handle_notation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::OverrideElementTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct AnnotationElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        content: Vec<super::AnnotationElementTypeContent>,
        state__: Box<AnnotationElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum AnnotationElementTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::AnnotationElementTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl AnnotationElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                content: Vec::new(),
                state__: Box::new(AnnotationElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AnnotationElementTypeDeserializerState,
        ) -> Result<(), Error> {
            if let AnnotationElementTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(
            &mut self,
            value: super::AnnotationElementTypeContent,
        ) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementTypeContent>,
            fallback: &mut Option<AnnotationElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AnnotationElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AnnotationElementType> for AnnotationElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AnnotationElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AnnotationElementType> {
            use AnnotationElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::AnnotationElementTypeContent as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::AnnotationElementType, Error> {
            let state = replace(
                &mut *self.state__,
                AnnotationElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::AnnotationElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct AnnotationElementTypeContentDeserializer {
        state__: Box<AnnotationElementTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum AnnotationElementTypeContentDeserializerState {
        Init__,
        Appinfo(
            Option<super::AppinfoElementType>,
            Option<<super::AppinfoElementType as WithDeserializer>::Deserializer>,
            Option<<super::AppinfoElementType as WithDeserializer>::Deserializer>,
        ),
        Documentation(
            Option<super::DocumentationElementType>,
            Option<<super::DocumentationElementType as WithDeserializer>::Deserializer>,
            Option<<super::DocumentationElementType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::AnnotationElementTypeContent),
        Unknown__,
    }
    impl AnnotationElementTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"appinfo")
                ) {
                    let output =
                        <super::AppinfoElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_appinfo(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"documentation")
                ) {
                    let output =
                        <super::DocumentationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_documentation(helper, Default::default(), None, output);
                }
            }
            *self.state__ = AnnotationElementTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: AnnotationElementTypeContentDeserializerState,
        ) -> Result<super::AnnotationElementTypeContent, Error> {
            use AnnotationElementTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Appinfo(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_appinfo(&mut values, value)?;
                    }
                    Ok(super::AnnotationElementTypeContent::Appinfo(
                        helper.finish_element("appinfo", values)?,
                    ))
                }
                S::Documentation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_documentation(&mut values, value)?;
                    }
                    Ok(super::AnnotationElementTypeContent::Documentation(
                        helper.finish_element("documentation", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_appinfo(
            values: &mut Option<super::AppinfoElementType>,
            value: super::AppinfoElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"appinfo",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_documentation(
            values: &mut Option<super::DocumentationElementType>,
            value: super::DocumentationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"documentation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_appinfo<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AppinfoElementType>,
            fallback: Option<<super::AppinfoElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AppinfoElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AnnotationElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_appinfo(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_appinfo(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Appinfo(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Appinfo(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_documentation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::DocumentationElementType>,
            fallback: Option<<super::DocumentationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::DocumentationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AnnotationElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_documentation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_documentation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Documentation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Documentation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AnnotationElementTypeContent>
        for AnnotationElementTypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AnnotationElementTypeContent> {
            let deserializer = Self {
                state__: Box::new(AnnotationElementTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        AnnotationElementTypeContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AnnotationElementTypeContent> {
            use AnnotationElementTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Appinfo(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_appinfo(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Documentation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_documentation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Appinfo(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"appinfo",
                            false,
                        )?;
                        match self.handle_appinfo(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Documentation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"documentation",
                            false,
                        )?;
                        match self.handle_documentation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::AnnotationElementTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct DefaultOpenContentElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        applies_to_empty: bool,
        mode: super::DefaultOpenContentModeType,
        annotation: Option<super::AnnotationElementType>,
        any: Option<super::WildcardType>,
        state__: Box<DefaultOpenContentElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum DefaultOpenContentElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Any(Option<<super::WildcardType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl DefaultOpenContentElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut applies_to_empty: Option<bool> = None;
            let mut mode: Option<super::DefaultOpenContentModeType> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"appliesToEmpty")
                ) {
                    helper.read_attrib(&mut applies_to_empty, b"appliesToEmpty", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"mode")
                ) {
                    helper.read_attrib(&mut mode, b"mode", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                applies_to_empty: applies_to_empty
                    .unwrap_or_else(super::DefaultOpenContentElementType::default_applies_to_empty),
                mode: mode.unwrap_or_else(super::DefaultOpenContentElementType::default_mode),
                annotation: None,
                any: None,
                state__: Box::new(DefaultOpenContentElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: DefaultOpenContentElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use DefaultOpenContentElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                S::Any(Some(deserializer)) => self.store_any(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn store_any(&mut self, value: super::WildcardType) -> Result<(), Error> {
            if self.any.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"any")))?;
            }
            self.any = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<DefaultOpenContentElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DefaultOpenContentElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Any(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Any(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Any(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_any<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::WildcardType>,
            fallback: &mut Option<DefaultOpenContentElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DefaultOpenContentElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Any(None));
                if matches!(&fallback, Some(S::Init__)) {
                    return Ok(ElementHandlerOutput::break_(event, allow_any));
                } else {
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                }
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_any(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Any(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::DefaultOpenContentElementType>
        for DefaultOpenContentElementTypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DefaultOpenContentElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DefaultOpenContentElementType> {
            use DefaultOpenContentElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Any(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Any(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"any",
                            false,
                        )?;
                        match self.handle_any(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::DefaultOpenContentElementType, Error> {
            let state = replace(
                &mut *self.state__,
                DefaultOpenContentElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::DefaultOpenContentElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                applies_to_empty: self.applies_to_empty,
                mode: self.mode,
                annotation: self.annotation,
                any: helper.finish_element("any", self.any)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SimpleBaseTypeDynDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        final_: Option<super::SimpleDerivationSetType>,
        name: Option<Token>,
        content: Vec<super::SimpleBaseTypeDynContent>,
        state__: Box<SimpleBaseTypeDynDeserializerState>,
    }
    #[derive(Debug)]
    enum SimpleBaseTypeDynDeserializerState {
        Init__,
        Next__,
        Content__(<super::SimpleBaseTypeDynContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl SimpleBaseTypeDynDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut final_: Option<super::SimpleDerivationSetType> = None;
            let mut name: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"final")
                ) {
                    helper.read_attrib(&mut final_, b"final", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                final_: final_,
                name: name,
                content: Vec::new(),
                state__: Box::new(SimpleBaseTypeDynDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SimpleBaseTypeDynDeserializerState,
        ) -> Result<(), Error> {
            if let SimpleBaseTypeDynDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::SimpleBaseTypeDynContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDynContent>,
            fallback: &mut Option<SimpleBaseTypeDynDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SimpleBaseTypeDynDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    if self.content.len() < 1usize {
                        *fallback = Some(S::Content__(deserializer));
                        *self.state__ = S::Next__;
                        Ok(ElementHandlerOutput::from_event(event, allow_any))
                    } else {
                        *self.state__ = S::Content__(deserializer);
                        Ok(ElementHandlerOutput::from_event_end(event, allow_any))
                    }
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SimpleBaseTypeDyn> for SimpleBaseTypeDynDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleBaseTypeDyn> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleBaseTypeDyn> {
            use SimpleBaseTypeDynDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output = <super::SimpleBaseTypeDynContent as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::SimpleBaseTypeDyn, Error> {
            let state = replace(
                &mut *self.state__,
                SimpleBaseTypeDynDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SimpleBaseTypeDyn {
                any_attribute: self.any_attribute,
                id: self.id,
                final_: self.final_,
                name: self.name,
                content: helper.finish_vec(1usize, Some(2usize), self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SimpleBaseTypeDynContentDeserializer {
        state__: Box<SimpleBaseTypeDynContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum SimpleBaseTypeDynContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        Restriction(
            Option<super::RestrictionElementType>,
            Option<<super::RestrictionElementType as WithDeserializer>::Deserializer>,
            Option<<super::RestrictionElementType as WithDeserializer>::Deserializer>,
        ),
        List(
            Option<super::ListElementType>,
            Option<<super::ListElementType as WithDeserializer>::Deserializer>,
            Option<<super::ListElementType as WithDeserializer>::Deserializer>,
        ),
        Union(
            Option<super::UnionElementType>,
            Option<<super::UnionElementType as WithDeserializer>::Deserializer>,
            Option<<super::UnionElementType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::SimpleBaseTypeDynContent),
        Unknown__,
    }
    impl SimpleBaseTypeDynContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"restriction")
                ) {
                    let output =
                        <super::RestrictionElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_restriction(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"list")
                ) {
                    let output = <super::ListElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_list(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"union")
                ) {
                    let output =
                        <super::UnionElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_union_(helper, Default::default(), None, output);
                }
            }
            *self.state__ = SimpleBaseTypeDynContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: SimpleBaseTypeDynContentDeserializerState,
        ) -> Result<super::SimpleBaseTypeDynContent, Error> {
            use SimpleBaseTypeDynContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::SimpleBaseTypeDynContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::Restriction(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_restriction(&mut values, value)?;
                    }
                    Ok(super::SimpleBaseTypeDynContent::Restriction(
                        helper.finish_element("restriction", values)?,
                    ))
                }
                S::List(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_list(&mut values, value)?;
                    }
                    Ok(super::SimpleBaseTypeDynContent::List(
                        helper.finish_element("list", values)?,
                    ))
                }
                S::Union(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_union_(&mut values, value)?;
                    }
                    Ok(super::SimpleBaseTypeDynContent::Union(
                        helper.finish_element("union", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_restriction(
            values: &mut Option<super::RestrictionElementType>,
            value: super::RestrictionElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"restriction",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_list(
            values: &mut Option<super::ListElementType>,
            value: super::ListElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"list")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_union_(
            values: &mut Option<super::UnionElementType>,
            value: super::UnionElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"union",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SimpleBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_restriction<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::RestrictionElementType>,
            fallback: Option<<super::RestrictionElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::RestrictionElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SimpleBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_restriction(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_restriction(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Restriction(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Restriction(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_list<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ListElementType>,
            fallback: Option<<super::ListElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ListElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SimpleBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_list(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_list(&mut values, data)?;
                    let data = Self::finish_state(helper, S::List(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::List(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_union_<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::UnionElementType>,
            fallback: Option<<super::UnionElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::UnionElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SimpleBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_union_(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_union_(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Union(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Union(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SimpleBaseTypeDynContent>
        for SimpleBaseTypeDynContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleBaseTypeDynContent> {
            let deserializer = Self {
                state__: Box::new(SimpleBaseTypeDynContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        SimpleBaseTypeDynContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleBaseTypeDynContent> {
            use SimpleBaseTypeDynContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Restriction(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_restriction(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::List(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_list(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Union(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_union_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Restriction(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"restriction",
                            false,
                        )?;
                        match self.handle_restriction(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::List(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"list",
                            false,
                        )?;
                        match self.handle_list(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Union(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"union",
                            false,
                        )?;
                        match self.handle_union_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::SimpleBaseTypeDynContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ComplexBaseTypeDynDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        name: Option<Token>,
        mixed: Option<bool>,
        abstract_: bool,
        final_: Option<super::DerivationSetType>,
        block: Option<super::DerivationSetType>,
        default_attributes_apply: bool,
        content: Vec<super::ComplexBaseTypeDynContent>,
        state__: Box<ComplexBaseTypeDynDeserializerState>,
    }
    #[derive(Debug)]
    enum ComplexBaseTypeDynDeserializerState {
        Init__,
        Next__,
        Content__(<super::ComplexBaseTypeDynContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl ComplexBaseTypeDynDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut name: Option<Token> = None;
            let mut mixed: Option<bool> = None;
            let mut abstract_: Option<bool> = None;
            let mut final_: Option<super::DerivationSetType> = None;
            let mut block: Option<super::DerivationSetType> = None;
            let mut default_attributes_apply: Option<bool> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"mixed")
                ) {
                    helper.read_attrib(&mut mixed, b"mixed", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"abstract")
                ) {
                    helper.read_attrib(&mut abstract_, b"abstract", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"final")
                ) {
                    helper.read_attrib(&mut final_, b"final", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"block")
                ) {
                    helper.read_attrib(&mut block, b"block", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"defaultAttributesApply")
                ) {
                    helper.read_attrib(
                        &mut default_attributes_apply,
                        b"defaultAttributesApply",
                        &attrib.value,
                    )?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                name: name,
                mixed: mixed,
                abstract_: abstract_.unwrap_or_else(super::ComplexBaseTypeDyn::default_abstract_),
                final_: final_,
                block: block,
                default_attributes_apply: default_attributes_apply
                    .unwrap_or_else(super::ComplexBaseTypeDyn::default_default_attributes_apply),
                content: Vec::new(),
                state__: Box::new(ComplexBaseTypeDynDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ComplexBaseTypeDynDeserializerState,
        ) -> Result<(), Error> {
            if let ComplexBaseTypeDynDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::ComplexBaseTypeDynContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ComplexBaseTypeDynContent>,
            fallback: &mut Option<ComplexBaseTypeDynDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ComplexBaseTypeDyn> for ComplexBaseTypeDynDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ComplexBaseTypeDyn> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ComplexBaseTypeDyn> {
            use ComplexBaseTypeDynDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output = <super::ComplexBaseTypeDynContent as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ComplexBaseTypeDyn, Error> {
            let state = replace(
                &mut *self.state__,
                ComplexBaseTypeDynDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ComplexBaseTypeDyn {
                any_attribute: self.any_attribute,
                id: self.id,
                name: self.name,
                mixed: self.mixed,
                abstract_: self.abstract_,
                final_: self.final_,
                block: self.block,
                default_attributes_apply: self.default_attributes_apply,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ComplexBaseTypeDynContentDeserializer {
        state__: Box<ComplexBaseTypeDynContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ComplexBaseTypeDynContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        SimpleContent(
            Option<super::SimpleContentElementType>,
            Option<<super::SimpleContentElementType as WithDeserializer>::Deserializer>,
            Option<<super::SimpleContentElementType as WithDeserializer>::Deserializer>,
        ),
        ComplexContent(
            Option<super::ComplexContentElementType>,
            Option<<super::ComplexContentElementType as WithDeserializer>::Deserializer>,
            Option<<super::ComplexContentElementType as WithDeserializer>::Deserializer>,
        ),
        OpenContent(
            Option<super::OpenContentElementType>,
            Option<<super::OpenContentElementType as WithDeserializer>::Deserializer>,
            Option<<super::OpenContentElementType as WithDeserializer>::Deserializer>,
        ),
        Group(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        All(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Choice(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Sequence(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Attribute(
            Option<super::AttributeType>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
        ),
        AttributeGroup(
            Option<super::AttributeGroupDyn>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
        ),
        AnyAttribute(
            Option<super::AnyAttributeElementType>,
            Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
        ),
        Assert(
            Option<super::AssertionType>,
            Option<<super::AssertionType as WithDeserializer>::Deserializer>,
            Option<<super::AssertionType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ComplexBaseTypeDynContent),
        Unknown__,
    }
    impl ComplexBaseTypeDynContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"simpleContent")
                ) {
                    let output =
                        <super::SimpleContentElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_simple_content(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"complexContent")
                ) {
                    let output = <super::ComplexContentElementType as WithDeserializer>::init(
                        helper, event,
                    )?;
                    return self.handle_complex_content(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"openContent")
                ) {
                    let output =
                        <super::OpenContentElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_open_content(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"group")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"all")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_all(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"choice")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_choice(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"sequence")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_sequence(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attribute")
                ) {
                    let output = <super::AttributeType as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attributeGroup")
                ) {
                    let output =
                        <super::AttributeGroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"anyAttribute")
                ) {
                    let output =
                        <super::AnyAttributeElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_any_attribute(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"assert")
                ) {
                    let output = <super::AssertionType as WithDeserializer>::init(helper, event)?;
                    return self.handle_assert(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ComplexBaseTypeDynContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ComplexBaseTypeDynContentDeserializerState,
        ) -> Result<super::ComplexBaseTypeDynContent, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::SimpleContent(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_simple_content(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::SimpleContent(
                        helper.finish_element("simpleContent", values)?,
                    ))
                }
                S::ComplexContent(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_complex_content(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::ComplexContent(
                        helper.finish_element("complexContent", values)?,
                    ))
                }
                S::OpenContent(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_open_content(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::OpenContent(
                        helper.finish_element("openContent", values)?,
                    ))
                }
                S::Group(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_group(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::Group(
                        helper.finish_element("group", values)?,
                    ))
                }
                S::All(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_all(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::All(
                        helper.finish_element("all", values)?,
                    ))
                }
                S::Choice(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_choice(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::Choice(
                        helper.finish_element("choice", values)?,
                    ))
                }
                S::Sequence(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_sequence(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::Sequence(
                        helper.finish_element("sequence", values)?,
                    ))
                }
                S::Attribute(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::Attribute(
                        helper.finish_element("attribute", values)?,
                    ))
                }
                S::AttributeGroup(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute_group(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::AttributeGroup(
                        helper.finish_element("attributeGroup", values)?,
                    ))
                }
                S::AnyAttribute(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_any_attribute(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::AnyAttribute(
                        helper.finish_element("anyAttribute", values)?,
                    ))
                }
                S::Assert(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_assert(&mut values, value)?;
                    }
                    Ok(super::ComplexBaseTypeDynContent::Assert(
                        helper.finish_element("assert", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_simple_content(
            values: &mut Option<super::SimpleContentElementType>,
            value: super::SimpleContentElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"simpleContent",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_complex_content(
            values: &mut Option<super::ComplexContentElementType>,
            value: super::ComplexContentElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"complexContent",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_open_content(
            values: &mut Option<super::OpenContentElementType>,
            value: super::OpenContentElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"openContent",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_group(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"group",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_all(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"all")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_choice(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"choice",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_sequence(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"sequence",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute(
            values: &mut Option<super::AttributeType>,
            value: super::AttributeType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attribute",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute_group(
            values: &mut Option<super::AttributeGroupDyn>,
            value: super::AttributeGroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attributeGroup",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_attribute(
            values: &mut Option<super::AnyAttributeElementType>,
            value: super::AnyAttributeElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"anyAttribute",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_assert(
            values: &mut Option<super::AssertionType>,
            value: super::AssertionType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"assert",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_simple_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::SimpleContentElementType>,
            fallback: Option<<super::SimpleContentElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::SimpleContentElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_simple_content(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_simple_content(&mut values, data)?;
                    let data = Self::finish_state(helper, S::SimpleContent(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::SimpleContent(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_complex_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ComplexContentElementType>,
            fallback: Option<<super::ComplexContentElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ComplexContentElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_complex_content(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_complex_content(&mut values, data)?;
                    let data = Self::finish_state(helper, S::ComplexContent(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ComplexContent(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_open_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::OpenContentElementType>,
            fallback: Option<<super::OpenContentElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::OpenContentElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_open_content(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_open_content(&mut values, data)?;
                    let data = Self::finish_state(helper, S::OpenContent(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::OpenContent(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Group(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Group(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_all<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_all(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_all(&mut values, data)?;
                    let data = Self::finish_state(helper, S::All(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::All(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_choice<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_choice(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_choice(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Choice(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Choice(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_sequence<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_sequence(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_sequence(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Sequence(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Sequence(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeType>,
            fallback: Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Attribute(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Attribute(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeGroupDyn>,
            fallback: Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeGroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AttributeGroup(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AttributeGroup(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_attribute<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnyAttributeElementType>,
            fallback: Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnyAttributeElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_any_attribute(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_any_attribute(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AnyAttribute(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AnyAttribute(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_assert<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AssertionType>,
            fallback: Option<<super::AssertionType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AssertionType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_assert(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_assert(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Assert(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Assert(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ComplexBaseTypeDynContent>
        for ComplexBaseTypeDynContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ComplexBaseTypeDynContent> {
            let deserializer = Self {
                state__: Box::new(ComplexBaseTypeDynContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        ComplexBaseTypeDynContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ComplexBaseTypeDynContent> {
            use ComplexBaseTypeDynContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::SimpleContent(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ComplexContent(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_complex_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::OpenContent(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_open_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Group(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::All(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_all(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Choice(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_choice(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Sequence(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_sequence(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Attribute(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AttributeGroup(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AnyAttribute(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Assert(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_assert(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::SimpleContent(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleContent",
                            false,
                        )?;
                        match self.handle_simple_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ComplexContent(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"complexContent",
                            false,
                        )?;
                        match self.handle_complex_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::OpenContent(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"openContent",
                            false,
                        )?;
                        match self.handle_open_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Group(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"group",
                            false,
                        )?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::All(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"all",
                            false,
                        )?;
                        match self.handle_all(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Choice(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"choice",
                            false,
                        )?;
                        match self.handle_choice(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Sequence(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"sequence",
                            false,
                        )?;
                        match self.handle_sequence(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Attribute(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attribute",
                            false,
                        )?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AttributeGroup(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attributeGroup",
                            false,
                        )?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AnyAttribute(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"anyAttribute",
                            false,
                        )?;
                        match self.handle_any_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Assert(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"assert",
                            false,
                        )?;
                        match self.handle_assert(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ComplexBaseTypeDynContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct GroupDynDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        name: Option<Token>,
        ref_: Option<Token>,
        min_occurs: usize,
        max_occurs: super::AllNniType,
        content: Vec<super::GroupDynContent>,
        state__: Box<GroupDynDeserializerState>,
    }
    #[derive(Debug)]
    enum GroupDynDeserializerState {
        Init__,
        Next__,
        Content__(<super::GroupDynContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl GroupDynDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut name: Option<Token> = None;
            let mut ref_: Option<Token> = None;
            let mut min_occurs: Option<usize> = None;
            let mut max_occurs: Option<super::AllNniType> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"ref")
                ) {
                    helper.read_attrib(&mut ref_, b"ref", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"minOccurs")
                ) {
                    helper.read_attrib(&mut min_occurs, b"minOccurs", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"maxOccurs")
                ) {
                    helper.read_attrib(&mut max_occurs, b"maxOccurs", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                name: name,
                ref_: ref_,
                min_occurs: min_occurs.unwrap_or_else(super::GroupDyn::default_min_occurs),
                max_occurs: max_occurs.unwrap_or_else(super::GroupDyn::default_max_occurs),
                content: Vec::new(),
                state__: Box::new(GroupDynDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: GroupDynDeserializerState,
        ) -> Result<(), Error> {
            if let GroupDynDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::GroupDynContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::GroupDynContent>,
            fallback: &mut Option<GroupDynDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupDynDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::GroupDyn> for GroupDynDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupDyn> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupDyn> {
            use GroupDynDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::GroupDynContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::GroupDyn, Error> {
            let state = replace(&mut *self.state__, GroupDynDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::GroupDyn {
                any_attribute: self.any_attribute,
                id: self.id,
                name: self.name,
                ref_: self.ref_,
                min_occurs: self.min_occurs,
                max_occurs: self.max_occurs,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct GroupDynContentDeserializer {
        state__: Box<GroupDynContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum GroupDynContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        Element(
            Option<super::ElementDyn>,
            Option<<super::ElementDyn as WithDeserializer>::Deserializer>,
            Option<<super::ElementDyn as WithDeserializer>::Deserializer>,
        ),
        Group(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        All(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Choice(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Sequence(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Any(
            Option<super::AnyElementType>,
            Option<<super::AnyElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnyElementType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::GroupDynContent),
        Unknown__,
    }
    impl GroupDynContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"element")
                ) {
                    let output = <super::ElementDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_element(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"group")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"all")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_all(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"choice")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_choice(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"sequence")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_sequence(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"any")
                ) {
                    let output = <super::AnyElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_any(helper, Default::default(), None, output);
                }
            }
            *self.state__ = GroupDynContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: GroupDynContentDeserializerState,
        ) -> Result<super::GroupDynContent, Error> {
            use GroupDynContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::GroupDynContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::Element(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_element(&mut values, value)?;
                    }
                    Ok(super::GroupDynContent::Element(
                        helper.finish_element("element", values)?,
                    ))
                }
                S::Group(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_group(&mut values, value)?;
                    }
                    Ok(super::GroupDynContent::Group(
                        helper.finish_element("group", values)?,
                    ))
                }
                S::All(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_all(&mut values, value)?;
                    }
                    Ok(super::GroupDynContent::All(
                        helper.finish_element("all", values)?,
                    ))
                }
                S::Choice(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_choice(&mut values, value)?;
                    }
                    Ok(super::GroupDynContent::Choice(
                        helper.finish_element("choice", values)?,
                    ))
                }
                S::Sequence(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_sequence(&mut values, value)?;
                    }
                    Ok(super::GroupDynContent::Sequence(
                        helper.finish_element("sequence", values)?,
                    ))
                }
                S::Any(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_any(&mut values, value)?;
                    }
                    Ok(super::GroupDynContent::Any(
                        helper.finish_element("any", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_element(
            values: &mut Option<super::ElementDyn>,
            value: super::ElementDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"element",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_group(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"group",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_all(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"all")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_choice(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"choice",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_sequence(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"sequence",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any(
            values: &mut Option<super::AnyElementType>,
            value: super::AnyElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"any")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_element<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ElementDyn>,
            fallback: Option<<super::ElementDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ElementDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_element(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_element(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Element(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Element(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Group(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Group(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_all<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_all(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_all(&mut values, data)?;
                    let data = Self::finish_state(helper, S::All(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::All(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_choice<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_choice(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_choice(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Choice(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Choice(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_sequence<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_sequence(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_sequence(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Sequence(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Sequence(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnyElementType>,
            fallback: Option<<super::AnyElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnyElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_any(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_any(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Any(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::GroupDynContent> for GroupDynContentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupDynContent> {
            let deserializer = Self {
                state__: Box::new(GroupDynContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, GroupDynContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupDynContent> {
            use GroupDynContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Element(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_element(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Group(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::All(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_all(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Choice(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_choice(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Sequence(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_sequence(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Element(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"element",
                            false,
                        )?;
                        match self.handle_element(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Group(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"group",
                            false,
                        )?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::All(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"all",
                            false,
                        )?;
                        match self.handle_all(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Choice(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"choice",
                            false,
                        )?;
                        match self.handle_choice(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Sequence(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"sequence",
                            false,
                        )?;
                        match self.handle_sequence(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"any",
                            false,
                        )?;
                        match self.handle_any(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::GroupDynContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct AttributeGroupDynDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        name: Option<Token>,
        ref_: Option<Token>,
        content: Vec<super::AttributeGroupDynContent>,
        state__: Box<AttributeGroupDynDeserializerState>,
    }
    #[derive(Debug)]
    enum AttributeGroupDynDeserializerState {
        Init__,
        Next__,
        Content__(<super::AttributeGroupDynContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl AttributeGroupDynDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut name: Option<Token> = None;
            let mut ref_: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"ref")
                ) {
                    helper.read_attrib(&mut ref_, b"ref", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                name: name,
                ref_: ref_,
                content: Vec::new(),
                state__: Box::new(AttributeGroupDynDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AttributeGroupDynDeserializerState,
        ) -> Result<(), Error> {
            if let AttributeGroupDynDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::AttributeGroupDynContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AttributeGroupDynContent>,
            fallback: &mut Option<AttributeGroupDynDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AttributeGroupDynDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AttributeGroupDyn> for AttributeGroupDynDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AttributeGroupDyn> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AttributeGroupDyn> {
            use AttributeGroupDynDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output = <super::AttributeGroupDynContent as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::AttributeGroupDyn, Error> {
            let state = replace(
                &mut *self.state__,
                AttributeGroupDynDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::AttributeGroupDyn {
                any_attribute: self.any_attribute,
                id: self.id,
                name: self.name,
                ref_: self.ref_,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct AttributeGroupDynContentDeserializer {
        state__: Box<AttributeGroupDynContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum AttributeGroupDynContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        Attribute(
            Option<super::AttributeType>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
        ),
        AttributeGroup(
            Option<super::AttributeGroupDyn>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
        ),
        AnyAttribute(
            Option<super::AnyAttributeElementType>,
            Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::AttributeGroupDynContent),
        Unknown__,
    }
    impl AttributeGroupDynContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attribute")
                ) {
                    let output = <super::AttributeType as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attributeGroup")
                ) {
                    let output =
                        <super::AttributeGroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"anyAttribute")
                ) {
                    let output =
                        <super::AnyAttributeElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_any_attribute(helper, Default::default(), None, output);
                }
            }
            *self.state__ = AttributeGroupDynContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: AttributeGroupDynContentDeserializerState,
        ) -> Result<super::AttributeGroupDynContent, Error> {
            use AttributeGroupDynContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::AttributeGroupDynContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::Attribute(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute(&mut values, value)?;
                    }
                    Ok(super::AttributeGroupDynContent::Attribute(
                        helper.finish_element("attribute", values)?,
                    ))
                }
                S::AttributeGroup(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute_group(&mut values, value)?;
                    }
                    Ok(super::AttributeGroupDynContent::AttributeGroup(
                        helper.finish_element("attributeGroup", values)?,
                    ))
                }
                S::AnyAttribute(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_any_attribute(&mut values, value)?;
                    }
                    Ok(super::AttributeGroupDynContent::AnyAttribute(
                        helper.finish_element("anyAttribute", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute(
            values: &mut Option<super::AttributeType>,
            value: super::AttributeType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attribute",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute_group(
            values: &mut Option<super::AttributeGroupDyn>,
            value: super::AttributeGroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attributeGroup",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_attribute(
            values: &mut Option<super::AnyAttributeElementType>,
            value: super::AnyAttributeElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"anyAttribute",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AttributeGroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeType>,
            fallback: Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AttributeGroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Attribute(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Attribute(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeGroupDyn>,
            fallback: Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeGroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AttributeGroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AttributeGroup(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AttributeGroup(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_attribute<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnyAttributeElementType>,
            fallback: Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnyAttributeElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AttributeGroupDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_any_attribute(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_any_attribute(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AnyAttribute(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AnyAttribute(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AttributeGroupDynContent>
        for AttributeGroupDynContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AttributeGroupDynContent> {
            let deserializer = Self {
                state__: Box::new(AttributeGroupDynContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        AttributeGroupDynContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AttributeGroupDynContent> {
            use AttributeGroupDynContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Attribute(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AttributeGroup(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AnyAttribute(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Attribute(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attribute",
                            false,
                        )?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AttributeGroup(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attributeGroup",
                            false,
                        )?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AnyAttribute(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"anyAttribute",
                            false,
                        )?;
                        match self.handle_any_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::AttributeGroupDynContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ElementDynDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        name: Option<Token>,
        ref_: Option<Token>,
        type_: Option<Token>,
        substitution_group: Option<super::EntitiesType>,
        min_occurs: usize,
        max_occurs: super::AllNniType,
        default: Option<String>,
        fixed: Option<String>,
        nillable: Option<bool>,
        abstract_: bool,
        final_: Option<super::DerivationSetType>,
        block: Option<super::BlockSetType>,
        form: Option<super::FormChoiceType>,
        target_namespace: Option<Token>,
        content: Vec<super::ElementDynContent>,
        state__: Box<ElementDynDeserializerState>,
    }
    #[derive(Debug)]
    enum ElementDynDeserializerState {
        Init__,
        Next__,
        Content__(<super::ElementDynContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl ElementDynDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut name: Option<Token> = None;
            let mut ref_: Option<Token> = None;
            let mut type_: Option<Token> = None;
            let mut substitution_group: Option<super::EntitiesType> = None;
            let mut min_occurs: Option<usize> = None;
            let mut max_occurs: Option<super::AllNniType> = None;
            let mut default: Option<String> = None;
            let mut fixed: Option<String> = None;
            let mut nillable: Option<bool> = None;
            let mut abstract_: Option<bool> = None;
            let mut final_: Option<super::DerivationSetType> = None;
            let mut block: Option<super::BlockSetType> = None;
            let mut form: Option<super::FormChoiceType> = None;
            let mut target_namespace: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"ref")
                ) {
                    helper.read_attrib(&mut ref_, b"ref", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"type")
                ) {
                    helper.read_attrib(&mut type_, b"type", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"substitutionGroup")
                ) {
                    helper.read_attrib(
                        &mut substitution_group,
                        b"substitutionGroup",
                        &attrib.value,
                    )?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"minOccurs")
                ) {
                    helper.read_attrib(&mut min_occurs, b"minOccurs", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"maxOccurs")
                ) {
                    helper.read_attrib(&mut max_occurs, b"maxOccurs", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"default")
                ) {
                    helper.read_attrib(&mut default, b"default", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"fixed")
                ) {
                    helper.read_attrib(&mut fixed, b"fixed", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"nillable")
                ) {
                    helper.read_attrib(&mut nillable, b"nillable", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"abstract")
                ) {
                    helper.read_attrib(&mut abstract_, b"abstract", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"final")
                ) {
                    helper.read_attrib(&mut final_, b"final", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"block")
                ) {
                    helper.read_attrib(&mut block, b"block", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"form")
                ) {
                    helper.read_attrib(&mut form, b"form", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"targetNamespace")
                ) {
                    helper.read_attrib(&mut target_namespace, b"targetNamespace", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                name: name,
                ref_: ref_,
                type_: type_,
                substitution_group: substitution_group,
                min_occurs: min_occurs.unwrap_or_else(super::ElementDyn::default_min_occurs),
                max_occurs: max_occurs.unwrap_or_else(super::ElementDyn::default_max_occurs),
                default: default,
                fixed: fixed,
                nillable: nillable,
                abstract_: abstract_.unwrap_or_else(super::ElementDyn::default_abstract_),
                final_: final_,
                block: block,
                form: form,
                target_namespace: target_namespace,
                content: Vec::new(),
                state__: Box::new(ElementDynDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ElementDynDeserializerState,
        ) -> Result<(), Error> {
            if let ElementDynDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::ElementDynContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ElementDynContent>,
            fallback: &mut Option<ElementDynDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ElementDynDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ElementDyn> for ElementDynDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ElementDyn> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ElementDyn> {
            use ElementDynDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::ElementDynContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::ElementDyn, Error> {
            let state = replace(&mut *self.state__, ElementDynDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::ElementDyn {
                any_attribute: self.any_attribute,
                id: self.id,
                name: self.name,
                ref_: self.ref_,
                type_: self.type_,
                substitution_group: self.substitution_group,
                min_occurs: self.min_occurs,
                max_occurs: self.max_occurs,
                default: self.default,
                fixed: self.fixed,
                nillable: self.nillable,
                abstract_: self.abstract_,
                final_: self.final_,
                block: self.block,
                form: self.form,
                target_namespace: self.target_namespace,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ElementDynContentDeserializer {
        state__: Box<ElementDynContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ElementDynContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        SimpleType(
            Option<super::SimpleBaseTypeDyn>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        ComplexType(
            Option<super::ComplexBaseTypeDyn>,
            Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        Alternative(
            Option<super::AltType>,
            Option<<super::AltType as WithDeserializer>::Deserializer>,
            Option<<super::AltType as WithDeserializer>::Deserializer>,
        ),
        Unique(
            Option<super::KeybaseType>,
            Option<<super::KeybaseType as WithDeserializer>::Deserializer>,
            Option<<super::KeybaseType as WithDeserializer>::Deserializer>,
        ),
        Key(
            Option<super::KeybaseType>,
            Option<<super::KeybaseType as WithDeserializer>::Deserializer>,
            Option<<super::KeybaseType as WithDeserializer>::Deserializer>,
        ),
        Keyref(
            Option<super::KeyrefElementType>,
            Option<<super::KeyrefElementType as WithDeserializer>::Deserializer>,
            Option<<super::KeyrefElementType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ElementDynContent),
        Unknown__,
    }
    impl ElementDynContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"simpleType")
                ) {
                    let output =
                        <super::SimpleBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_simple_type(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"complexType")
                ) {
                    let output =
                        <super::ComplexBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_complex_type(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"alternative")
                ) {
                    let output = <super::AltType as WithDeserializer>::init(helper, event)?;
                    return self.handle_alternative(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"unique")
                ) {
                    let output = <super::KeybaseType as WithDeserializer>::init(helper, event)?;
                    return self.handle_unique(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"key")
                ) {
                    let output = <super::KeybaseType as WithDeserializer>::init(helper, event)?;
                    return self.handle_key(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"keyref")
                ) {
                    let output =
                        <super::KeyrefElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_keyref(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ElementDynContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ElementDynContentDeserializerState,
        ) -> Result<super::ElementDynContent, Error> {
            use ElementDynContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::ElementDynContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::SimpleType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_simple_type(&mut values, value)?;
                    }
                    Ok(super::ElementDynContent::SimpleType(
                        helper.finish_element("simpleType", values)?,
                    ))
                }
                S::ComplexType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_complex_type(&mut values, value)?;
                    }
                    Ok(super::ElementDynContent::ComplexType(
                        helper.finish_element("complexType", values)?,
                    ))
                }
                S::Alternative(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_alternative(&mut values, value)?;
                    }
                    Ok(super::ElementDynContent::Alternative(
                        helper.finish_element("alternative", values)?,
                    ))
                }
                S::Unique(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_unique(&mut values, value)?;
                    }
                    Ok(super::ElementDynContent::Unique(
                        helper.finish_element("unique", values)?,
                    ))
                }
                S::Key(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_key(&mut values, value)?;
                    }
                    Ok(super::ElementDynContent::Key(
                        helper.finish_element("key", values)?,
                    ))
                }
                S::Keyref(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_keyref(&mut values, value)?;
                    }
                    Ok(super::ElementDynContent::Keyref(
                        helper.finish_element("keyref", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_simple_type(
            values: &mut Option<super::SimpleBaseTypeDyn>,
            value: super::SimpleBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"simpleType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_complex_type(
            values: &mut Option<super::ComplexBaseTypeDyn>,
            value: super::ComplexBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"complexType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_alternative(
            values: &mut Option<super::AltType>,
            value: super::AltType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"alternative",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_unique(
            values: &mut Option<super::KeybaseType>,
            value: super::KeybaseType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"unique",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_key(
            values: &mut Option<super::KeybaseType>,
            value: super::KeybaseType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"key")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_keyref(
            values: &mut Option<super::KeyrefElementType>,
            value: super::KeyrefElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"keyref",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ElementDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_simple_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::SimpleBaseTypeDyn>,
            fallback: Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ElementDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_simple_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_simple_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::SimpleType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::SimpleType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_complex_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ComplexBaseTypeDyn>,
            fallback: Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ComplexBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ElementDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_complex_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_complex_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::ComplexType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ComplexType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_alternative<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AltType>,
            fallback: Option<<super::AltType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AltType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ElementDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_alternative(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_alternative(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Alternative(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Alternative(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_unique<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::KeybaseType>,
            fallback: Option<<super::KeybaseType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::KeybaseType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ElementDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_unique(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_unique(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Unique(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Unique(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_key<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::KeybaseType>,
            fallback: Option<<super::KeybaseType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::KeybaseType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ElementDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_key(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_key(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Key(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Key(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_keyref<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::KeyrefElementType>,
            fallback: Option<<super::KeyrefElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::KeyrefElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ElementDynContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_keyref(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_keyref(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Keyref(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Keyref(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ElementDynContent> for ElementDynContentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ElementDynContent> {
            let deserializer = Self {
                state__: Box::new(ElementDynContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, ElementDynContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ElementDynContent> {
            use ElementDynContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::SimpleType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ComplexType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_complex_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Alternative(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_alternative(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Unique(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_unique(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Key(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_key(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Keyref(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_keyref(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::SimpleType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleType",
                            false,
                        )?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ComplexType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"complexType",
                            false,
                        )?;
                        match self.handle_complex_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Alternative(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"alternative",
                            false,
                        )?;
                        match self.handle_alternative(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Unique(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"unique",
                            false,
                        )?;
                        match self.handle_unique(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Key(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"key",
                            false,
                        )?;
                        match self.handle_key(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Keyref(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"keyref",
                            false,
                        )?;
                        match self.handle_keyref(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::ElementDynContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct AttributeTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        name: Option<Token>,
        ref_: Option<Token>,
        type_: Option<Token>,
        use_: super::AttributeUseType,
        default: Option<String>,
        fixed: Option<String>,
        form: Option<super::FormChoiceType>,
        target_namespace: Option<Token>,
        inheritable: Option<bool>,
        annotation: Option<super::AnnotationElementType>,
        simple_type: Option<super::SimpleBaseTypeDyn>,
        state__: Box<AttributeTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum AttributeTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        SimpleType(Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl AttributeTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut name: Option<Token> = None;
            let mut ref_: Option<Token> = None;
            let mut type_: Option<Token> = None;
            let mut use_: Option<super::AttributeUseType> = None;
            let mut default: Option<String> = None;
            let mut fixed: Option<String> = None;
            let mut form: Option<super::FormChoiceType> = None;
            let mut target_namespace: Option<Token> = None;
            let mut inheritable: Option<bool> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"ref")
                ) {
                    helper.read_attrib(&mut ref_, b"ref", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"type")
                ) {
                    helper.read_attrib(&mut type_, b"type", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"use")
                ) {
                    helper.read_attrib(&mut use_, b"use", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"default")
                ) {
                    helper.read_attrib(&mut default, b"default", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"fixed")
                ) {
                    helper.read_attrib(&mut fixed, b"fixed", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"form")
                ) {
                    helper.read_attrib(&mut form, b"form", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"targetNamespace")
                ) {
                    helper.read_attrib(&mut target_namespace, b"targetNamespace", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"inheritable")
                ) {
                    helper.read_attrib(&mut inheritable, b"inheritable", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                name: name,
                ref_: ref_,
                type_: type_,
                use_: use_.unwrap_or_else(super::AttributeType::default_use_),
                default: default,
                fixed: fixed,
                form: form,
                target_namespace: target_namespace,
                inheritable: inheritable,
                annotation: None,
                simple_type: None,
                state__: Box::new(AttributeTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AttributeTypeDeserializerState,
        ) -> Result<(), Error> {
            use AttributeTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                S::SimpleType(Some(deserializer)) => {
                    self.store_simple_type(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn store_simple_type(&mut self, value: super::SimpleBaseTypeDyn) -> Result<(), Error> {
            if self.simple_type.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"simpleType",
                )))?;
            }
            self.simple_type = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<AttributeTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AttributeTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::SimpleType(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::SimpleType(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::SimpleType(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_simple_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDyn>,
            fallback: &mut Option<AttributeTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AttributeTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_simple_type(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::SimpleType(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AttributeType> for AttributeTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AttributeType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AttributeType> {
            use AttributeTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::SimpleType(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_type(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::SimpleType(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleType",
                            false,
                        )?;
                        match self.handle_simple_type(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::AttributeType, Error> {
            let state = replace(
                &mut *self.state__,
                AttributeTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::AttributeType {
                any_attribute: self.any_attribute,
                id: self.id,
                name: self.name,
                ref_: self.ref_,
                type_: self.type_,
                use_: self.use_,
                default: self.default,
                fixed: self.fixed,
                form: self.form,
                target_namespace: self.target_namespace,
                inheritable: self.inheritable,
                annotation: self.annotation,
                simple_type: self.simple_type,
            })
        }
    }
    #[derive(Debug)]
    pub struct NotationElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        name: Token,
        public: Option<Token>,
        system: Option<Token>,
        annotation: Option<super::AnnotationElementType>,
        state__: Box<NotationElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum NotationElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl NotationElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut name: Option<Token> = None;
            let mut public: Option<Token> = None;
            let mut system: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"public")
                ) {
                    helper.read_attrib(&mut public, b"public", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"system")
                ) {
                    helper.read_attrib(&mut system, b"system", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                name: name.ok_or_else(|| ErrorKind::MissingAttribute("name".into()))?,
                public: public,
                system: system,
                annotation: None,
                state__: Box::new(NotationElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: NotationElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use NotationElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<NotationElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use NotationElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::NotationElementType> for NotationElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::NotationElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::NotationElementType> {
            use NotationElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::NotationElementType, Error> {
            let state = replace(
                &mut *self.state__,
                NotationElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::NotationElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                name: self.name,
                public: self.public,
                system: self.system,
                annotation: self.annotation,
            })
        }
    }
    #[derive(Debug)]
    pub struct AppinfoElementTypeDeserializer {
        source: Option<Token>,
        any_attribute: AnyAttributes,
        text_before: Option<Text>,
        content: Vec<super::AppinfoElementTypeContent>,
        state__: Box<AppinfoElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum AppinfoElementTypeDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Content(Option<<super::AppinfoElementTypeContent as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl AppinfoElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut source: Option<Token> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"source")
                ) {
                    helper.read_attrib(&mut source, b"source", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                source: source,
                any_attribute: any_attribute,
                text_before: None,
                content: Vec::new(),
                state__: Box::new(AppinfoElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AppinfoElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use AppinfoElementTypeDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Content(Some(deserializer)) => {
                    self.store_content(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_content(&mut self, value: super::AppinfoElementTypeContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<AppinfoElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AppinfoElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Content(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AppinfoElementTypeContent>,
            fallback: &mut Option<AppinfoElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AppinfoElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AppinfoElementType> for AppinfoElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AppinfoElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AppinfoElementType> {
            use AppinfoElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Content(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = <super::AppinfoElementTypeContent as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::AppinfoElementType, Error> {
            let state = replace(
                &mut *self.state__,
                AppinfoElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::AppinfoElementType {
                source: self.source,
                any_attribute: self.any_attribute,
                text_before: self.text_before,
                content: self.content,
            })
        }
    }
    #[derive(Debug)]
    pub struct AppinfoElementTypeContentDeserializer {
        any: Option<Mixed<AnyElement>>,
        state__: Box<AppinfoElementTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    enum AppinfoElementTypeContentDeserializerState {
        Init__,
        Any(Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl AppinfoElementTypeContentDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AppinfoElementTypeContentDeserializerState,
        ) -> Result<(), Error> {
            use AppinfoElementTypeContentDeserializerState as S;
            match state {
                S::Any(Some(deserializer)) => self.store_any(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_any(&mut self, value: Mixed<AnyElement>) -> Result<(), Error> {
            if self.any.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any100",
                )))?;
            }
            self.any = Some(value);
            Ok(())
        }
        fn handle_any<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
            fallback: &mut Option<AppinfoElementTypeContentDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AppinfoElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Any(None));
                if matches!(&fallback, Some(S::Init__)) {
                    return Ok(ElementHandlerOutput::break_(event, allow_any));
                } else {
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                }
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_any(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Any(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AppinfoElementTypeContent>
        for AppinfoElementTypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AppinfoElementTypeContent> {
            let deserializer = Self {
                any: None,
                state__: Box::new(AppinfoElementTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        AppinfoElementTypeContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AppinfoElementTypeContent> {
            use AppinfoElementTypeContentDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let mut is_any_retry = false;
            let mut any_fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, event @ Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Any(None);
                        event
                    }
                    (S::Any(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        if is_any_retry {
                            let output =
                                <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                            match self.handle_any(helper, output, &mut fallback)? {
                                ElementHandlerOutput::Continue { event, allow_any } => {
                                    allow_any_element = allow_any_element || allow_any;
                                    event
                                }
                                ElementHandlerOutput::Break {
                                    event:
                                        DeserializerEvent::Continue(event)
                                        | DeserializerEvent::Break(event),
                                    ..
                                } if any_fallback.is_some() => {
                                    is_any_retry = true;
                                    *self.state__ = any_fallback.take().unwrap_or(S::Init__);
                                    event
                                }
                                ElementHandlerOutput::Break { event, allow_any } => {
                                    break (event, allow_any || allow_any_element)
                                }
                            }
                        } else {
                            any_fallback.get_or_insert(S::Any(None));
                            *self.state__ = S::Done__;
                            event
                        }
                    }
                    (S::Done__, event) => {
                        if let Some(state) = any_fallback.take() {
                            is_any_retry = true;
                            *self.state__ = state;
                            event
                        } else {
                            *self.state__ = S::Done__;
                            break (DeserializerEvent::Continue(event), allow_any_element);
                        }
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::AppinfoElementTypeContent, Error> {
            let state = replace(
                &mut *self.state__,
                AppinfoElementTypeContentDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::AppinfoElementTypeContent {
                any: helper.finish_element("any100", self.any)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct DocumentationElementTypeDeserializer {
        source: Option<Token>,
        lang: Option<super::Lang>,
        any_attribute: AnyAttributes,
        text_before: Option<Text>,
        content: Vec<super::DocumentationElementTypeContent>,
        state__: Box<DocumentationElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum DocumentationElementTypeDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Content(Option<<super::DocumentationElementTypeContent as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl DocumentationElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut source: Option<Token> = None;
            let mut lang: Option<super::Lang> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"source")
                ) {
                    helper.read_attrib(&mut source, b"source", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"lang")
                ) {
                    helper.read_attrib(&mut lang, b"lang", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                source: source,
                lang: lang,
                any_attribute: any_attribute,
                text_before: None,
                content: Vec::new(),
                state__: Box::new(DocumentationElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: DocumentationElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use DocumentationElementTypeDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Content(Some(deserializer)) => {
                    self.store_content(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_content(
            &mut self,
            value: super::DocumentationElementTypeContent,
        ) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<DocumentationElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DocumentationElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Content(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::DocumentationElementTypeContent>,
            fallback: &mut Option<DocumentationElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DocumentationElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::DocumentationElementType>
        for DocumentationElementTypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DocumentationElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DocumentationElementType> {
            use DocumentationElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Content(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            <super::DocumentationElementTypeContent as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::DocumentationElementType, Error> {
            let state = replace(
                &mut *self.state__,
                DocumentationElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::DocumentationElementType {
                source: self.source,
                lang: self.lang,
                any_attribute: self.any_attribute,
                text_before: self.text_before,
                content: self.content,
            })
        }
    }
    #[derive(Debug)]
    pub struct DocumentationElementTypeContentDeserializer {
        any: Option<Mixed<AnyElement>>,
        state__: Box<DocumentationElementTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    enum DocumentationElementTypeContentDeserializerState {
        Init__,
        Any(Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl DocumentationElementTypeContentDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: DocumentationElementTypeContentDeserializerState,
        ) -> Result<(), Error> {
            use DocumentationElementTypeContentDeserializerState as S;
            match state {
                S::Any(Some(deserializer)) => self.store_any(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_any(&mut self, value: Mixed<AnyElement>) -> Result<(), Error> {
            if self.any.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any102",
                )))?;
            }
            self.any = Some(value);
            Ok(())
        }
        fn handle_any<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
            fallback: &mut Option<DocumentationElementTypeContentDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DocumentationElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Any(None));
                if matches!(&fallback, Some(S::Init__)) {
                    return Ok(ElementHandlerOutput::break_(event, allow_any));
                } else {
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                }
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_any(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Any(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::DocumentationElementTypeContent>
        for DocumentationElementTypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DocumentationElementTypeContent> {
            let deserializer = Self {
                any: None,
                state__: Box::new(DocumentationElementTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        DocumentationElementTypeContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DocumentationElementTypeContent> {
            use DocumentationElementTypeContentDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let mut is_any_retry = false;
            let mut any_fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, event @ Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Any(None);
                        event
                    }
                    (S::Any(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        if is_any_retry {
                            let output =
                                <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                            match self.handle_any(helper, output, &mut fallback)? {
                                ElementHandlerOutput::Continue { event, allow_any } => {
                                    allow_any_element = allow_any_element || allow_any;
                                    event
                                }
                                ElementHandlerOutput::Break {
                                    event:
                                        DeserializerEvent::Continue(event)
                                        | DeserializerEvent::Break(event),
                                    ..
                                } if any_fallback.is_some() => {
                                    is_any_retry = true;
                                    *self.state__ = any_fallback.take().unwrap_or(S::Init__);
                                    event
                                }
                                ElementHandlerOutput::Break { event, allow_any } => {
                                    break (event, allow_any || allow_any_element)
                                }
                            }
                        } else {
                            any_fallback.get_or_insert(S::Any(None));
                            *self.state__ = S::Done__;
                            event
                        }
                    }
                    (S::Done__, event) => {
                        if let Some(state) = any_fallback.take() {
                            is_any_retry = true;
                            *self.state__ = state;
                            event
                        } else {
                            *self.state__ = S::Done__;
                            break (DeserializerEvent::Continue(event), allow_any_element);
                        }
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::DocumentationElementTypeContent, Error> {
            let state = replace(
                &mut *self.state__,
                DocumentationElementTypeContentDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::DocumentationElementTypeContent {
                any: helper.finish_element("any102", self.any)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct WildcardTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        namespace: Option<super::NamespaceListType>,
        not_namespace: Option<super::NotNamespaceType>,
        process_contents: super::ProcessContentsType,
        annotation: Option<super::AnnotationElementType>,
        state__: Box<WildcardTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum WildcardTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl WildcardTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut namespace: Option<super::NamespaceListType> = None;
            let mut not_namespace: Option<super::NotNamespaceType> = None;
            let mut process_contents: Option<super::ProcessContentsType> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"namespace")
                ) {
                    helper.read_attrib(&mut namespace, b"namespace", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"notNamespace")
                ) {
                    helper.read_attrib(&mut not_namespace, b"notNamespace", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"processContents")
                ) {
                    helper.read_attrib(&mut process_contents, b"processContents", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                namespace: namespace,
                not_namespace: not_namespace,
                process_contents: process_contents
                    .unwrap_or_else(super::WildcardType::default_process_contents),
                annotation: None,
                state__: Box::new(WildcardTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: WildcardTypeDeserializerState,
        ) -> Result<(), Error> {
            use WildcardTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<WildcardTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use WildcardTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::WildcardType> for WildcardTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::WildcardType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::WildcardType> {
            use WildcardTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::WildcardType, Error> {
            let state = replace(&mut *self.state__, WildcardTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::WildcardType {
                any_attribute: self.any_attribute,
                id: self.id,
                namespace: self.namespace,
                not_namespace: self.not_namespace,
                process_contents: self.process_contents,
                annotation: self.annotation,
            })
        }
    }
    #[derive(Debug)]
    pub struct RestrictionElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        base: Option<Token>,
        content: Vec<super::RestrictionElementTypeContent>,
        state__: Box<RestrictionElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum RestrictionElementTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::RestrictionElementTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl RestrictionElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut base: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"base")
                ) {
                    helper.read_attrib(&mut base, b"base", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                base: base,
                content: Vec::new(),
                state__: Box::new(RestrictionElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: RestrictionElementTypeDeserializerState,
        ) -> Result<(), Error> {
            if let RestrictionElementTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(
            &mut self,
            value: super::RestrictionElementTypeContent,
        ) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::RestrictionElementTypeContent>,
            fallback: &mut Option<RestrictionElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RestrictionElementType> for RestrictionElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RestrictionElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RestrictionElementType> {
            use RestrictionElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::RestrictionElementTypeContent as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::RestrictionElementType, Error> {
            let state = replace(
                &mut *self.state__,
                RestrictionElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::RestrictionElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                base: self.base,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct RestrictionElementTypeContentDeserializer {
        state__: Box<RestrictionElementTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum RestrictionElementTypeContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        SimpleType(
            Option<super::SimpleBaseTypeDyn>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        Facet(
            Option<super::Facet>,
            Option<<super::Facet as WithDeserializer>::Deserializer>,
            Option<<super::Facet as WithDeserializer>::Deserializer>,
        ),
        Any(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Done__(super::RestrictionElementTypeContent),
        Unknown__,
    }
    impl RestrictionElementTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            let mut allow_any_element = false;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"simpleType")
                ) {
                    let output =
                        <super::SimpleBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_simple_type(helper, Default::default(), None, output);
                }
                event = {
                    let output = <super::Facet as WithDeserializer>::init_with_name(
                        helper,
                        event,
                        Some(&super::NS_XS),
                        b"facet",
                    )?;
                    match self.handle_facet(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, allow_any } => {
                            allow_any_element = allow_any_element || allow_any;
                            event
                        }
                        output => {
                            return Ok(output);
                        }
                    }
                };
                if helper.is_any_allowed(
                    &event,
                    &[Wildcard {
                        namespaces: WildcardNamespaces::Not(&[
                            None,
                            Some(b"http://www.w3.org/2001/XMLSchema"),
                        ]),
                        not_names: &[],
                    }],
                ) {
                    event = {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any(helper, Default::default(), None, output)? {
                            ElementHandlerOutput::Continue { event, .. } => event,
                            output => {
                                return Ok(output);
                            }
                        }
                    };
                }
            }
            *self.state__ = RestrictionElementTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(
                event,
                allow_any_element,
            ))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: RestrictionElementTypeContentDeserializerState,
        ) -> Result<super::RestrictionElementTypeContent, Error> {
            use RestrictionElementTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::RestrictionElementTypeContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::SimpleType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_simple_type(&mut values, value)?;
                    }
                    Ok(super::RestrictionElementTypeContent::SimpleType(
                        helper.finish_element("simpleType", values)?,
                    ))
                }
                S::Facet(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_facet(&mut values, value)?;
                    }
                    Ok(super::RestrictionElementTypeContent::Facet(
                        helper.finish_element("facet", values)?,
                    ))
                }
                S::Any(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_any(&mut values, value)?;
                    }
                    Ok(super::RestrictionElementTypeContent::Any(
                        helper.finish_element("any109", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_simple_type(
            values: &mut Option<super::SimpleBaseTypeDyn>,
            value: super::SimpleBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"simpleType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_facet(
            values: &mut Option<super::Facet>,
            value: super::Facet,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"facet",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any109",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_simple_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::SimpleBaseTypeDyn>,
            fallback: Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_simple_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_simple_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::SimpleType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::SimpleType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_facet<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Facet>,
            fallback: Option<<super::Facet as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Facet>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                let fresh = values.is_none() && fallback.is_none();
                *self.state__ = if fresh && matches!(event, DeserializerEvent::Continue(_)) {
                    S::Init__
                } else {
                    S::Facet(values, None, fallback)
                };
                if !fresh {
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                }
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_facet(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_facet(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Facet(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Facet(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_any(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_any(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Any(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RestrictionElementTypeContent>
        for RestrictionElementTypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RestrictionElementTypeContent> {
            let deserializer = Self {
                state__: Box::new(RestrictionElementTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        RestrictionElementTypeContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RestrictionElementTypeContent> {
            use RestrictionElementTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::SimpleType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Facet(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_facet(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::SimpleType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleType",
                            false,
                        )?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Facet(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <super::Facet as WithDeserializer>::init_with_name(
                            helper,
                            event,
                            Some(&super::NS_XS),
                            b"facet",
                        )?;
                        match self.handle_facet(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_any_deserializer::<AnyElement>(
                            event,
                            &Wildcard {
                                namespaces: WildcardNamespaces::Not(&[
                                    None,
                                    Some(b"http://www.w3.org/2001/XMLSchema"),
                                ]),
                                not_names: &[],
                            },
                        )?;
                        match self.handle_any(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::RestrictionElementTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ListElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        item_type: Option<Token>,
        annotation: Option<super::AnnotationElementType>,
        simple_type: Option<super::SimpleBaseTypeDyn>,
        state__: Box<ListElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ListElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        SimpleType(Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ListElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut item_type: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"itemType")
                ) {
                    helper.read_attrib(&mut item_type, b"itemType", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                item_type: item_type,
                annotation: None,
                simple_type: None,
                state__: Box::new(ListElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ListElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use ListElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                S::SimpleType(Some(deserializer)) => {
                    self.store_simple_type(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn store_simple_type(&mut self, value: super::SimpleBaseTypeDyn) -> Result<(), Error> {
            if self.simple_type.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"simpleType",
                )))?;
            }
            self.simple_type = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<ListElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ListElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::SimpleType(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::SimpleType(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::SimpleType(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_simple_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDyn>,
            fallback: &mut Option<ListElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ListElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_simple_type(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::SimpleType(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ListElementType> for ListElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ListElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ListElementType> {
            use ListElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::SimpleType(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_type(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::SimpleType(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleType",
                            false,
                        )?;
                        match self.handle_simple_type(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ListElementType, Error> {
            let state = replace(
                &mut *self.state__,
                ListElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ListElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                item_type: self.item_type,
                annotation: self.annotation,
                simple_type: self.simple_type.map(Box::new),
            })
        }
    }
    #[derive(Debug)]
    pub struct UnionElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        member_types: Option<super::EntitiesType>,
        annotation: Option<super::AnnotationElementType>,
        simple_type: Vec<super::SimpleBaseTypeDyn>,
        state__: Box<UnionElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum UnionElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        SimpleType(Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl UnionElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut member_types: Option<super::EntitiesType> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"memberTypes")
                ) {
                    helper.read_attrib(&mut member_types, b"memberTypes", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                member_types: member_types,
                annotation: None,
                simple_type: Vec::new(),
                state__: Box::new(UnionElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: UnionElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use UnionElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                S::SimpleType(Some(deserializer)) => {
                    self.store_simple_type(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn store_simple_type(&mut self, value: super::SimpleBaseTypeDyn) -> Result<(), Error> {
            self.simple_type.push(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<UnionElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use UnionElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::SimpleType(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::SimpleType(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::SimpleType(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_simple_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDyn>,
            fallback: &mut Option<UnionElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use UnionElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_simple_type(data)?;
                    *self.state__ = S::SimpleType(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::SimpleType(Some(deserializer)));
                    *self.state__ = S::SimpleType(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::UnionElementType> for UnionElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::UnionElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::UnionElementType> {
            use UnionElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::SimpleType(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_type(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::SimpleType(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleType",
                            false,
                        )?;
                        match self.handle_simple_type(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::UnionElementType, Error> {
            let state = replace(
                &mut *self.state__,
                UnionElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::UnionElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                member_types: self.member_types,
                annotation: self.annotation,
                simple_type: self.simple_type,
            })
        }
    }
    #[derive(Debug)]
    pub struct SimpleContentElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        content: Vec<super::SimpleContentElementTypeContent>,
        state__: Box<SimpleContentElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SimpleContentElementTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::SimpleContentElementTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl SimpleContentElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                content: Vec::new(),
                state__: Box::new(SimpleContentElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SimpleContentElementTypeDeserializerState,
        ) -> Result<(), Error> {
            if let SimpleContentElementTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(
            &mut self,
            value: super::SimpleContentElementTypeContent,
        ) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SimpleContentElementTypeContent>,
            fallback: &mut Option<SimpleContentElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SimpleContentElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    if self.content.len() < 1usize {
                        *fallback = Some(S::Content__(deserializer));
                        *self.state__ = S::Next__;
                        Ok(ElementHandlerOutput::from_event(event, allow_any))
                    } else {
                        *self.state__ = S::Content__(deserializer);
                        Ok(ElementHandlerOutput::from_event_end(event, allow_any))
                    }
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SimpleContentElementType>
        for SimpleContentElementTypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleContentElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleContentElementType> {
            use SimpleContentElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::SimpleContentElementTypeContent as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::SimpleContentElementType, Error> {
            let state = replace(
                &mut *self.state__,
                SimpleContentElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SimpleContentElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                content: helper.finish_vec(1usize, Some(2usize), self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SimpleContentElementTypeContentDeserializer {
        state__: Box<SimpleContentElementTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum SimpleContentElementTypeContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        Restriction(
            Option<super::RestrictionType>,
            Option<<super::RestrictionType as WithDeserializer>::Deserializer>,
            Option<<super::RestrictionType as WithDeserializer>::Deserializer>,
        ),
        Extension(
            Option<super::ExtensionType>,
            Option<<super::ExtensionType as WithDeserializer>::Deserializer>,
            Option<<super::ExtensionType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::SimpleContentElementTypeContent),
        Unknown__,
    }
    impl SimpleContentElementTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"restriction")
                ) {
                    let output = <super::RestrictionType as WithDeserializer>::init(helper, event)?;
                    return self.handle_restriction(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"extension")
                ) {
                    let output = <super::ExtensionType as WithDeserializer>::init(helper, event)?;
                    return self.handle_extension(helper, Default::default(), None, output);
                }
            }
            *self.state__ = SimpleContentElementTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: SimpleContentElementTypeContentDeserializerState,
        ) -> Result<super::SimpleContentElementTypeContent, Error> {
            use SimpleContentElementTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::SimpleContentElementTypeContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::Restriction(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_restriction(&mut values, value)?;
                    }
                    Ok(super::SimpleContentElementTypeContent::Restriction(
                        helper.finish_element("restriction", values)?,
                    ))
                }
                S::Extension(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_extension(&mut values, value)?;
                    }
                    Ok(super::SimpleContentElementTypeContent::Extension(
                        helper.finish_element("extension", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_restriction(
            values: &mut Option<super::RestrictionType>,
            value: super::RestrictionType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"restriction",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_extension(
            values: &mut Option<super::ExtensionType>,
            value: super::ExtensionType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"extension",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SimpleContentElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_restriction<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::RestrictionType>,
            fallback: Option<<super::RestrictionType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::RestrictionType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SimpleContentElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_restriction(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_restriction(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Restriction(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Restriction(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_extension<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ExtensionType>,
            fallback: Option<<super::ExtensionType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ExtensionType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SimpleContentElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_extension(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_extension(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Extension(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Extension(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SimpleContentElementTypeContent>
        for SimpleContentElementTypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleContentElementTypeContent> {
            let deserializer = Self {
                state__: Box::new(SimpleContentElementTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        SimpleContentElementTypeContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleContentElementTypeContent> {
            use SimpleContentElementTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Restriction(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_restriction(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Extension(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_extension(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Restriction(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"restriction",
                            false,
                        )?;
                        match self.handle_restriction(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Extension(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"extension",
                            false,
                        )?;
                        match self.handle_extension(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::SimpleContentElementTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ComplexContentElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        mixed: Option<bool>,
        content: Vec<super::ComplexContentElementTypeContent>,
        state__: Box<ComplexContentElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ComplexContentElementTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::ComplexContentElementTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl ComplexContentElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut mixed: Option<bool> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"mixed")
                ) {
                    helper.read_attrib(&mut mixed, b"mixed", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                mixed: mixed,
                content: Vec::new(),
                state__: Box::new(ComplexContentElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ComplexContentElementTypeDeserializerState,
        ) -> Result<(), Error> {
            if let ComplexContentElementTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(
            &mut self,
            value: super::ComplexContentElementTypeContent,
        ) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ComplexContentElementTypeContent>,
            fallback: &mut Option<ComplexContentElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexContentElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    if self.content.len() < 1usize {
                        *fallback = Some(S::Content__(deserializer));
                        *self.state__ = S::Next__;
                        Ok(ElementHandlerOutput::from_event(event, allow_any))
                    } else {
                        *self.state__ = S::Content__(deserializer);
                        Ok(ElementHandlerOutput::from_event_end(event, allow_any))
                    }
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ComplexContentElementType>
        for ComplexContentElementTypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ComplexContentElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ComplexContentElementType> {
            use ComplexContentElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::ComplexContentElementTypeContent as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ComplexContentElementType, Error> {
            let state = replace(
                &mut *self.state__,
                ComplexContentElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ComplexContentElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                mixed: self.mixed,
                content: helper.finish_vec(1usize, Some(2usize), self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ComplexContentElementTypeContentDeserializer {
        state__: Box<ComplexContentElementTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ComplexContentElementTypeContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        Restriction(
            Option<super::RestrictionType>,
            Option<<super::RestrictionType as WithDeserializer>::Deserializer>,
            Option<<super::RestrictionType as WithDeserializer>::Deserializer>,
        ),
        Extension(
            Option<super::ExtensionType>,
            Option<<super::ExtensionType as WithDeserializer>::Deserializer>,
            Option<<super::ExtensionType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ComplexContentElementTypeContent),
        Unknown__,
    }
    impl ComplexContentElementTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"restriction")
                ) {
                    let output = <super::RestrictionType as WithDeserializer>::init(helper, event)?;
                    return self.handle_restriction(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"extension")
                ) {
                    let output = <super::ExtensionType as WithDeserializer>::init(helper, event)?;
                    return self.handle_extension(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ComplexContentElementTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ComplexContentElementTypeContentDeserializerState,
        ) -> Result<super::ComplexContentElementTypeContent, Error> {
            use ComplexContentElementTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::ComplexContentElementTypeContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::Restriction(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_restriction(&mut values, value)?;
                    }
                    Ok(super::ComplexContentElementTypeContent::Restriction(
                        helper.finish_element("restriction", values)?,
                    ))
                }
                S::Extension(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_extension(&mut values, value)?;
                    }
                    Ok(super::ComplexContentElementTypeContent::Extension(
                        helper.finish_element("extension", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_restriction(
            values: &mut Option<super::RestrictionType>,
            value: super::RestrictionType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"restriction",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_extension(
            values: &mut Option<super::ExtensionType>,
            value: super::ExtensionType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"extension",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexContentElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_restriction<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::RestrictionType>,
            fallback: Option<<super::RestrictionType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::RestrictionType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexContentElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_restriction(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_restriction(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Restriction(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Restriction(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_extension<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ExtensionType>,
            fallback: Option<<super::ExtensionType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ExtensionType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ComplexContentElementTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_extension(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_extension(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Extension(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Extension(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ComplexContentElementTypeContent>
        for ComplexContentElementTypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ComplexContentElementTypeContent> {
            let deserializer = Self {
                state__: Box::new(ComplexContentElementTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        ComplexContentElementTypeContentDeserializerState::Init__
                    ) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ComplexContentElementTypeContent> {
            use ComplexContentElementTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Restriction(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_restriction(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Extension(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_extension(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Restriction(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"restriction",
                            false,
                        )?;
                        match self.handle_restriction(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Extension(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"extension",
                            false,
                        )?;
                        match self.handle_extension(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ComplexContentElementTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct OpenContentElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        mode: super::OpenContentModeType,
        annotation: Option<super::AnnotationElementType>,
        any: Option<super::WildcardType>,
        state__: Box<OpenContentElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum OpenContentElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Any(Option<<super::WildcardType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl OpenContentElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut mode: Option<super::OpenContentModeType> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"mode")
                ) {
                    helper.read_attrib(&mut mode, b"mode", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                mode: mode.unwrap_or_else(super::OpenContentElementType::default_mode),
                annotation: None,
                any: None,
                state__: Box::new(OpenContentElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: OpenContentElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use OpenContentElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                S::Any(Some(deserializer)) => self.store_any(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn store_any(&mut self, value: super::WildcardType) -> Result<(), Error> {
            if self.any.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"any")))?;
            }
            self.any = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<OpenContentElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OpenContentElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Any(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Any(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Any(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_any<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::WildcardType>,
            fallback: &mut Option<OpenContentElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use OpenContentElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_any(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Any(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::OpenContentElementType> for OpenContentElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::OpenContentElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::OpenContentElementType> {
            use OpenContentElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Any(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Any(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"any",
                            false,
                        )?;
                        match self.handle_any(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::OpenContentElementType, Error> {
            let state = replace(
                &mut *self.state__,
                OpenContentElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::OpenContentElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                mode: self.mode,
                annotation: self.annotation,
                any: self.any,
            })
        }
    }
    #[derive(Debug)]
    pub struct AnyAttributeElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        namespace: Option<super::NamespaceListType>,
        not_namespace: Option<super::NotNamespaceType>,
        process_contents: super::ProcessContentsType,
        not_q_name: Option<super::QnameListAType>,
        annotation: Option<super::AnnotationElementType>,
        state__: Box<AnyAttributeElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum AnyAttributeElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl AnyAttributeElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut namespace: Option<super::NamespaceListType> = None;
            let mut not_namespace: Option<super::NotNamespaceType> = None;
            let mut process_contents: Option<super::ProcessContentsType> = None;
            let mut not_q_name: Option<super::QnameListAType> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"namespace")
                ) {
                    helper.read_attrib(&mut namespace, b"namespace", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"notNamespace")
                ) {
                    helper.read_attrib(&mut not_namespace, b"notNamespace", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"processContents")
                ) {
                    helper.read_attrib(&mut process_contents, b"processContents", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"notQName")
                ) {
                    helper.read_attrib(&mut not_q_name, b"notQName", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                namespace: namespace,
                not_namespace: not_namespace,
                process_contents: process_contents
                    .unwrap_or_else(super::AnyAttributeElementType::default_process_contents),
                not_q_name: not_q_name,
                annotation: None,
                state__: Box::new(AnyAttributeElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AnyAttributeElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use AnyAttributeElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<AnyAttributeElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AnyAttributeElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AnyAttributeElementType>
        for AnyAttributeElementTypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AnyAttributeElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AnyAttributeElementType> {
            use AnyAttributeElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::AnyAttributeElementType, Error> {
            let state = replace(
                &mut *self.state__,
                AnyAttributeElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::AnyAttributeElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                namespace: self.namespace,
                not_namespace: self.not_namespace,
                process_contents: self.process_contents,
                not_q_name: self.not_q_name,
                annotation: self.annotation,
            })
        }
    }
    #[derive(Debug)]
    pub struct AssertionTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        test: Option<String>,
        xpath_default_namespace: Option<super::XpathDefaultNamespaceType>,
        annotation: Option<super::AnnotationElementType>,
        state__: Box<AssertionTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum AssertionTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl AssertionTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut test: Option<String> = None;
            let mut xpath_default_namespace: Option<super::XpathDefaultNamespaceType> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"test")
                ) {
                    helper.read_attrib(&mut test, b"test", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"xpathDefaultNamespace")
                ) {
                    helper.read_attrib(
                        &mut xpath_default_namespace,
                        b"xpathDefaultNamespace",
                        &attrib.value,
                    )?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                test: test,
                xpath_default_namespace: xpath_default_namespace,
                annotation: None,
                state__: Box::new(AssertionTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AssertionTypeDeserializerState,
        ) -> Result<(), Error> {
            use AssertionTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<AssertionTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AssertionTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AssertionType> for AssertionTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AssertionType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AssertionType> {
            use AssertionTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::AssertionType, Error> {
            let state = replace(
                &mut *self.state__,
                AssertionTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::AssertionType {
                any_attribute: self.any_attribute,
                id: self.id,
                test: self.test,
                xpath_default_namespace: self.xpath_default_namespace,
                annotation: self.annotation,
            })
        }
    }
    #[derive(Debug)]
    pub struct AnyElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        namespace: Option<super::NamespaceListType>,
        not_namespace: Option<super::NotNamespaceType>,
        process_contents: super::ProcessContentsType,
        not_q_name: Option<super::QnameListType>,
        min_occurs: usize,
        max_occurs: super::AllNniType,
        annotation: Option<super::AnnotationElementType>,
        state__: Box<AnyElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum AnyElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl AnyElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut namespace: Option<super::NamespaceListType> = None;
            let mut not_namespace: Option<super::NotNamespaceType> = None;
            let mut process_contents: Option<super::ProcessContentsType> = None;
            let mut not_q_name: Option<super::QnameListType> = None;
            let mut min_occurs: Option<usize> = None;
            let mut max_occurs: Option<super::AllNniType> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"namespace")
                ) {
                    helper.read_attrib(&mut namespace, b"namespace", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"notNamespace")
                ) {
                    helper.read_attrib(&mut not_namespace, b"notNamespace", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"processContents")
                ) {
                    helper.read_attrib(&mut process_contents, b"processContents", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"notQName")
                ) {
                    helper.read_attrib(&mut not_q_name, b"notQName", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"minOccurs")
                ) {
                    helper.read_attrib(&mut min_occurs, b"minOccurs", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"maxOccurs")
                ) {
                    helper.read_attrib(&mut max_occurs, b"maxOccurs", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                namespace: namespace,
                not_namespace: not_namespace,
                process_contents: process_contents
                    .unwrap_or_else(super::AnyElementType::default_process_contents),
                not_q_name: not_q_name,
                min_occurs: min_occurs.unwrap_or_else(super::AnyElementType::default_min_occurs),
                max_occurs: max_occurs.unwrap_or_else(super::AnyElementType::default_max_occurs),
                annotation: None,
                state__: Box::new(AnyElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AnyElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use AnyElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<AnyElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AnyElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AnyElementType> for AnyElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AnyElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AnyElementType> {
            use AnyElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::AnyElementType, Error> {
            let state = replace(
                &mut *self.state__,
                AnyElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::AnyElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                namespace: self.namespace,
                not_namespace: self.not_namespace,
                process_contents: self.process_contents,
                not_q_name: self.not_q_name,
                min_occurs: self.min_occurs,
                max_occurs: self.max_occurs,
                annotation: self.annotation,
            })
        }
    }
    #[derive(Debug)]
    pub struct AltTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        test: Option<String>,
        type_: Option<Token>,
        xpath_default_namespace: Option<super::XpathDefaultNamespaceType>,
        content: Vec<super::AltTypeContent>,
        state__: Box<AltTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum AltTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::AltTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl AltTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut test: Option<String> = None;
            let mut type_: Option<Token> = None;
            let mut xpath_default_namespace: Option<super::XpathDefaultNamespaceType> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"test")
                ) {
                    helper.read_attrib(&mut test, b"test", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"type")
                ) {
                    helper.read_attrib(&mut type_, b"type", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"xpathDefaultNamespace")
                ) {
                    helper.read_attrib(
                        &mut xpath_default_namespace,
                        b"xpathDefaultNamespace",
                        &attrib.value,
                    )?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                test: test,
                type_: type_,
                xpath_default_namespace: xpath_default_namespace,
                content: Vec::new(),
                state__: Box::new(AltTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AltTypeDeserializerState,
        ) -> Result<(), Error> {
            if let AltTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::AltTypeContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AltTypeContent>,
            fallback: &mut Option<AltTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AltTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    if self.content.len() < 1usize {
                        *fallback = Some(S::Content__(deserializer));
                        *self.state__ = S::Next__;
                        Ok(ElementHandlerOutput::from_event(event, allow_any))
                    } else {
                        *self.state__ = S::Content__(deserializer);
                        Ok(ElementHandlerOutput::from_event_end(event, allow_any))
                    }
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AltType> for AltTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AltType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AltType> {
            use AltTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::AltTypeContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::AltType, Error> {
            let state = replace(&mut *self.state__, AltTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::AltType {
                any_attribute: self.any_attribute,
                id: self.id,
                test: self.test,
                type_: self.type_,
                xpath_default_namespace: self.xpath_default_namespace,
                content: helper.finish_vec(0usize, Some(2usize), self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct AltTypeContentDeserializer {
        state__: Box<AltTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum AltTypeContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        SimpleType(
            Option<super::SimpleBaseTypeDyn>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        ComplexType(
            Option<super::ComplexBaseTypeDyn>,
            Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        Done__(super::AltTypeContent),
        Unknown__,
    }
    impl AltTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"simpleType")
                ) {
                    let output =
                        <super::SimpleBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_simple_type(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"complexType")
                ) {
                    let output =
                        <super::ComplexBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_complex_type(helper, Default::default(), None, output);
                }
            }
            *self.state__ = AltTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: AltTypeContentDeserializerState,
        ) -> Result<super::AltTypeContent, Error> {
            use AltTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::AltTypeContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::SimpleType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_simple_type(&mut values, value)?;
                    }
                    Ok(super::AltTypeContent::SimpleType(
                        helper.finish_element("simpleType", values)?,
                    ))
                }
                S::ComplexType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_complex_type(&mut values, value)?;
                    }
                    Ok(super::AltTypeContent::ComplexType(
                        helper.finish_element("complexType", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_simple_type(
            values: &mut Option<super::SimpleBaseTypeDyn>,
            value: super::SimpleBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"simpleType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_complex_type(
            values: &mut Option<super::ComplexBaseTypeDyn>,
            value: super::ComplexBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"complexType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AltTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_simple_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::SimpleBaseTypeDyn>,
            fallback: Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AltTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_simple_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_simple_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::SimpleType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::SimpleType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_complex_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::ComplexBaseTypeDyn>,
            fallback: Option<<super::ComplexBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::ComplexBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AltTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_complex_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_complex_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::ComplexType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ComplexType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AltTypeContent> for AltTypeContentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AltTypeContent> {
            let deserializer = Self {
                state__: Box::new(AltTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, AltTypeContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AltTypeContent> {
            use AltTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::SimpleType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ComplexType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_complex_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::SimpleType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleType",
                            false,
                        )?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ComplexType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"complexType",
                            false,
                        )?;
                        match self.handle_complex_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::AltTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct KeybaseTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        name: Option<Token>,
        ref_: Option<Token>,
        annotation: Option<super::AnnotationElementType>,
        selector: Option<super::FieldElementType>,
        field: Vec<super::FieldElementType>,
        state__: Box<KeybaseTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum KeybaseTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Selector(Option<<super::FieldElementType as WithDeserializer>::Deserializer>),
        Field(Option<<super::FieldElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl KeybaseTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut name: Option<Token> = None;
            let mut ref_: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"ref")
                ) {
                    helper.read_attrib(&mut ref_, b"ref", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                name: name,
                ref_: ref_,
                annotation: None,
                selector: None,
                field: Vec::new(),
                state__: Box::new(KeybaseTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: KeybaseTypeDeserializerState,
        ) -> Result<(), Error> {
            use KeybaseTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                S::Selector(Some(deserializer)) => {
                    self.store_selector(deserializer.finish(helper)?)?
                }
                S::Field(Some(deserializer)) => self.store_field(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn store_selector(&mut self, value: super::FieldElementType) -> Result<(), Error> {
            if self.selector.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"selector",
                )))?;
            }
            self.selector = Some(value);
            Ok(())
        }
        fn store_field(&mut self, value: super::FieldElementType) -> Result<(), Error> {
            self.field.push(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<KeybaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use KeybaseTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Selector(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Selector(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Selector(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_selector<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::FieldElementType>,
            fallback: &mut Option<KeybaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use KeybaseTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Field(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_selector(data)?;
                    *self.state__ = S::Field(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Selector(Some(deserializer)));
                    *self.state__ = S::Field(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_field<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::FieldElementType>,
            fallback: &mut Option<KeybaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use KeybaseTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_field(data)?;
                    *self.state__ = S::Field(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Field(Some(deserializer)));
                    *self.state__ = S::Field(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::KeybaseType> for KeybaseTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::KeybaseType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::KeybaseType> {
            use KeybaseTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Selector(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_selector(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Field(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_field(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Selector(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"selector",
                            false,
                        )?;
                        match self.handle_selector(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Field(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"field",
                            false,
                        )?;
                        match self.handle_field(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::KeybaseType, Error> {
            let state = replace(&mut *self.state__, KeybaseTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::KeybaseType {
                any_attribute: self.any_attribute,
                id: self.id,
                name: self.name,
                ref_: self.ref_,
                annotation: self.annotation,
                selector: self.selector,
                field: self.field,
            })
        }
    }
    #[derive(Debug)]
    pub struct KeyrefElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        name: Option<Token>,
        ref_: Option<Token>,
        refer: Option<Token>,
        annotation: Option<super::AnnotationElementType>,
        selector: Option<super::FieldElementType>,
        field: Vec<super::FieldElementType>,
        state__: Box<KeyrefElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum KeyrefElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Selector(Option<<super::FieldElementType as WithDeserializer>::Deserializer>),
        Field(Option<<super::FieldElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl KeyrefElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut name: Option<Token> = None;
            let mut ref_: Option<Token> = None;
            let mut refer: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"ref")
                ) {
                    helper.read_attrib(&mut ref_, b"ref", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"refer")
                ) {
                    helper.read_attrib(&mut refer, b"refer", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                name: name,
                ref_: ref_,
                refer: refer,
                annotation: None,
                selector: None,
                field: Vec::new(),
                state__: Box::new(KeyrefElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: KeyrefElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use KeyrefElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                S::Selector(Some(deserializer)) => {
                    self.store_selector(deserializer.finish(helper)?)?
                }
                S::Field(Some(deserializer)) => self.store_field(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn store_selector(&mut self, value: super::FieldElementType) -> Result<(), Error> {
            if self.selector.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"selector",
                )))?;
            }
            self.selector = Some(value);
            Ok(())
        }
        fn store_field(&mut self, value: super::FieldElementType) -> Result<(), Error> {
            self.field.push(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<KeyrefElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use KeyrefElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Selector(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Selector(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Selector(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_selector<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::FieldElementType>,
            fallback: &mut Option<KeyrefElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use KeyrefElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Field(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_selector(data)?;
                    *self.state__ = S::Field(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Selector(Some(deserializer)));
                    *self.state__ = S::Field(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_field<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::FieldElementType>,
            fallback: &mut Option<KeyrefElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use KeyrefElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_field(data)?;
                    *self.state__ = S::Field(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Field(Some(deserializer)));
                    *self.state__ = S::Field(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::KeyrefElementType> for KeyrefElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::KeyrefElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::KeyrefElementType> {
            use KeyrefElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Selector(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_selector(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Field(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_field(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Selector(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"selector",
                            false,
                        )?;
                        match self.handle_selector(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Field(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"field",
                            false,
                        )?;
                        match self.handle_field(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::KeyrefElementType, Error> {
            let state = replace(
                &mut *self.state__,
                KeyrefElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::KeyrefElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                name: self.name,
                ref_: self.ref_,
                refer: self.refer,
                annotation: self.annotation,
                selector: self.selector,
                field: self.field,
            })
        }
    }
    #[derive(Debug)]
    pub struct FacetDeserializer {
        state__: Box<FacetDeserializerState>,
    }
    #[derive(Debug)]
    pub enum FacetDeserializerState {
        Init__,
        MinExclusive(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        MinInclusive(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        MaxExclusive(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        MaxInclusive(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        TotalDigits(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        FractionDigits(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        Length(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        MinLength(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        MaxLength(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        Enumeration(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        WhiteSpace(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        Pattern(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        Assertion(
            Option<super::AssertionType>,
            Option<<super::AssertionType as WithDeserializer>::Deserializer>,
            Option<<super::AssertionType as WithDeserializer>::Deserializer>,
        ),
        ExplicitTimezone(
            Option<super::FacetType>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
            Option<<super::FacetType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::Facet),
        Unknown__,
    }
    impl FacetDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"minExclusive")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_min_exclusive(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"minInclusive")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_min_inclusive(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"maxExclusive")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_max_exclusive(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"maxInclusive")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_max_inclusive(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"totalDigits")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_total_digits(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"fractionDigits")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_fraction_digits(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"length")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_length(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"minLength")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_min_length(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"maxLength")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_max_length(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"enumeration")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_enumeration(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"whiteSpace")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_white_space(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"pattern")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_pattern(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"assertion")
                ) {
                    let output = <super::AssertionType as WithDeserializer>::init(helper, event)?;
                    return self.handle_assertion(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"explicitTimezone")
                ) {
                    let output = <super::FacetType as WithDeserializer>::init(helper, event)?;
                    return self.handle_explicit_timezone(helper, Default::default(), None, output);
                }
            }
            *self.state__ = FacetDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: FacetDeserializerState,
        ) -> Result<super::Facet, Error> {
            use FacetDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::MinExclusive(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_min_exclusive(&mut values, value)?;
                    }
                    Ok(super::Facet::MinExclusive(
                        helper.finish_element("minExclusive", values)?,
                    ))
                }
                S::MinInclusive(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_min_inclusive(&mut values, value)?;
                    }
                    Ok(super::Facet::MinInclusive(
                        helper.finish_element("minInclusive", values)?,
                    ))
                }
                S::MaxExclusive(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_max_exclusive(&mut values, value)?;
                    }
                    Ok(super::Facet::MaxExclusive(
                        helper.finish_element("maxExclusive", values)?,
                    ))
                }
                S::MaxInclusive(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_max_inclusive(&mut values, value)?;
                    }
                    Ok(super::Facet::MaxInclusive(
                        helper.finish_element("maxInclusive", values)?,
                    ))
                }
                S::TotalDigits(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_total_digits(&mut values, value)?;
                    }
                    Ok(super::Facet::TotalDigits(
                        helper.finish_element("totalDigits", values)?,
                    ))
                }
                S::FractionDigits(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_fraction_digits(&mut values, value)?;
                    }
                    Ok(super::Facet::FractionDigits(
                        helper.finish_element("fractionDigits", values)?,
                    ))
                }
                S::Length(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_length(&mut values, value)?;
                    }
                    Ok(super::Facet::Length(
                        helper.finish_element("length", values)?,
                    ))
                }
                S::MinLength(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_min_length(&mut values, value)?;
                    }
                    Ok(super::Facet::MinLength(
                        helper.finish_element("minLength", values)?,
                    ))
                }
                S::MaxLength(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_max_length(&mut values, value)?;
                    }
                    Ok(super::Facet::MaxLength(
                        helper.finish_element("maxLength", values)?,
                    ))
                }
                S::Enumeration(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_enumeration(&mut values, value)?;
                    }
                    Ok(super::Facet::Enumeration(
                        helper.finish_element("enumeration", values)?,
                    ))
                }
                S::WhiteSpace(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_white_space(&mut values, value)?;
                    }
                    Ok(super::Facet::WhiteSpace(
                        helper.finish_element("whiteSpace", values)?,
                    ))
                }
                S::Pattern(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_pattern(&mut values, value)?;
                    }
                    Ok(super::Facet::Pattern(
                        helper.finish_element("pattern", values)?,
                    ))
                }
                S::Assertion(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_assertion(&mut values, value)?;
                    }
                    Ok(super::Facet::Assertion(
                        helper.finish_element("assertion", values)?,
                    ))
                }
                S::ExplicitTimezone(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_explicit_timezone(&mut values, value)?;
                    }
                    Ok(super::Facet::ExplicitTimezone(
                        helper.finish_element("explicitTimezone", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_min_exclusive(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"minExclusive",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_min_inclusive(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"minInclusive",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_max_exclusive(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"maxExclusive",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_max_inclusive(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"maxInclusive",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_total_digits(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"totalDigits",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_fraction_digits(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"fractionDigits",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_length(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"length",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_min_length(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"minLength",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_max_length(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"maxLength",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_enumeration(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"enumeration",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_white_space(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"whiteSpace",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_pattern(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"pattern",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_assertion(
            values: &mut Option<super::AssertionType>,
            value: super::AssertionType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"assertion",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_explicit_timezone(
            values: &mut Option<super::FacetType>,
            value: super::FacetType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"explicitTimezone",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_min_exclusive<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_min_exclusive(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_min_exclusive(&mut values, data)?;
                    let data = Self::finish_state(helper, S::MinExclusive(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::MinExclusive(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_min_inclusive<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_min_inclusive(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_min_inclusive(&mut values, data)?;
                    let data = Self::finish_state(helper, S::MinInclusive(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::MinInclusive(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_max_exclusive<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_max_exclusive(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_max_exclusive(&mut values, data)?;
                    let data = Self::finish_state(helper, S::MaxExclusive(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::MaxExclusive(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_max_inclusive<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_max_inclusive(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_max_inclusive(&mut values, data)?;
                    let data = Self::finish_state(helper, S::MaxInclusive(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::MaxInclusive(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_total_digits<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_total_digits(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_total_digits(&mut values, data)?;
                    let data = Self::finish_state(helper, S::TotalDigits(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::TotalDigits(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_fraction_digits<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_fraction_digits(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_fraction_digits(&mut values, data)?;
                    let data = Self::finish_state(helper, S::FractionDigits(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::FractionDigits(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_length<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_length(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_length(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Length(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Length(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_min_length<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_min_length(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_min_length(&mut values, data)?;
                    let data = Self::finish_state(helper, S::MinLength(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::MinLength(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_max_length<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_max_length(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_max_length(&mut values, data)?;
                    let data = Self::finish_state(helper, S::MaxLength(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::MaxLength(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_enumeration<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_enumeration(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_enumeration(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Enumeration(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Enumeration(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_white_space<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_white_space(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_white_space(&mut values, data)?;
                    let data = Self::finish_state(helper, S::WhiteSpace(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::WhiteSpace(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_pattern<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_pattern(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_pattern(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Pattern(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Pattern(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_assertion<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AssertionType>,
            fallback: Option<<super::AssertionType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AssertionType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_assertion(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_assertion(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Assertion(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Assertion(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_explicit_timezone<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::FacetType>,
            fallback: Option<<super::FacetType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::FacetType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_explicit_timezone(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_explicit_timezone(&mut values, data)?;
                    let data = Self::finish_state(helper, S::ExplicitTimezone(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ExplicitTimezone(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Facet> for FacetDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Facet> {
            let deserializer = Self {
                state__: Box::new(FacetDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, FacetDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Facet> {
            use FacetDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::MinExclusive(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_min_exclusive(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::MinInclusive(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_min_inclusive(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::MaxExclusive(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_max_exclusive(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::MaxInclusive(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_max_inclusive(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::TotalDigits(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_total_digits(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::FractionDigits(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_fraction_digits(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Length(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_length(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::MinLength(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_min_length(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::MaxLength(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_max_length(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Enumeration(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_enumeration(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::WhiteSpace(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_white_space(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Pattern(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_pattern(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Assertion(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_assertion(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ExplicitTimezone(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_explicit_timezone(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::MinExclusive(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"minExclusive",
                            false,
                        )?;
                        match self.handle_min_exclusive(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::MinInclusive(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"minInclusive",
                            false,
                        )?;
                        match self.handle_min_inclusive(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::MaxExclusive(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"maxExclusive",
                            false,
                        )?;
                        match self.handle_max_exclusive(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::MaxInclusive(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"maxInclusive",
                            false,
                        )?;
                        match self.handle_max_inclusive(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::TotalDigits(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"totalDigits",
                            false,
                        )?;
                        match self.handle_total_digits(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::FractionDigits(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"fractionDigits",
                            false,
                        )?;
                        match self.handle_fraction_digits(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Length(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"length",
                            false,
                        )?;
                        match self.handle_length(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::MinLength(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"minLength",
                            false,
                        )?;
                        match self.handle_min_length(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::MaxLength(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"maxLength",
                            false,
                        )?;
                        match self.handle_max_length(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Enumeration(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"enumeration",
                            false,
                        )?;
                        match self.handle_enumeration(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::WhiteSpace(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"whiteSpace",
                            false,
                        )?;
                        match self.handle_white_space(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Pattern(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"pattern",
                            false,
                        )?;
                        match self.handle_pattern(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Assertion(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"assertion",
                            false,
                        )?;
                        match self.handle_assertion(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ExplicitTimezone(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"explicitTimezone",
                            false,
                        )?;
                        match self.handle_explicit_timezone(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::Facet, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct RestrictionTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        base: Token,
        content: Vec<super::RestrictionTypeContent>,
        state__: Box<RestrictionTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum RestrictionTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::RestrictionTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl RestrictionTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut base: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"base")
                ) {
                    helper.read_attrib(&mut base, b"base", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                base: base.ok_or_else(|| ErrorKind::MissingAttribute("base".into()))?,
                content: Vec::new(),
                state__: Box::new(RestrictionTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: RestrictionTypeDeserializerState,
        ) -> Result<(), Error> {
            if let RestrictionTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::RestrictionTypeContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::RestrictionTypeContent>,
            fallback: &mut Option<RestrictionTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RestrictionType> for RestrictionTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RestrictionType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RestrictionType> {
            use RestrictionTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output = <super::RestrictionTypeContent as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::RestrictionType, Error> {
            let state = replace(
                &mut *self.state__,
                RestrictionTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::RestrictionType {
                any_attribute: self.any_attribute,
                id: self.id,
                base: self.base,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct RestrictionTypeContentDeserializer {
        state__: Box<RestrictionTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum RestrictionTypeContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        OpenContent(
            Option<super::OpenContentElementType>,
            Option<<super::OpenContentElementType as WithDeserializer>::Deserializer>,
            Option<<super::OpenContentElementType as WithDeserializer>::Deserializer>,
        ),
        Group(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        All(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Choice(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Sequence(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        SimpleType(
            Option<super::SimpleBaseTypeDyn>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
        ),
        Facet(
            Option<super::Facet>,
            Option<<super::Facet as WithDeserializer>::Deserializer>,
            Option<<super::Facet as WithDeserializer>::Deserializer>,
        ),
        Any(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Attribute(
            Option<super::AttributeType>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
        ),
        AttributeGroup(
            Option<super::AttributeGroupDyn>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
        ),
        AnyAttribute(
            Option<super::AnyAttributeElementType>,
            Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
        ),
        Assert(
            Option<super::AssertionType>,
            Option<<super::AssertionType as WithDeserializer>::Deserializer>,
            Option<<super::AssertionType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::RestrictionTypeContent),
        Unknown__,
    }
    impl RestrictionTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            let mut allow_any_element = false;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"openContent")
                ) {
                    let output =
                        <super::OpenContentElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_open_content(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"group")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"all")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_all(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"choice")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_choice(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"sequence")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_sequence(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"simpleType")
                ) {
                    let output =
                        <super::SimpleBaseTypeDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_simple_type(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attribute")
                ) {
                    let output = <super::AttributeType as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attributeGroup")
                ) {
                    let output =
                        <super::AttributeGroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"anyAttribute")
                ) {
                    let output =
                        <super::AnyAttributeElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_any_attribute(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"assert")
                ) {
                    let output = <super::AssertionType as WithDeserializer>::init(helper, event)?;
                    return self.handle_assert(helper, Default::default(), None, output);
                }
                event = {
                    let output = <super::Facet as WithDeserializer>::init_with_name(
                        helper,
                        event,
                        Some(&super::NS_XS),
                        b"facet",
                    )?;
                    match self.handle_facet(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, allow_any } => {
                            allow_any_element = allow_any_element || allow_any;
                            event
                        }
                        output => {
                            return Ok(output);
                        }
                    }
                };
                if helper.is_any_allowed(
                    &event,
                    &[Wildcard {
                        namespaces: WildcardNamespaces::Not(&[
                            None,
                            Some(b"http://www.w3.org/2001/XMLSchema"),
                        ]),
                        not_names: &[],
                    }],
                ) {
                    event = {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any(helper, Default::default(), None, output)? {
                            ElementHandlerOutput::Continue { event, .. } => event,
                            output => {
                                return Ok(output);
                            }
                        }
                    };
                }
            }
            *self.state__ = RestrictionTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(
                event,
                allow_any_element,
            ))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: RestrictionTypeContentDeserializerState,
        ) -> Result<super::RestrictionTypeContent, Error> {
            use RestrictionTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::OpenContent(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_open_content(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::OpenContent(
                        helper.finish_element("openContent", values)?,
                    ))
                }
                S::Group(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_group(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::Group(
                        helper.finish_element("group", values)?,
                    ))
                }
                S::All(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_all(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::All(
                        helper.finish_element("all", values)?,
                    ))
                }
                S::Choice(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_choice(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::Choice(
                        helper.finish_element("choice", values)?,
                    ))
                }
                S::Sequence(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_sequence(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::Sequence(
                        helper.finish_element("sequence", values)?,
                    ))
                }
                S::SimpleType(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_simple_type(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::SimpleType(
                        helper.finish_element("simpleType", values)?,
                    ))
                }
                S::Facet(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_facet(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::Facet(
                        helper.finish_element("facet", values)?,
                    ))
                }
                S::Any(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_any(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::Any(
                        helper.finish_element("any39", values)?,
                    ))
                }
                S::Attribute(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::Attribute(
                        helper.finish_element("attribute", values)?,
                    ))
                }
                S::AttributeGroup(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute_group(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::AttributeGroup(
                        helper.finish_element("attributeGroup", values)?,
                    ))
                }
                S::AnyAttribute(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_any_attribute(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::AnyAttribute(
                        helper.finish_element("anyAttribute", values)?,
                    ))
                }
                S::Assert(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_assert(&mut values, value)?;
                    }
                    Ok(super::RestrictionTypeContent::Assert(
                        helper.finish_element("assert", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_open_content(
            values: &mut Option<super::OpenContentElementType>,
            value: super::OpenContentElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"openContent",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_group(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"group",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_all(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"all")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_choice(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"choice",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_sequence(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"sequence",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_simple_type(
            values: &mut Option<super::SimpleBaseTypeDyn>,
            value: super::SimpleBaseTypeDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"simpleType",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_facet(
            values: &mut Option<super::Facet>,
            value: super::Facet,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"facet",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any39",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute(
            values: &mut Option<super::AttributeType>,
            value: super::AttributeType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attribute",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute_group(
            values: &mut Option<super::AttributeGroupDyn>,
            value: super::AttributeGroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attributeGroup",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_attribute(
            values: &mut Option<super::AnyAttributeElementType>,
            value: super::AnyAttributeElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"anyAttribute",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_assert(
            values: &mut Option<super::AssertionType>,
            value: super::AssertionType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"assert",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_open_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::OpenContentElementType>,
            fallback: Option<<super::OpenContentElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::OpenContentElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_open_content(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_open_content(&mut values, data)?;
                    let data = Self::finish_state(helper, S::OpenContent(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::OpenContent(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Group(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Group(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_all<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_all(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_all(&mut values, data)?;
                    let data = Self::finish_state(helper, S::All(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::All(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_choice<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_choice(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_choice(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Choice(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Choice(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_sequence<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_sequence(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_sequence(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Sequence(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Sequence(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_simple_type<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::SimpleBaseTypeDyn>,
            fallback: Option<<super::SimpleBaseTypeDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::SimpleBaseTypeDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_simple_type(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_simple_type(&mut values, data)?;
                    let data = Self::finish_state(helper, S::SimpleType(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::SimpleType(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_facet<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Facet>,
            fallback: Option<<super::Facet as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Facet>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                let fresh = values.is_none() && fallback.is_none();
                *self.state__ = if fresh && matches!(event, DeserializerEvent::Continue(_)) {
                    S::Init__
                } else {
                    S::Facet(values, None, fallback)
                };
                if !fresh {
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                }
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_facet(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_facet(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Facet(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Facet(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_any(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_any(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Any(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeType>,
            fallback: Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Attribute(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Attribute(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeGroupDyn>,
            fallback: Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeGroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AttributeGroup(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AttributeGroup(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_attribute<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnyAttributeElementType>,
            fallback: Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnyAttributeElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_any_attribute(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_any_attribute(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AnyAttribute(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AnyAttribute(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_assert<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AssertionType>,
            fallback: Option<<super::AssertionType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AssertionType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RestrictionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_assert(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_assert(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Assert(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Assert(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RestrictionTypeContent> for RestrictionTypeContentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RestrictionTypeContent> {
            let deserializer = Self {
                state__: Box::new(RestrictionTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, RestrictionTypeContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RestrictionTypeContent> {
            use RestrictionTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::OpenContent(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_open_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Group(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::All(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_all(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Choice(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_choice(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Sequence(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_sequence(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::SimpleType(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Facet(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_facet(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Attribute(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AttributeGroup(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AnyAttribute(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Assert(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_assert(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::OpenContent(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"openContent",
                            false,
                        )?;
                        match self.handle_open_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Group(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"group",
                            false,
                        )?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::All(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"all",
                            false,
                        )?;
                        match self.handle_all(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Choice(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"choice",
                            false,
                        )?;
                        match self.handle_choice(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Sequence(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"sequence",
                            false,
                        )?;
                        match self.handle_sequence(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::SimpleType(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"simpleType",
                            false,
                        )?;
                        match self.handle_simple_type(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Facet(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <super::Facet as WithDeserializer>::init_with_name(
                            helper,
                            event,
                            Some(&super::NS_XS),
                            b"facet",
                        )?;
                        match self.handle_facet(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_any_deserializer::<AnyElement>(
                            event,
                            &Wildcard {
                                namespaces: WildcardNamespaces::Not(&[
                                    None,
                                    Some(b"http://www.w3.org/2001/XMLSchema"),
                                ]),
                                not_names: &[],
                            },
                        )?;
                        match self.handle_any(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Attribute(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attribute",
                            false,
                        )?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AttributeGroup(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attributeGroup",
                            false,
                        )?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AnyAttribute(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"anyAttribute",
                            false,
                        )?;
                        match self.handle_any_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Assert(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"assert",
                            false,
                        )?;
                        match self.handle_assert(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::RestrictionTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ExtensionTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        base: Token,
        content: Vec<super::ExtensionTypeContent>,
        state__: Box<ExtensionTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ExtensionTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::ExtensionTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl ExtensionTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut base: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"base")
                ) {
                    helper.read_attrib(&mut base, b"base", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                base: base.ok_or_else(|| ErrorKind::MissingAttribute("base".into()))?,
                content: Vec::new(),
                state__: Box::new(ExtensionTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ExtensionTypeDeserializerState,
        ) -> Result<(), Error> {
            if let ExtensionTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::ExtensionTypeContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ExtensionTypeContent>,
            fallback: &mut Option<ExtensionTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ExtensionType> for ExtensionTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ExtensionType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ExtensionType> {
            use ExtensionTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::ExtensionTypeContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::ExtensionType, Error> {
            let state = replace(
                &mut *self.state__,
                ExtensionTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ExtensionType {
                any_attribute: self.any_attribute,
                id: self.id,
                base: self.base,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ExtensionTypeContentDeserializer {
        state__: Box<ExtensionTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ExtensionTypeContentDeserializerState {
        Init__,
        Annotation(
            Option<super::AnnotationElementType>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
        ),
        OpenContent(
            Option<super::OpenContentElementType>,
            Option<<super::OpenContentElementType as WithDeserializer>::Deserializer>,
            Option<<super::OpenContentElementType as WithDeserializer>::Deserializer>,
        ),
        Group(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        All(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Choice(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Sequence(
            Option<super::GroupDyn>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
        ),
        Attribute(
            Option<super::AttributeType>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            Option<<super::AttributeType as WithDeserializer>::Deserializer>,
        ),
        AttributeGroup(
            Option<super::AttributeGroupDyn>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
        ),
        AnyAttribute(
            Option<super::AnyAttributeElementType>,
            Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
            Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
        ),
        Assert(
            Option<super::AssertionType>,
            Option<<super::AssertionType as WithDeserializer>::Deserializer>,
            Option<<super::AssertionType as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ExtensionTypeContent),
        Unknown__,
    }
    impl ExtensionTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"annotation")
                ) {
                    let output =
                        <super::AnnotationElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_annotation(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"openContent")
                ) {
                    let output =
                        <super::OpenContentElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_open_content(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"group")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"all")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_all(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"choice")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_choice(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"sequence")
                ) {
                    let output = <super::GroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_sequence(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attribute")
                ) {
                    let output = <super::AttributeType as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"attributeGroup")
                ) {
                    let output =
                        <super::AttributeGroupDyn as WithDeserializer>::init(helper, event)?;
                    return self.handle_attribute_group(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"anyAttribute")
                ) {
                    let output =
                        <super::AnyAttributeElementType as WithDeserializer>::init(helper, event)?;
                    return self.handle_any_attribute(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_XS),
                    Some(b"assert")
                ) {
                    let output = <super::AssertionType as WithDeserializer>::init(helper, event)?;
                    return self.handle_assert(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ExtensionTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ExtensionTypeContentDeserializerState,
        ) -> Result<super::ExtensionTypeContent, Error> {
            use ExtensionTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Annotation(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_annotation(&mut values, value)?;
                    }
                    Ok(super::ExtensionTypeContent::Annotation(
                        helper.finish_element("annotation", values)?,
                    ))
                }
                S::OpenContent(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_open_content(&mut values, value)?;
                    }
                    Ok(super::ExtensionTypeContent::OpenContent(
                        helper.finish_element("openContent", values)?,
                    ))
                }
                S::Group(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_group(&mut values, value)?;
                    }
                    Ok(super::ExtensionTypeContent::Group(
                        helper.finish_element("group", values)?,
                    ))
                }
                S::All(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_all(&mut values, value)?;
                    }
                    Ok(super::ExtensionTypeContent::All(
                        helper.finish_element("all", values)?,
                    ))
                }
                S::Choice(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_choice(&mut values, value)?;
                    }
                    Ok(super::ExtensionTypeContent::Choice(
                        helper.finish_element("choice", values)?,
                    ))
                }
                S::Sequence(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_sequence(&mut values, value)?;
                    }
                    Ok(super::ExtensionTypeContent::Sequence(
                        helper.finish_element("sequence", values)?,
                    ))
                }
                S::Attribute(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute(&mut values, value)?;
                    }
                    Ok(super::ExtensionTypeContent::Attribute(
                        helper.finish_element("attribute", values)?,
                    ))
                }
                S::AttributeGroup(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_attribute_group(&mut values, value)?;
                    }
                    Ok(super::ExtensionTypeContent::AttributeGroup(
                        helper.finish_element("attributeGroup", values)?,
                    ))
                }
                S::AnyAttribute(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_any_attribute(&mut values, value)?;
                    }
                    Ok(super::ExtensionTypeContent::AnyAttribute(
                        helper.finish_element("anyAttribute", values)?,
                    ))
                }
                S::Assert(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_assert(&mut values, value)?;
                    }
                    Ok(super::ExtensionTypeContent::Assert(
                        helper.finish_element("assert", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_annotation(
            values: &mut Option<super::AnnotationElementType>,
            value: super::AnnotationElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_open_content(
            values: &mut Option<super::OpenContentElementType>,
            value: super::OpenContentElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"openContent",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_group(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"group",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_all(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"all")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_choice(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"choice",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_sequence(
            values: &mut Option<super::GroupDyn>,
            value: super::GroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"sequence",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute(
            values: &mut Option<super::AttributeType>,
            value: super::AttributeType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attribute",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_attribute_group(
            values: &mut Option<super::AttributeGroupDyn>,
            value: super::AttributeGroupDyn,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"attributeGroup",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_attribute(
            values: &mut Option<super::AnyAttributeElementType>,
            value: super::AnyAttributeElementType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"anyAttribute",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_assert(
            values: &mut Option<super::AssertionType>,
            value: super::AssertionType,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"assert",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnnotationElementType>,
            fallback: Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_annotation(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_annotation(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Annotation(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Annotation(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_open_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::OpenContentElementType>,
            fallback: Option<<super::OpenContentElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::OpenContentElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_open_content(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_open_content(&mut values, data)?;
                    let data = Self::finish_state(helper, S::OpenContent(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::OpenContent(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Group(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Group(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_all<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_all(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_all(&mut values, data)?;
                    let data = Self::finish_state(helper, S::All(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::All(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_choice<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_choice(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_choice(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Choice(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Choice(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_sequence<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::GroupDyn>,
            fallback: Option<<super::GroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::GroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_sequence(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_sequence(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Sequence(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Sequence(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeType>,
            fallback: Option<<super::AttributeType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Attribute(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Attribute(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_attribute_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AttributeGroupDyn>,
            fallback: Option<<super::AttributeGroupDyn as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AttributeGroupDyn>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_attribute_group(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_attribute_group(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AttributeGroup(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AttributeGroup(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_attribute<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AnyAttributeElementType>,
            fallback: Option<<super::AnyAttributeElementType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AnyAttributeElementType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_any_attribute(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_any_attribute(&mut values, data)?;
                    let data = Self::finish_state(helper, S::AnyAttribute(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::AnyAttribute(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_assert<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::AssertionType>,
            fallback: Option<<super::AssertionType as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::AssertionType>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ExtensionTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                Self::store_assert(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_assert(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Assert(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Assert(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ExtensionTypeContent> for ExtensionTypeContentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ExtensionTypeContent> {
            let deserializer = Self {
                state__: Box::new(ExtensionTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, ExtensionTypeContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ExtensionTypeContent> {
            use ExtensionTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::OpenContent(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_open_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Group(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::All(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_all(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Choice(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_choice(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Sequence(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_sequence(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Attribute(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AttributeGroup(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::AnyAttribute(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Assert(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_assert(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(Self::finish_state(
                                helper, state,
                            )?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Annotation(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::OpenContent(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"openContent",
                            false,
                        )?;
                        match self.handle_open_content(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Group(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"group",
                            false,
                        )?;
                        match self.handle_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::All(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"all",
                            false,
                        )?;
                        match self.handle_all(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Choice(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"choice",
                            false,
                        )?;
                        match self.handle_choice(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Sequence(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"sequence",
                            false,
                        )?;
                        match self.handle_sequence(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Attribute(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attribute",
                            false,
                        )?;
                        match self.handle_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AttributeGroup(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"attributeGroup",
                            false,
                        )?;
                        match self.handle_attribute_group(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::AnyAttribute(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"anyAttribute",
                            false,
                        )?;
                        match self.handle_any_attribute(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Assert(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"assert",
                            false,
                        )?;
                        match self.handle_assert(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ExtensionTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct FieldElementTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        xpath: Token,
        xpath_default_namespace: Option<super::XpathDefaultNamespaceType>,
        annotation: Option<super::AnnotationElementType>,
        state__: Box<FieldElementTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum FieldElementTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl FieldElementTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut xpath: Option<Token> = None;
            let mut xpath_default_namespace: Option<super::XpathDefaultNamespaceType> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"xpath")
                ) {
                    helper.read_attrib(&mut xpath, b"xpath", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"xpathDefaultNamespace")
                ) {
                    helper.read_attrib(
                        &mut xpath_default_namespace,
                        b"xpathDefaultNamespace",
                        &attrib.value,
                    )?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                xpath: xpath.ok_or_else(|| ErrorKind::MissingAttribute("xpath".into()))?,
                xpath_default_namespace: xpath_default_namespace,
                annotation: None,
                state__: Box::new(FieldElementTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: FieldElementTypeDeserializerState,
        ) -> Result<(), Error> {
            use FieldElementTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<FieldElementTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FieldElementTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::FieldElementType> for FieldElementTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::FieldElementType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::FieldElementType> {
            use FieldElementTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::FieldElementType, Error> {
            let state = replace(
                &mut *self.state__,
                FieldElementTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::FieldElementType {
                any_attribute: self.any_attribute,
                id: self.id,
                xpath: self.xpath,
                xpath_default_namespace: self.xpath_default_namespace,
                annotation: self.annotation,
            })
        }
    }
    #[derive(Debug)]
    pub struct FacetTypeDeserializer {
        any_attribute: AnyAttributes,
        id: Option<Token>,
        value: String,
        fixed: bool,
        annotation: Option<super::AnnotationElementType>,
        state__: Box<FacetTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum FacetTypeDeserializerState {
        Init__,
        Annotation(Option<<super::AnnotationElementType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl FacetTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut any_attribute = AnyAttributes::default();
            let mut id: Option<Token> = None;
            let mut value: Option<String> = None;
            let mut fixed: Option<bool> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"value")
                ) {
                    helper.read_attrib(&mut value, b"value", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XS),
                    Some(b"fixed")
                ) {
                    helper.read_attrib(&mut fixed, b"fixed", &attrib.value)?;
                } else {
                    if !helper.matches_wildcard(
                        attrib.key,
                        true,
                        &Wildcard {
                            namespaces: WildcardNamespaces::Not(&[
                                None,
                                Some(b"http://www.w3.org/2001/XMLSchema"),
                            ]),
                            not_names: &[],
                        },
                    ) {
                        helper.raise_unexpected_attrib_checked(&attrib)?;
                    } else {
                        any_attribute.push(attrib)?;
                    }
                }
            }
            Ok(Self {
                any_attribute: any_attribute,
                id: id,
                value: value.ok_or_else(|| ErrorKind::MissingAttribute("value".into()))?,
                fixed: fixed.unwrap_or_else(super::FacetType::default_fixed),
                annotation: None,
                state__: Box::new(FacetTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: FacetTypeDeserializerState,
        ) -> Result<(), Error> {
            use FacetTypeDeserializerState as S;
            match state {
                S::Annotation(Some(deserializer)) => {
                    self.store_annotation(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_annotation(&mut self, value: super::AnnotationElementType) -> Result<(), Error> {
            if self.annotation.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"annotation",
                )))?;
            }
            self.annotation = Some(value);
            Ok(())
        }
        fn handle_annotation<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AnnotationElementType>,
            fallback: &mut Option<FacetTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use FacetTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_annotation(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Annotation(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::FacetType> for FacetTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::FacetType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::FacetType> {
            use FacetTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Annotation(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Annotation(None);
                        event
                    }
                    (S::Annotation(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_XS),
                            b"annotation",
                            false,
                        )?;
                        match self.handle_annotation(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::FacetType, Error> {
            let state = replace(&mut *self.state__, FacetTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::FacetType {
                any_attribute: self.any_attribute,
                id: self.id,
                value: self.value,
                fixed: self.fixed,
                annotation: self.annotation,
            })
        }
    }
}
