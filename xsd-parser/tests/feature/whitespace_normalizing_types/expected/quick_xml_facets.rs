use core::{ops::Deref, str::from_utf8};
use regex::Regex;
use std::{borrow::Cow, sync::LazyLock};
use xsd_parser_runtime::{
    facets::ValidateError,
    misc::{Namespace, NamespacePrefix},
    quick_xml::{
        whitespace_collapse, whitespace_replace, DeserializeBytes, DeserializeHelper,
        ElementNamespace, Error, ErrorKind, RawByteStr, RootNames, SerializeBytes, SerializeHelper,
        WithDeserializer, WithDeserializerFromBytes, WithSerializeToBytes, WithSerializer,
    },
    xml::{NormalizedString, Token},
};
pub const NS_XS: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema");
pub const NS_XML: Namespace = Namespace::new_const(b"http://www.w3.org/XML/1998/namespace");
pub const NS_XSI: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema-instance");
pub const NS_TNS: Namespace = Namespace::new_const(b"http://example.com");
pub const PREFIX_XS: NamespacePrefix = NamespacePrefix::new_const(b"xs");
pub const PREFIX_XML: NamespacePrefix = NamespacePrefix::new_const(b"xml");
pub const PREFIX_XSI: NamespacePrefix = NamespacePrefix::new_const(b"xsi");
pub const PREFIX_TNS: NamespacePrefix = NamespacePrefix::new_const(b"tns");
pub type Root = RootType;
#[derive(Debug, PartialEq)]
pub struct RootType {
    pub text_attr: String,
    pub normalized_attr: NormalizedString,
    pub tok_attr: Token,
    pub id_attr: Token,
    pub nmtoken_attr: Token,
    pub date_attr: Token,
    pub uri_attr: Token,
    pub qname_attr: Token,
    pub tok_enum_attr: TokenEnumType,
    pub tok_enum_default: TokenEnumType,
    pub tok_default: Token,
    pub norm_default: NormalizedString,
    pub text: String,
    pub normalized: NormalizedString,
    pub tok: Token,
    pub lang: Token,
    pub id_elem: Token,
    pub nmtoken_elem: Token,
    pub nmtokens_elem: NmtokensType,
    pub idrefs_elem: IdrefsType,
    pub date_elem: Token,
    pub uri_elem: Token,
    pub q_name_elem: Token,
    pub replaced: ReplacedStringType,
    pub collapsed: CollapsedStringType,
    pub code: TokenCodeType,
    pub iso_date_elem: IsoDateType,
    pub tok_enum: TokenEnumType,
    pub norm_enum: NormalizedEnumType,
    pub str_enum: StringEnumType,
    pub date_enum_elem: DateEnumType,
    pub int_enum_elem: IntEnumType,
    pub str_or_date_elem: Option<StringOrDateUnionType>,
    pub lang_or_str_elem: Option<LangOrStringUnionType>,
    pub int_or_tok_elem: Option<IntOrTokenUnionType>,
    pub simple_tok: SimpleContentTokenType,
    pub simple_norm: SimpleContentNormalizedType,
}
impl RootType {
    #[must_use]
    pub fn default_tok_enum_default() -> TokenEnumType {
        TokenEnumType::Alpha
    }
    #[must_use]
    pub fn default_tok_default() -> Token {
        Token::new_const("default tok")
    }
    #[must_use]
    pub fn default_norm_default() -> NormalizedString {
        NormalizedString::new_const(" a b ")
    }
}
impl WithSerializer for RootType {
    type Serializer<'x> = quick_xml_serialize::RootTypeSerializer<'x>;
    fn serializer<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        WithSerializer::serializer_with_namespace(self, name, ElementNamespace::Unknown, is_root)
    }
    fn serializer_with_namespace<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        namespace: ElementNamespace,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        Ok(quick_xml_serialize::RootTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::RootTypeSerializerState::Init__),
            name: name.unwrap_or("tns:RootType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for RootType {
    type Deserializer = quick_xml_deserialize::RootTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Root")];
}
#[derive(Debug, PartialEq)]
pub enum TokenEnumType {
    Alpha,
    BetaGamma,
}
impl TokenEnumType {
    pub const VALUE_ALPHA: &str = "alpha";
    pub const VALUE_BETA_GAMMA: &str = "beta gamma";
}
impl SerializeBytes for TokenEnumType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        match self {
            Self::Alpha => Ok(Some(Cow::Borrowed(Self::VALUE_ALPHA))),
            Self::BetaGamma => Ok(Some(Cow::Borrowed(Self::VALUE_BETA_GAMMA))),
        }
    }
}
impl WithSerializeToBytes for TokenEnumType {}
impl DeserializeBytes for TokenEnumType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"alpha" => Ok(Self::Alpha),
            b"beta gamma" => Ok(Self::BetaGamma),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for TokenEnumType {}
#[derive(Debug, Default, PartialEq)]
pub struct NmtokensType(pub Vec<NmtokenType>);
impl SerializeBytes for NmtokensType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        if self.0.is_empty() {
            return Ok(None);
        }
        let mut data = String::new();
        for item in &self.0 {
            if let Some(bytes) = item.serialize_bytes(helper)? {
                if !data.is_empty() {
                    data.push(' ');
                }
                data.push_str(&bytes);
            }
        }
        Ok(Some(Cow::Owned(data)))
    }
}
impl WithSerializeToBytes for NmtokensType {}
impl DeserializeBytes for NmtokensType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(helper.deserialize_list(bytes)?))
    }
}
impl WithDeserializerFromBytes for NmtokensType {}
#[derive(Debug, Default, PartialEq)]
pub struct IdrefsType(pub Vec<IdrefType>);
impl SerializeBytes for IdrefsType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        if self.0.is_empty() {
            return Ok(None);
        }
        let mut data = String::new();
        for item in &self.0 {
            if let Some(bytes) = item.serialize_bytes(helper)? {
                if !data.is_empty() {
                    data.push(' ');
                }
                data.push_str(&bytes);
            }
        }
        Ok(Some(Cow::Owned(data)))
    }
}
impl WithSerializeToBytes for IdrefsType {}
impl DeserializeBytes for IdrefsType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(helper.deserialize_list(bytes)?))
    }
}
impl WithDeserializerFromBytes for IdrefsType {}
#[derive(Debug, PartialEq)]
pub struct ReplacedStringType(pub String);
impl ReplacedStringType {
    pub fn new(inner: String) -> Result<Self, ValidateError> {
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> String {
        self.0
    }
}
impl From<ReplacedStringType> for String {
    fn from(value: ReplacedStringType) -> String {
        value.0
    }
}
impl TryFrom<String> for ReplacedStringType {
    type Error = ValidateError;
    fn try_from(value: String) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for ReplacedStringType {
    type Target = String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl SerializeBytes for ReplacedStringType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for ReplacedStringType {}
impl DeserializeBytes for ReplacedStringType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_replace(s);
        let s = buffer.as_str();
        let inner = String::deserialize_str(helper, s)?;
        Ok(Self::new(inner).map_err(|error| (bytes, error))?)
    }
}
impl WithDeserializerFromBytes for ReplacedStringType {}
#[derive(Debug, PartialEq)]
pub struct CollapsedStringType(pub String);
impl CollapsedStringType {
    pub fn new(inner: String) -> Result<Self, ValidateError> {
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> String {
        self.0
    }
}
impl From<CollapsedStringType> for String {
    fn from(value: CollapsedStringType) -> String {
        value.0
    }
}
impl TryFrom<String> for CollapsedStringType {
    type Error = ValidateError;
    fn try_from(value: String) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for CollapsedStringType {
    type Target = String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl SerializeBytes for CollapsedStringType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for CollapsedStringType {}
impl DeserializeBytes for CollapsedStringType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        let inner = String::deserialize_str(helper, s)?;
        Ok(Self::new(inner).map_err(|error| (bytes, error))?)
    }
}
impl WithDeserializerFromBytes for CollapsedStringType {}
#[derive(Debug, PartialEq)]
pub struct TokenCodeType(pub Token);
impl TokenCodeType {
    pub fn new(inner: Token) -> Result<Self, ValidateError> {
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> Token {
        self.0
    }
    pub fn validate_str(s: &str) -> Result<(), ValidateError> {
        static PATTERNS: LazyLock<[(&str, Regex); 1usize]> =
            LazyLock::new(|| [("[A-Z]{3}", Regex::new("^(?:[A-Z]{3})$").unwrap())]);
        if !PATTERNS.iter().any(|(_, regex)| regex.is_match(s)) {
            return Err(ValidateError::Pattern(PATTERNS[0usize].0));
        }
        Ok(())
    }
}
impl From<TokenCodeType> for Token {
    fn from(value: TokenCodeType) -> Token {
        value.0
    }
}
impl TryFrom<Token> for TokenCodeType {
    type Error = ValidateError;
    fn try_from(value: Token) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for TokenCodeType {
    type Target = Token;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl SerializeBytes for TokenCodeType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for TokenCodeType {}
impl DeserializeBytes for TokenCodeType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        Self::validate_str(s).map_err(|error| (bytes, error))?;
        let inner = Token::deserialize_str(helper, s)?;
        Ok(Self::new(inner).map_err(|error| (bytes, error))?)
    }
}
impl WithDeserializerFromBytes for TokenCodeType {}
#[derive(Debug, PartialEq)]
pub struct IsoDateType(pub TokenType);
impl IsoDateType {
    pub fn new(inner: TokenType) -> Result<Self, ValidateError> {
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> TokenType {
        self.0
    }
    pub fn validate_str(s: &str) -> Result<(), ValidateError> {
        static PATTERNS: LazyLock<[(&str, Regex); 1usize]> = LazyLock::new(|| {
            [(
                "[0-9]{4}-[0-9]{2}-[0-9]{2}",
                Regex::new("^(?:[0-9]{4}-[0-9]{2}-[0-9]{2})$").unwrap(),
            )]
        });
        if !PATTERNS.iter().any(|(_, regex)| regex.is_match(s)) {
            return Err(ValidateError::Pattern(PATTERNS[0usize].0));
        }
        Ok(())
    }
}
impl From<IsoDateType> for TokenType {
    fn from(value: IsoDateType) -> TokenType {
        value.0
    }
}
impl TryFrom<TokenType> for IsoDateType {
    type Error = ValidateError;
    fn try_from(value: TokenType) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for IsoDateType {
    type Target = TokenType;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl SerializeBytes for IsoDateType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for IsoDateType {}
impl DeserializeBytes for IsoDateType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        Self::validate_str(s).map_err(|error| (bytes, error))?;
        let inner = TokenType::deserialize_str(helper, s)?;
        Ok(Self::new(inner).map_err(|error| (bytes, error))?)
    }
}
impl WithDeserializerFromBytes for IsoDateType {}
#[derive(Debug, PartialEq)]
pub enum NormalizedEnumType {
    OneTwo,
}
impl NormalizedEnumType {
    pub const VALUE_ONE_TWO: &str = "one two";
}
impl SerializeBytes for NormalizedEnumType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        match self {
            Self::OneTwo => Ok(Some(Cow::Borrowed(Self::VALUE_ONE_TWO))),
        }
    }
}
impl WithSerializeToBytes for NormalizedEnumType {}
impl DeserializeBytes for NormalizedEnumType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_replace(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"one two" => Ok(Self::OneTwo),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for NormalizedEnumType {}
#[derive(Debug, PartialEq)]
pub enum StringEnumType {
    Exact,
}
impl StringEnumType {
    pub const VALUE_EXACT: &str = "exact";
}
impl SerializeBytes for StringEnumType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        match self {
            Self::Exact => Ok(Some(Cow::Borrowed(Self::VALUE_EXACT))),
        }
    }
}
impl WithSerializeToBytes for StringEnumType {}
impl DeserializeBytes for StringEnumType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        match bytes {
            b"exact" => Ok(Self::Exact),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for StringEnumType {}
#[derive(Debug, PartialEq)]
pub enum DateEnumType {
    _2020_01_01,
}
impl DateEnumType {
    pub const VALUE_2020_01_01: &str = "2020-01-01";
}
impl SerializeBytes for DateEnumType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        match self {
            Self::_2020_01_01 => Ok(Some(Cow::Borrowed(Self::VALUE_2020_01_01))),
        }
    }
}
impl WithSerializeToBytes for DateEnumType {}
impl DeserializeBytes for DateEnumType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let s = from_utf8(bytes).map_err(Error::from)?;
        let buffer = whitespace_collapse(s);
        let s = buffer.as_str();
        match s.as_bytes() {
            b"2020-01-01" => Ok(Self::_2020_01_01),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for DateEnumType {}
#[derive(Debug, PartialEq)]
pub enum IntEnumType {
    _1,
    _42,
}
impl IntEnumType {
    pub const VALUE_1: &'static i32 = &1i32;
    pub const VALUE_42: &'static i32 = &42i32;
}
impl SerializeBytes for IntEnumType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        match self {
            Self::_1 => Self::VALUE_1.serialize_bytes(helper),
            Self::_42 => Self::VALUE_42.serialize_bytes(helper),
        }
    }
}
impl WithSerializeToBytes for IntEnumType {}
impl DeserializeBytes for IntEnumType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let x = bytes;
        if let Ok(value) = i32::deserialize_bytes(helper, x) {
            if value == *Self::VALUE_1 {
                return Ok(Self::_1);
            }
            if value == *Self::VALUE_42 {
                return Ok(Self::_42);
            }
        }
        Err(Error::from(ErrorKind::UnknownOrInvalidValue(
            RawByteStr::from_slice(x),
        )))
    }
}
impl WithDeserializerFromBytes for IntEnumType {}
#[derive(Debug, PartialEq)]
pub enum StringOrDateUnionType {
    String(String),
    Token(Token),
}
impl SerializeBytes for StringOrDateUnionType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        match self {
            Self::String(x) => x.serialize_bytes(helper),
            Self::Token(x) => x.serialize_bytes(helper),
        }
    }
}
impl WithSerializeToBytes for StringOrDateUnionType {}
impl DeserializeBytes for StringOrDateUnionType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let mut errors = Vec::new();
        match String::deserialize_bytes(helper, bytes) {
            Ok(value) => return Ok(Self::String(value)),
            Err(error) => errors.push(Box::new(error)),
        }
        match Token::deserialize_bytes(helper, bytes) {
            Ok(value) => return Ok(Self::Token(value)),
            Err(error) => errors.push(Box::new(error)),
        }
        Err(Error::from(ErrorKind::InvalidUnion(errors.into())))
    }
}
impl WithDeserializerFromBytes for StringOrDateUnionType {}
#[derive(Debug, PartialEq)]
pub enum LangOrStringUnionType {
    Token(Token),
    String(String),
}
impl SerializeBytes for LangOrStringUnionType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        match self {
            Self::Token(x) => x.serialize_bytes(helper),
            Self::String(x) => x.serialize_bytes(helper),
        }
    }
}
impl WithSerializeToBytes for LangOrStringUnionType {}
impl DeserializeBytes for LangOrStringUnionType {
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
impl WithDeserializerFromBytes for LangOrStringUnionType {}
#[derive(Debug, PartialEq)]
pub enum IntOrTokenUnionType {
    I32(i32),
    Token(Token),
}
impl SerializeBytes for IntOrTokenUnionType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        match self {
            Self::I32(x) => x.serialize_bytes(helper),
            Self::Token(x) => x.serialize_bytes(helper),
        }
    }
}
impl WithSerializeToBytes for IntOrTokenUnionType {}
impl DeserializeBytes for IntOrTokenUnionType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        let mut errors = Vec::new();
        match i32::deserialize_bytes(helper, bytes) {
            Ok(value) => return Ok(Self::I32(value)),
            Err(error) => errors.push(Box::new(error)),
        }
        match Token::deserialize_bytes(helper, bytes) {
            Ok(value) => return Ok(Self::Token(value)),
            Err(error) => errors.push(Box::new(error)),
        }
        Err(Error::from(ErrorKind::InvalidUnion(errors.into())))
    }
}
impl WithDeserializerFromBytes for IntOrTokenUnionType {}
#[derive(Debug, PartialEq)]
pub struct SimpleContentTokenType {
    pub code: Token,
    pub content: Token,
}
impl WithSerializer for SimpleContentTokenType {
    type Serializer<'x> = quick_xml_serialize::SimpleContentTokenTypeSerializer<'x>;
    fn serializer<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        WithSerializer::serializer_with_namespace(self, name, ElementNamespace::Unknown, is_root)
    }
    fn serializer_with_namespace<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        namespace: ElementNamespace,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        Ok(quick_xml_serialize::SimpleContentTokenTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::SimpleContentTokenTypeSerializerState::Init__),
            name: name.unwrap_or("tns:SimpleContentToken"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for SimpleContentTokenType {
    type Deserializer = quick_xml_deserialize::SimpleContentTokenTypeDeserializer;
}
#[derive(Debug, PartialEq)]
pub struct SimpleContentNormalizedType {
    pub label: NormalizedString,
    pub content: NormalizedString,
}
impl WithSerializer for SimpleContentNormalizedType {
    type Serializer<'x> = quick_xml_serialize::SimpleContentNormalizedTypeSerializer<'x>;
    fn serializer<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        WithSerializer::serializer_with_namespace(self, name, ElementNamespace::Unknown, is_root)
    }
    fn serializer_with_namespace<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        namespace: ElementNamespace,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        Ok(quick_xml_serialize::SimpleContentNormalizedTypeSerializer {
            value: self,
            state: Box::new(
                quick_xml_serialize::SimpleContentNormalizedTypeSerializerState::Init__,
            ),
            name: name.unwrap_or("tns:SimpleContentNormalized"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for SimpleContentNormalizedType {
    type Deserializer = quick_xml_deserialize::SimpleContentNormalizedTypeDeserializer;
}
pub type NmtokenType = Token;
pub type IdrefType = Token;
pub type TokenType = Token;
pub mod quick_xml_deserialize {
    use core::mem::replace;
    use xsd_parser_runtime::{
        quick_xml::{
            BytesStart, ContentDeserializer, DeserializeHelper, Deserializer, DeserializerArtifact,
            DeserializerEvent, DeserializerOutput, DeserializerResult, ElementHandlerOutput, Error,
            ErrorKind, Event, RawByteStr, WithDeserializer,
        },
        xml::{NormalizedString, Token},
    };
    #[derive(Debug)]
    pub struct RootTypeDeserializer {
        text_attr: String,
        normalized_attr: NormalizedString,
        tok_attr: Token,
        id_attr: Token,
        nmtoken_attr: Token,
        date_attr: Token,
        uri_attr: Token,
        qname_attr: Token,
        tok_enum_attr: super::TokenEnumType,
        tok_enum_default: super::TokenEnumType,
        tok_default: Token,
        norm_default: NormalizedString,
        text: Option<String>,
        normalized: Option<NormalizedString>,
        tok: Option<Token>,
        lang: Option<Token>,
        id_elem: Option<Token>,
        nmtoken_elem: Option<Token>,
        nmtokens_elem: Option<super::NmtokensType>,
        idrefs_elem: Option<super::IdrefsType>,
        date_elem: Option<Token>,
        uri_elem: Option<Token>,
        q_name_elem: Option<Token>,
        replaced: Option<super::ReplacedStringType>,
        collapsed: Option<super::CollapsedStringType>,
        code: Option<super::TokenCodeType>,
        iso_date_elem: Option<super::IsoDateType>,
        tok_enum: Option<super::TokenEnumType>,
        norm_enum: Option<super::NormalizedEnumType>,
        str_enum: Option<super::StringEnumType>,
        date_enum_elem: Option<super::DateEnumType>,
        int_enum_elem: Option<super::IntEnumType>,
        str_or_date_elem: Option<super::StringOrDateUnionType>,
        lang_or_str_elem: Option<super::LangOrStringUnionType>,
        int_or_tok_elem: Option<super::IntOrTokenUnionType>,
        simple_tok: Option<super::SimpleContentTokenType>,
        simple_norm: Option<super::SimpleContentNormalizedType>,
        state__: Box<RootTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum RootTypeDeserializerState {
        Init__,
        Text(Option<<String as WithDeserializer>::Deserializer>),
        Normalized(Option<<NormalizedString as WithDeserializer>::Deserializer>),
        Tok(Option<<Token as WithDeserializer>::Deserializer>),
        Lang(Option<<Token as WithDeserializer>::Deserializer>),
        IdElem(Option<<Token as WithDeserializer>::Deserializer>),
        NmtokenElem(Option<<Token as WithDeserializer>::Deserializer>),
        NmtokensElem(Option<<super::NmtokensType as WithDeserializer>::Deserializer>),
        IdrefsElem(Option<<super::IdrefsType as WithDeserializer>::Deserializer>),
        DateElem(Option<<Token as WithDeserializer>::Deserializer>),
        UriElem(Option<<Token as WithDeserializer>::Deserializer>),
        QNameElem(Option<<Token as WithDeserializer>::Deserializer>),
        Replaced(Option<<super::ReplacedStringType as WithDeserializer>::Deserializer>),
        Collapsed(Option<<super::CollapsedStringType as WithDeserializer>::Deserializer>),
        Code(Option<<super::TokenCodeType as WithDeserializer>::Deserializer>),
        IsoDateElem(Option<<super::IsoDateType as WithDeserializer>::Deserializer>),
        TokEnum(Option<<super::TokenEnumType as WithDeserializer>::Deserializer>),
        NormEnum(Option<<super::NormalizedEnumType as WithDeserializer>::Deserializer>),
        StrEnum(Option<<super::StringEnumType as WithDeserializer>::Deserializer>),
        DateEnumElem(Option<<super::DateEnumType as WithDeserializer>::Deserializer>),
        IntEnumElem(Option<<super::IntEnumType as WithDeserializer>::Deserializer>),
        StrOrDateElem(Option<<super::StringOrDateUnionType as WithDeserializer>::Deserializer>),
        LangOrStrElem(Option<<super::LangOrStringUnionType as WithDeserializer>::Deserializer>),
        IntOrTokElem(Option<<super::IntOrTokenUnionType as WithDeserializer>::Deserializer>),
        SimpleTok(Option<<super::SimpleContentTokenType as WithDeserializer>::Deserializer>),
        SimpleNorm(Option<<super::SimpleContentNormalizedType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl RootTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut text_attr: Option<String> = None;
            let mut normalized_attr: Option<NormalizedString> = None;
            let mut tok_attr: Option<Token> = None;
            let mut id_attr: Option<Token> = None;
            let mut nmtoken_attr: Option<Token> = None;
            let mut date_attr: Option<Token> = None;
            let mut uri_attr: Option<Token> = None;
            let mut qname_attr: Option<Token> = None;
            let mut tok_enum_attr: Option<super::TokenEnumType> = None;
            let mut tok_enum_default: Option<super::TokenEnumType> = None;
            let mut tok_default: Option<Token> = None;
            let mut norm_default: Option<NormalizedString> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"textAttr")
                ) {
                    helper.read_attrib(&mut text_attr, b"textAttr", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"normalizedAttr")
                ) {
                    helper.read_attrib(&mut normalized_attr, b"normalizedAttr", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"tokAttr")
                ) {
                    helper.read_attrib(&mut tok_attr, b"tokAttr", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"idAttr")
                ) {
                    helper.read_attrib(&mut id_attr, b"idAttr", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"nmtokenAttr")
                ) {
                    helper.read_attrib(&mut nmtoken_attr, b"nmtokenAttr", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"dateAttr")
                ) {
                    helper.read_attrib(&mut date_attr, b"dateAttr", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"uriAttr")
                ) {
                    helper.read_attrib(&mut uri_attr, b"uriAttr", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"qnameAttr")
                ) {
                    helper.read_attrib(&mut qname_attr, b"qnameAttr", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"tokEnumAttr")
                ) {
                    helper.read_attrib(&mut tok_enum_attr, b"tokEnumAttr", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"tokEnumDefault")
                ) {
                    helper.read_attrib(&mut tok_enum_default, b"tokEnumDefault", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"tokDefault")
                ) {
                    helper.read_attrib(&mut tok_default, b"tokDefault", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"normDefault")
                ) {
                    helper.read_attrib(&mut norm_default, b"normDefault", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                text_attr: text_attr
                    .ok_or_else(|| ErrorKind::MissingAttribute("textAttr".into()))?,
                normalized_attr: normalized_attr
                    .ok_or_else(|| ErrorKind::MissingAttribute("normalizedAttr".into()))?,
                tok_attr: tok_attr.ok_or_else(|| ErrorKind::MissingAttribute("tokAttr".into()))?,
                id_attr: id_attr.ok_or_else(|| ErrorKind::MissingAttribute("idAttr".into()))?,
                nmtoken_attr: nmtoken_attr
                    .ok_or_else(|| ErrorKind::MissingAttribute("nmtokenAttr".into()))?,
                date_attr: date_attr
                    .ok_or_else(|| ErrorKind::MissingAttribute("dateAttr".into()))?,
                uri_attr: uri_attr.ok_or_else(|| ErrorKind::MissingAttribute("uriAttr".into()))?,
                qname_attr: qname_attr
                    .ok_or_else(|| ErrorKind::MissingAttribute("qnameAttr".into()))?,
                tok_enum_attr: tok_enum_attr
                    .ok_or_else(|| ErrorKind::MissingAttribute("tokEnumAttr".into()))?,
                tok_enum_default: tok_enum_default
                    .unwrap_or_else(super::RootType::default_tok_enum_default),
                tok_default: tok_default.unwrap_or_else(super::RootType::default_tok_default),
                norm_default: norm_default.unwrap_or_else(super::RootType::default_norm_default),
                text: None,
                normalized: None,
                tok: None,
                lang: None,
                id_elem: None,
                nmtoken_elem: None,
                nmtokens_elem: None,
                idrefs_elem: None,
                date_elem: None,
                uri_elem: None,
                q_name_elem: None,
                replaced: None,
                collapsed: None,
                code: None,
                iso_date_elem: None,
                tok_enum: None,
                norm_enum: None,
                str_enum: None,
                date_enum_elem: None,
                int_enum_elem: None,
                str_or_date_elem: None,
                lang_or_str_elem: None,
                int_or_tok_elem: None,
                simple_tok: None,
                simple_norm: None,
                state__: Box::new(RootTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: RootTypeDeserializerState,
        ) -> Result<(), Error> {
            use RootTypeDeserializerState as S;
            match state {
                S::Text(Some(deserializer)) => self.store_text(deserializer.finish(helper)?)?,
                S::Normalized(Some(deserializer)) => {
                    self.store_normalized(deserializer.finish(helper)?)?
                }
                S::Tok(Some(deserializer)) => self.store_tok(deserializer.finish(helper)?)?,
                S::Lang(Some(deserializer)) => self.store_lang(deserializer.finish(helper)?)?,
                S::IdElem(Some(deserializer)) => {
                    self.store_id_elem(deserializer.finish(helper)?)?
                }
                S::NmtokenElem(Some(deserializer)) => {
                    self.store_nmtoken_elem(deserializer.finish(helper)?)?
                }
                S::NmtokensElem(Some(deserializer)) => {
                    self.store_nmtokens_elem(deserializer.finish(helper)?)?
                }
                S::IdrefsElem(Some(deserializer)) => {
                    self.store_idrefs_elem(deserializer.finish(helper)?)?
                }
                S::DateElem(Some(deserializer)) => {
                    self.store_date_elem(deserializer.finish(helper)?)?
                }
                S::UriElem(Some(deserializer)) => {
                    self.store_uri_elem(deserializer.finish(helper)?)?
                }
                S::QNameElem(Some(deserializer)) => {
                    self.store_q_name_elem(deserializer.finish(helper)?)?
                }
                S::Replaced(Some(deserializer)) => {
                    self.store_replaced(deserializer.finish(helper)?)?
                }
                S::Collapsed(Some(deserializer)) => {
                    self.store_collapsed(deserializer.finish(helper)?)?
                }
                S::Code(Some(deserializer)) => self.store_code(deserializer.finish(helper)?)?,
                S::IsoDateElem(Some(deserializer)) => {
                    self.store_iso_date_elem(deserializer.finish(helper)?)?
                }
                S::TokEnum(Some(deserializer)) => {
                    self.store_tok_enum(deserializer.finish(helper)?)?
                }
                S::NormEnum(Some(deserializer)) => {
                    self.store_norm_enum(deserializer.finish(helper)?)?
                }
                S::StrEnum(Some(deserializer)) => {
                    self.store_str_enum(deserializer.finish(helper)?)?
                }
                S::DateEnumElem(Some(deserializer)) => {
                    self.store_date_enum_elem(deserializer.finish(helper)?)?
                }
                S::IntEnumElem(Some(deserializer)) => {
                    self.store_int_enum_elem(deserializer.finish(helper)?)?
                }
                S::StrOrDateElem(Some(deserializer)) => {
                    self.store_str_or_date_elem(deserializer.finish(helper)?)?
                }
                S::LangOrStrElem(Some(deserializer)) => {
                    self.store_lang_or_str_elem(deserializer.finish(helper)?)?
                }
                S::IntOrTokElem(Some(deserializer)) => {
                    self.store_int_or_tok_elem(deserializer.finish(helper)?)?
                }
                S::SimpleTok(Some(deserializer)) => {
                    self.store_simple_tok(deserializer.finish(helper)?)?
                }
                S::SimpleNorm(Some(deserializer)) => {
                    self.store_simple_norm(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text(&mut self, value: String) -> Result<(), Error> {
            if self.text.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"Text")))?;
            }
            self.text = Some(value);
            Ok(())
        }
        fn store_normalized(&mut self, value: NormalizedString) -> Result<(), Error> {
            if self.normalized.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Normalized",
                )))?;
            }
            self.normalized = Some(value);
            Ok(())
        }
        fn store_tok(&mut self, value: Token) -> Result<(), Error> {
            if self.tok.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"Tok")))?;
            }
            self.tok = Some(value);
            Ok(())
        }
        fn store_lang(&mut self, value: Token) -> Result<(), Error> {
            if self.lang.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"Lang")))?;
            }
            self.lang = Some(value);
            Ok(())
        }
        fn store_id_elem(&mut self, value: Token) -> Result<(), Error> {
            if self.id_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"IdElem",
                )))?;
            }
            self.id_elem = Some(value);
            Ok(())
        }
        fn store_nmtoken_elem(&mut self, value: Token) -> Result<(), Error> {
            if self.nmtoken_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"NmtokenElem",
                )))?;
            }
            self.nmtoken_elem = Some(value);
            Ok(())
        }
        fn store_nmtokens_elem(&mut self, value: super::NmtokensType) -> Result<(), Error> {
            if self.nmtokens_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"NmtokensElem",
                )))?;
            }
            self.nmtokens_elem = Some(value);
            Ok(())
        }
        fn store_idrefs_elem(&mut self, value: super::IdrefsType) -> Result<(), Error> {
            if self.idrefs_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"IdrefsElem",
                )))?;
            }
            self.idrefs_elem = Some(value);
            Ok(())
        }
        fn store_date_elem(&mut self, value: Token) -> Result<(), Error> {
            if self.date_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"DateElem",
                )))?;
            }
            self.date_elem = Some(value);
            Ok(())
        }
        fn store_uri_elem(&mut self, value: Token) -> Result<(), Error> {
            if self.uri_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"UriElem",
                )))?;
            }
            self.uri_elem = Some(value);
            Ok(())
        }
        fn store_q_name_elem(&mut self, value: Token) -> Result<(), Error> {
            if self.q_name_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"QNameElem",
                )))?;
            }
            self.q_name_elem = Some(value);
            Ok(())
        }
        fn store_replaced(&mut self, value: super::ReplacedStringType) -> Result<(), Error> {
            if self.replaced.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Replaced",
                )))?;
            }
            self.replaced = Some(value);
            Ok(())
        }
        fn store_collapsed(&mut self, value: super::CollapsedStringType) -> Result<(), Error> {
            if self.collapsed.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Collapsed",
                )))?;
            }
            self.collapsed = Some(value);
            Ok(())
        }
        fn store_code(&mut self, value: super::TokenCodeType) -> Result<(), Error> {
            if self.code.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"Code")))?;
            }
            self.code = Some(value);
            Ok(())
        }
        fn store_iso_date_elem(&mut self, value: super::IsoDateType) -> Result<(), Error> {
            if self.iso_date_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"IsoDateElem",
                )))?;
            }
            self.iso_date_elem = Some(value);
            Ok(())
        }
        fn store_tok_enum(&mut self, value: super::TokenEnumType) -> Result<(), Error> {
            if self.tok_enum.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"TokEnum",
                )))?;
            }
            self.tok_enum = Some(value);
            Ok(())
        }
        fn store_norm_enum(&mut self, value: super::NormalizedEnumType) -> Result<(), Error> {
            if self.norm_enum.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"NormEnum",
                )))?;
            }
            self.norm_enum = Some(value);
            Ok(())
        }
        fn store_str_enum(&mut self, value: super::StringEnumType) -> Result<(), Error> {
            if self.str_enum.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"StrEnum",
                )))?;
            }
            self.str_enum = Some(value);
            Ok(())
        }
        fn store_date_enum_elem(&mut self, value: super::DateEnumType) -> Result<(), Error> {
            if self.date_enum_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"DateEnumElem",
                )))?;
            }
            self.date_enum_elem = Some(value);
            Ok(())
        }
        fn store_int_enum_elem(&mut self, value: super::IntEnumType) -> Result<(), Error> {
            if self.int_enum_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"IntEnumElem",
                )))?;
            }
            self.int_enum_elem = Some(value);
            Ok(())
        }
        fn store_str_or_date_elem(
            &mut self,
            value: super::StringOrDateUnionType,
        ) -> Result<(), Error> {
            if self.str_or_date_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"StrOrDateElem",
                )))?;
            }
            self.str_or_date_elem = Some(value);
            Ok(())
        }
        fn store_lang_or_str_elem(
            &mut self,
            value: super::LangOrStringUnionType,
        ) -> Result<(), Error> {
            if self.lang_or_str_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"LangOrStrElem",
                )))?;
            }
            self.lang_or_str_elem = Some(value);
            Ok(())
        }
        fn store_int_or_tok_elem(
            &mut self,
            value: super::IntOrTokenUnionType,
        ) -> Result<(), Error> {
            if self.int_or_tok_elem.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"IntOrTokElem",
                )))?;
            }
            self.int_or_tok_elem = Some(value);
            Ok(())
        }
        fn store_simple_tok(&mut self, value: super::SimpleContentTokenType) -> Result<(), Error> {
            if self.simple_tok.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"SimpleTok",
                )))?;
            }
            self.simple_tok = Some(value);
            Ok(())
        }
        fn store_simple_norm(
            &mut self,
            value: super::SimpleContentNormalizedType,
        ) -> Result<(), Error> {
            if self.simple_norm.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"SimpleNorm",
                )))?;
            }
            self.simple_norm = Some(value);
            Ok(())
        }
        fn handle_text<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Text(None));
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
                    self.store_text(data)?;
                    *self.state__ = S::Normalized(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Text(Some(deserializer)));
                    *self.state__ = S::Normalized(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_normalized<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, NormalizedString>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Normalized(None));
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
                    self.store_normalized(data)?;
                    *self.state__ = S::Tok(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Normalized(Some(deserializer)));
                    *self.state__ = S::Tok(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_tok<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Token>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Tok(None));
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
                    self.store_tok(data)?;
                    *self.state__ = S::Lang(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Tok(Some(deserializer)));
                    *self.state__ = S::Lang(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_lang<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Token>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Lang(None));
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
                    self.store_lang(data)?;
                    *self.state__ = S::IdElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Lang(Some(deserializer)));
                    *self.state__ = S::IdElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_id_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Token>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::IdElem(None));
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
                    self.store_id_elem(data)?;
                    *self.state__ = S::NmtokenElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::IdElem(Some(deserializer)));
                    *self.state__ = S::NmtokenElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_nmtoken_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Token>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::NmtokenElem(None));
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
                    self.store_nmtoken_elem(data)?;
                    *self.state__ = S::NmtokensElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::NmtokenElem(Some(deserializer)));
                    *self.state__ = S::NmtokensElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_nmtokens_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::NmtokensType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::NmtokensElem(None));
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
                    self.store_nmtokens_elem(data)?;
                    *self.state__ = S::IdrefsElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::NmtokensElem(Some(deserializer)));
                    *self.state__ = S::IdrefsElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_idrefs_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::IdrefsType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::IdrefsElem(None));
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
                    self.store_idrefs_elem(data)?;
                    *self.state__ = S::DateElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::IdrefsElem(Some(deserializer)));
                    *self.state__ = S::DateElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_date_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Token>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::DateElem(None));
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
                    self.store_date_elem(data)?;
                    *self.state__ = S::UriElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::DateElem(Some(deserializer)));
                    *self.state__ = S::UriElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_uri_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Token>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::UriElem(None));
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
                    self.store_uri_elem(data)?;
                    *self.state__ = S::QNameElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::UriElem(Some(deserializer)));
                    *self.state__ = S::QNameElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_q_name_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Token>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::QNameElem(None));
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
                    self.store_q_name_elem(data)?;
                    *self.state__ = S::Replaced(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::QNameElem(Some(deserializer)));
                    *self.state__ = S::Replaced(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_replaced<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ReplacedStringType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Replaced(None));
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
                    self.store_replaced(data)?;
                    *self.state__ = S::Collapsed(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Replaced(Some(deserializer)));
                    *self.state__ = S::Collapsed(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_collapsed<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::CollapsedStringType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Collapsed(None));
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
                    self.store_collapsed(data)?;
                    *self.state__ = S::Code(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Collapsed(Some(deserializer)));
                    *self.state__ = S::Code(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_code<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::TokenCodeType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Code(None));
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
                    self.store_code(data)?;
                    *self.state__ = S::IsoDateElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Code(Some(deserializer)));
                    *self.state__ = S::IsoDateElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_iso_date_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::IsoDateType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::IsoDateElem(None));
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
                    self.store_iso_date_elem(data)?;
                    *self.state__ = S::TokEnum(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::IsoDateElem(Some(deserializer)));
                    *self.state__ = S::TokEnum(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_tok_enum<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::TokenEnumType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::TokEnum(None));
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
                    self.store_tok_enum(data)?;
                    *self.state__ = S::NormEnum(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TokEnum(Some(deserializer)));
                    *self.state__ = S::NormEnum(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_norm_enum<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::NormalizedEnumType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::NormEnum(None));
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
                    self.store_norm_enum(data)?;
                    *self.state__ = S::StrEnum(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::NormEnum(Some(deserializer)));
                    *self.state__ = S::StrEnum(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_str_enum<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::StringEnumType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::StrEnum(None));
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
                    self.store_str_enum(data)?;
                    *self.state__ = S::DateEnumElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::StrEnum(Some(deserializer)));
                    *self.state__ = S::DateEnumElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_date_enum_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::DateEnumType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::DateEnumElem(None));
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
                    self.store_date_enum_elem(data)?;
                    *self.state__ = S::IntEnumElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::DateEnumElem(Some(deserializer)));
                    *self.state__ = S::IntEnumElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_int_enum_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::IntEnumType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::IntEnumElem(None));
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
                    self.store_int_enum_elem(data)?;
                    *self.state__ = S::StrOrDateElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::IntEnumElem(Some(deserializer)));
                    *self.state__ = S::StrOrDateElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_str_or_date_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::StringOrDateUnionType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::LangOrStrElem(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_str_or_date_elem(data)?;
                    *self.state__ = S::LangOrStrElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::StrOrDateElem(Some(deserializer)));
                    *self.state__ = S::LangOrStrElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_lang_or_str_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::LangOrStringUnionType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::IntOrTokElem(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_lang_or_str_elem(data)?;
                    *self.state__ = S::IntOrTokElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::LangOrStrElem(Some(deserializer)));
                    *self.state__ = S::IntOrTokElem(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_int_or_tok_elem<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::IntOrTokenUnionType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::SimpleTok(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_int_or_tok_elem(data)?;
                    *self.state__ = S::SimpleTok(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::IntOrTokElem(Some(deserializer)));
                    *self.state__ = S::SimpleTok(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_simple_tok<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SimpleContentTokenType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::SimpleTok(None));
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
                    self.store_simple_tok(data)?;
                    *self.state__ = S::SimpleNorm(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::SimpleTok(Some(deserializer)));
                    *self.state__ = S::SimpleNorm(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_simple_norm<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SimpleContentNormalizedType>,
            fallback: &mut Option<RootTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RootTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::SimpleNorm(None));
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
                    self.store_simple_norm(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::SimpleNorm(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RootType> for RootTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RootType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RootType> {
            use RootTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Text(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Normalized(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_normalized(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Tok(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_tok(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Lang(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_lang(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::IdElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_id_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::NmtokenElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_nmtoken_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::NmtokensElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_nmtokens_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::IdrefsElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_idrefs_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::DateElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_date_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::UriElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_uri_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::QNameElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_q_name_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Replaced(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_replaced(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Collapsed(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_collapsed(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Code(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_code(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::IsoDateElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_iso_date_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::TokEnum(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_tok_enum(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::NormEnum(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_norm_enum(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::StrEnum(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_str_enum(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::DateEnumElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_date_enum_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::IntEnumElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_int_enum_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::StrOrDateElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_str_or_date_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::LangOrStrElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_lang_or_str_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::IntOrTokElem(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_int_or_tok_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::SimpleTok(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_tok(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::SimpleNorm(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_simple_norm(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Text(None);
                        event
                    }
                    (S::Text(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Text",
                            false,
                        )?;
                        match self.handle_text(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Normalized(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Normalized",
                            false,
                        )?;
                        match self.handle_normalized(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Tok(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Tok",
                            false,
                        )?;
                        match self.handle_tok(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Lang(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Lang",
                            false,
                        )?;
                        match self.handle_lang(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::IdElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"IdElem",
                            false,
                        )?;
                        match self.handle_id_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::NmtokenElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"NmtokenElem",
                            false,
                        )?;
                        match self.handle_nmtoken_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::NmtokensElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"NmtokensElem",
                            false,
                        )?;
                        match self.handle_nmtokens_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::IdrefsElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"IdrefsElem",
                            false,
                        )?;
                        match self.handle_idrefs_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::DateElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"DateElem",
                            false,
                        )?;
                        match self.handle_date_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::UriElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"UriElem",
                            false,
                        )?;
                        match self.handle_uri_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::QNameElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"QNameElem",
                            false,
                        )?;
                        match self.handle_q_name_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Replaced(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Replaced",
                            false,
                        )?;
                        match self.handle_replaced(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Collapsed(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Collapsed",
                            false,
                        )?;
                        match self.handle_collapsed(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Code(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Code",
                            false,
                        )?;
                        match self.handle_code(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::IsoDateElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"IsoDateElem",
                            false,
                        )?;
                        match self.handle_iso_date_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::TokEnum(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"TokEnum",
                            false,
                        )?;
                        match self.handle_tok_enum(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::NormEnum(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"NormEnum",
                            false,
                        )?;
                        match self.handle_norm_enum(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::StrEnum(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"StrEnum",
                            false,
                        )?;
                        match self.handle_str_enum(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::DateEnumElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"DateEnumElem",
                            false,
                        )?;
                        match self.handle_date_enum_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::IntEnumElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"IntEnumElem",
                            false,
                        )?;
                        match self.handle_int_enum_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::StrOrDateElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"StrOrDateElem",
                            false,
                        )?;
                        match self.handle_str_or_date_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::LangOrStrElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"LangOrStrElem",
                            false,
                        )?;
                        match self.handle_lang_or_str_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::IntOrTokElem(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"IntOrTokElem",
                            false,
                        )?;
                        match self.handle_int_or_tok_elem(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::SimpleTok(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"SimpleTok",
                            false,
                        )?;
                        match self.handle_simple_tok(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::SimpleNorm(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"SimpleNorm",
                            false,
                        )?;
                        match self.handle_simple_norm(helper, output, &mut fallback)? {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::RootType, Error> {
            let state = replace(&mut *self.state__, RootTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::RootType {
                text_attr: self.text_attr,
                normalized_attr: self.normalized_attr,
                tok_attr: self.tok_attr,
                id_attr: self.id_attr,
                nmtoken_attr: self.nmtoken_attr,
                date_attr: self.date_attr,
                uri_attr: self.uri_attr,
                qname_attr: self.qname_attr,
                tok_enum_attr: self.tok_enum_attr,
                tok_enum_default: self.tok_enum_default,
                tok_default: self.tok_default,
                norm_default: self.norm_default,
                text: helper.finish_element("Text", self.text)?,
                normalized: helper.finish_element("Normalized", self.normalized)?,
                tok: helper.finish_element("Tok", self.tok)?,
                lang: helper.finish_element("Lang", self.lang)?,
                id_elem: helper.finish_element("IdElem", self.id_elem)?,
                nmtoken_elem: helper.finish_element("NmtokenElem", self.nmtoken_elem)?,
                nmtokens_elem: helper.finish_element("NmtokensElem", self.nmtokens_elem)?,
                idrefs_elem: helper.finish_element("IdrefsElem", self.idrefs_elem)?,
                date_elem: helper.finish_element("DateElem", self.date_elem)?,
                uri_elem: helper.finish_element("UriElem", self.uri_elem)?,
                q_name_elem: helper.finish_element("QNameElem", self.q_name_elem)?,
                replaced: helper.finish_element("Replaced", self.replaced)?,
                collapsed: helper.finish_element("Collapsed", self.collapsed)?,
                code: helper.finish_element("Code", self.code)?,
                iso_date_elem: helper.finish_element("IsoDateElem", self.iso_date_elem)?,
                tok_enum: helper.finish_element("TokEnum", self.tok_enum)?,
                norm_enum: helper.finish_element("NormEnum", self.norm_enum)?,
                str_enum: helper.finish_element("StrEnum", self.str_enum)?,
                date_enum_elem: helper.finish_element("DateEnumElem", self.date_enum_elem)?,
                int_enum_elem: helper.finish_element("IntEnumElem", self.int_enum_elem)?,
                str_or_date_elem: self.str_or_date_elem,
                lang_or_str_elem: self.lang_or_str_elem,
                int_or_tok_elem: self.int_or_tok_elem,
                simple_tok: helper.finish_element("SimpleTok", self.simple_tok)?,
                simple_norm: helper.finish_element("SimpleNorm", self.simple_norm)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SimpleContentTokenTypeDeserializer {
        code: Token,
        content: Option<Token>,
        state__: Box<SimpleContentTokenTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SimpleContentTokenTypeDeserializerState {
        Init__,
        Content__(<Token as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl SimpleContentTokenTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut code: Option<Token> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"code")
                ) {
                    helper.read_attrib(&mut code, b"code", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                code: code.ok_or_else(|| ErrorKind::MissingAttribute("code".into()))?,
                content: None,
                state__: Box::new(SimpleContentTokenTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SimpleContentTokenTypeDeserializerState,
        ) -> Result<(), Error> {
            if let SimpleContentTokenTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: Token) -> Result<(), Error> {
            if self.content.is_some() {
                Err(ErrorKind::DuplicateContent)?;
            }
            self.content = Some(value);
            Ok(())
        }
        fn handle_content<'de>(
            mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Token>,
        ) -> DeserializerResult<'de, super::SimpleContentTokenType> {
            use SimpleContentTokenTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            match artifact {
                DeserializerArtifact::None => Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::None,
                    event,
                    allow_any,
                }),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    let data = self.finish(helper)?;
                    Ok(DeserializerOutput {
                        artifact: DeserializerArtifact::Data(data),
                        event,
                        allow_any,
                    })
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Content__(deserializer);
                    Ok(DeserializerOutput {
                        artifact: DeserializerArtifact::Deserializer(self),
                        event,
                        allow_any,
                    })
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SimpleContentTokenType> for SimpleContentTokenTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleContentTokenType> {
            let (Event::Start(x) | Event::Empty(x)) = &event else {
                return Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::None,
                    event: DeserializerEvent::Break(event),
                    allow_any: false,
                });
            };
            Self::from_bytes_start(helper, x)?.next(helper, event)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleContentTokenType> {
            use SimpleContentTokenTypeDeserializerState as S;
            match replace(&mut *self.state__, S::Unknown__) {
                S::Unknown__ => unreachable!(),
                S::Init__ => {
                    let output = ContentDeserializer::init(helper, event)?;
                    self.handle_content(helper, output)
                }
                S::Content__(deserializer) => {
                    let output = deserializer.next(helper, event)?;
                    self.handle_content(helper, output)
                }
            }
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::SimpleContentTokenType, Error> {
            let state = replace(
                &mut *self.state__,
                SimpleContentTokenTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SimpleContentTokenType {
                code: self.code,
                content: helper.finish_content(self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SimpleContentNormalizedTypeDeserializer {
        label: NormalizedString,
        content: Option<NormalizedString>,
        state__: Box<SimpleContentNormalizedTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SimpleContentNormalizedTypeDeserializerState {
        Init__,
        Content__(<NormalizedString as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl SimpleContentNormalizedTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut label: Option<NormalizedString> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"label")
                ) {
                    helper.read_attrib(&mut label, b"label", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                label: label.ok_or_else(|| ErrorKind::MissingAttribute("label".into()))?,
                content: None,
                state__: Box::new(SimpleContentNormalizedTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SimpleContentNormalizedTypeDeserializerState,
        ) -> Result<(), Error> {
            if let SimpleContentNormalizedTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: NormalizedString) -> Result<(), Error> {
            if self.content.is_some() {
                Err(ErrorKind::DuplicateContent)?;
            }
            self.content = Some(value);
            Ok(())
        }
        fn handle_content<'de>(
            mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, NormalizedString>,
        ) -> DeserializerResult<'de, super::SimpleContentNormalizedType> {
            use SimpleContentNormalizedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            match artifact {
                DeserializerArtifact::None => Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::None,
                    event,
                    allow_any,
                }),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    let data = self.finish(helper)?;
                    Ok(DeserializerOutput {
                        artifact: DeserializerArtifact::Data(data),
                        event,
                        allow_any,
                    })
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Content__(deserializer);
                    Ok(DeserializerOutput {
                        artifact: DeserializerArtifact::Deserializer(self),
                        event,
                        allow_any,
                    })
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SimpleContentNormalizedType>
        for SimpleContentNormalizedTypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleContentNormalizedType> {
            let (Event::Start(x) | Event::Empty(x)) = &event else {
                return Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::None,
                    event: DeserializerEvent::Break(event),
                    allow_any: false,
                });
            };
            Self::from_bytes_start(helper, x)?.next(helper, event)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SimpleContentNormalizedType> {
            use SimpleContentNormalizedTypeDeserializerState as S;
            match replace(&mut *self.state__, S::Unknown__) {
                S::Unknown__ => unreachable!(),
                S::Init__ => {
                    let output = ContentDeserializer::init(helper, event)?;
                    self.handle_content(helper, output)
                }
                S::Content__(deserializer) => {
                    let output = deserializer.next(helper, event)?;
                    self.handle_content(helper, output)
                }
            }
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::SimpleContentNormalizedType, Error> {
            let state = replace(
                &mut *self.state__,
                SimpleContentNormalizedTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SimpleContentNormalizedType {
                label: self.label,
                content: helper.finish_content(self.content)?,
            })
        }
    }
}
pub mod quick_xml_serialize {
    use xsd_parser_runtime::{
        quick_xml::{
            BytesEnd, BytesStart, ElementNamespace, Error, Event, IterSerializer, SerializeHelper,
            Serializer, WithSerializer,
        },
        xml::{NormalizedString, Token},
    };
    #[derive(Debug)]
    pub struct RootTypeSerializer<'ser> {
        pub(super) value: &'ser super::RootType,
        pub(super) state: Box<RootTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum RootTypeSerializerState<'ser> {
        Init__,
        Text(<String as WithSerializer>::Serializer<'ser>),
        Normalized(<NormalizedString as WithSerializer>::Serializer<'ser>),
        Tok(<Token as WithSerializer>::Serializer<'ser>),
        Lang(<Token as WithSerializer>::Serializer<'ser>),
        IdElem(<Token as WithSerializer>::Serializer<'ser>),
        NmtokenElem(<Token as WithSerializer>::Serializer<'ser>),
        NmtokensElem(<super::NmtokensType as WithSerializer>::Serializer<'ser>),
        IdrefsElem(<super::IdrefsType as WithSerializer>::Serializer<'ser>),
        DateElem(<Token as WithSerializer>::Serializer<'ser>),
        UriElem(<Token as WithSerializer>::Serializer<'ser>),
        QNameElem(<Token as WithSerializer>::Serializer<'ser>),
        Replaced(<super::ReplacedStringType as WithSerializer>::Serializer<'ser>),
        Collapsed(<super::CollapsedStringType as WithSerializer>::Serializer<'ser>),
        Code(<super::TokenCodeType as WithSerializer>::Serializer<'ser>),
        IsoDateElem(<super::IsoDateType as WithSerializer>::Serializer<'ser>),
        TokEnum(<super::TokenEnumType as WithSerializer>::Serializer<'ser>),
        NormEnum(<super::NormalizedEnumType as WithSerializer>::Serializer<'ser>),
        StrEnum(<super::StringEnumType as WithSerializer>::Serializer<'ser>),
        DateEnumElem(<super::DateEnumType as WithSerializer>::Serializer<'ser>),
        IntEnumElem(<super::IntEnumType as WithSerializer>::Serializer<'ser>),
        StrOrDateElem(
            IterSerializer<
                'ser,
                Option<&'ser super::StringOrDateUnionType>,
                super::StringOrDateUnionType,
            >,
        ),
        LangOrStrElem(
            IterSerializer<
                'ser,
                Option<&'ser super::LangOrStringUnionType>,
                super::LangOrStringUnionType,
            >,
        ),
        IntOrTokElem(
            IterSerializer<
                'ser,
                Option<&'ser super::IntOrTokenUnionType>,
                super::IntOrTokenUnionType,
            >,
        ),
        SimpleTok(<super::SimpleContentTokenType as WithSerializer>::Serializer<'ser>),
        SimpleNorm(<super::SimpleContentNormalizedType as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> RootTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    RootTypeSerializerState::Init__ => {
                        *self.state = RootTypeSerializerState::Text(
                            WithSerializer::serializer_with_namespace(
                                &self.value.text,
                                Some("tns:Text"),
                                ElementNamespace::Namespace(super::NS_TNS),
                                false,
                            )?,
                        );
                        let namespace = if self.is_root {
                            ElementNamespace::Namespace(super::NS_TNS)
                        } else {
                            self.namespace.clone()
                        };
                        self.name = helper.element_name(self.name, &namespace);
                        let mut bytes = BytesStart::new(self.name);
                        helper.begin_ns_scope();
                        helper.write_xmlns_for_element(&mut bytes, self.name, &namespace);
                        if self.is_root {
                            helper.write_default_namespace(&mut bytes, self.name, &namespace);
                        }
                        if self.is_root {
                            helper.write_xmlns_unless_default(
                                &mut bytes,
                                Some(&super::PREFIX_TNS),
                                &super::NS_TNS,
                            );
                        }
                        helper.write_attrib(&mut bytes, "textAttr", &self.value.text_attr)?;
                        helper.write_attrib(
                            &mut bytes,
                            "normalizedAttr",
                            &self.value.normalized_attr,
                        )?;
                        helper.write_attrib(&mut bytes, "tokAttr", &self.value.tok_attr)?;
                        helper.write_attrib(&mut bytes, "idAttr", &self.value.id_attr)?;
                        helper.write_attrib(&mut bytes, "nmtokenAttr", &self.value.nmtoken_attr)?;
                        helper.write_attrib(&mut bytes, "dateAttr", &self.value.date_attr)?;
                        helper.write_attrib(&mut bytes, "uriAttr", &self.value.uri_attr)?;
                        helper.write_attrib(&mut bytes, "qnameAttr", &self.value.qname_attr)?;
                        helper.write_attrib(
                            &mut bytes,
                            "tokEnumAttr",
                            &self.value.tok_enum_attr,
                        )?;
                        helper.write_attrib(
                            &mut bytes,
                            "tokEnumDefault",
                            &self.value.tok_enum_default,
                        )?;
                        helper.write_attrib(&mut bytes, "tokDefault", &self.value.tok_default)?;
                        helper.write_attrib(&mut bytes, "normDefault", &self.value.norm_default)?;
                        return Ok(Some(Event::Start(bytes)));
                    }
                    RootTypeSerializerState::Text(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::Normalized(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.normalized,
                                    Some("tns:Normalized"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::Normalized(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::Tok(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.tok,
                                    Some("tns:Tok"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::Tok(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::Lang(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.lang,
                                    Some("tns:Lang"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::Lang(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::IdElem(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.id_elem,
                                    Some("tns:IdElem"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::IdElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::NmtokenElem(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.nmtoken_elem,
                                    Some("tns:NmtokenElem"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::NmtokenElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::NmtokensElem(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.nmtokens_elem,
                                    Some("tns:NmtokensElem"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::NmtokensElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::IdrefsElem(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.idrefs_elem,
                                    Some("tns:IdrefsElem"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::IdrefsElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::DateElem(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.date_elem,
                                    Some("tns:DateElem"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::DateElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::UriElem(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.uri_elem,
                                    Some("tns:UriElem"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::UriElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::QNameElem(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.q_name_elem,
                                    Some("tns:QNameElem"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::QNameElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::Replaced(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.replaced,
                                    Some("tns:Replaced"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::Replaced(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::Collapsed(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.collapsed,
                                    Some("tns:Collapsed"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::Collapsed(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::Code(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.code,
                                    Some("tns:Code"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::Code(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::IsoDateElem(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.iso_date_elem,
                                    Some("tns:IsoDateElem"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::IsoDateElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::TokEnum(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.tok_enum,
                                    Some("tns:TokEnum"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::TokEnum(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::NormEnum(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.norm_enum,
                                    Some("tns:NormEnum"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::NormEnum(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::StrEnum(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.str_enum,
                                    Some("tns:StrEnum"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::StrEnum(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::DateEnumElem(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.date_enum_elem,
                                    Some("tns:DateEnumElem"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::DateEnumElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::IntEnumElem(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.int_enum_elem,
                                    Some("tns:IntEnumElem"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::IntEnumElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::StrOrDateElem(
                                IterSerializer::new(
                                    self.value.str_or_date_elem.as_ref(),
                                    Some("tns:StrOrDateElem"),
                                    false,
                                )
                                .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
                            )
                        }
                    },
                    RootTypeSerializerState::StrOrDateElem(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = RootTypeSerializerState::LangOrStrElem(
                                    IterSerializer::new(
                                        self.value.lang_or_str_elem.as_ref(),
                                        Some("tns:LangOrStrElem"),
                                        false,
                                    )
                                    .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
                                )
                            }
                        }
                    }
                    RootTypeSerializerState::LangOrStrElem(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = RootTypeSerializerState::IntOrTokElem(
                                    IterSerializer::new(
                                        self.value.int_or_tok_elem.as_ref(),
                                        Some("tns:IntOrTokElem"),
                                        false,
                                    )
                                    .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
                                )
                            }
                        }
                    }
                    RootTypeSerializerState::IntOrTokElem(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::SimpleTok(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.simple_tok,
                                    Some("tns:SimpleTok"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::SimpleTok(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = RootTypeSerializerState::SimpleNorm(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.simple_norm,
                                    Some("tns:SimpleNorm"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    RootTypeSerializerState::SimpleNorm(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = RootTypeSerializerState::End__,
                    },
                    RootTypeSerializerState::End__ => {
                        *self.state = RootTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    RootTypeSerializerState::Done__ => return Ok(None),
                    RootTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for RootTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = RootTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct SimpleContentTokenTypeSerializer<'ser> {
        pub(super) value: &'ser super::SimpleContentTokenType,
        pub(super) state: Box<SimpleContentTokenTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum SimpleContentTokenTypeSerializerState<'ser> {
        Init__,
        Content__(<Token as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> SimpleContentTokenTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    SimpleContentTokenTypeSerializerState::Init__ => {
                        *self.state = SimpleContentTokenTypeSerializerState::Content__(
                            WithSerializer::serializer(&self.value.content, None, false)?,
                        );
                        let namespace = if self.is_root {
                            ElementNamespace::Namespace(super::NS_TNS)
                        } else {
                            self.namespace.clone()
                        };
                        self.name = helper.element_name(self.name, &namespace);
                        let mut bytes = BytesStart::new(self.name);
                        helper.begin_ns_scope();
                        helper.write_xmlns_for_element(&mut bytes, self.name, &namespace);
                        if self.is_root {
                            helper.write_default_namespace(&mut bytes, self.name, &namespace);
                        }
                        if self.is_root {
                            helper.write_xmlns_unless_default(
                                &mut bytes,
                                Some(&super::PREFIX_TNS),
                                &super::NS_TNS,
                            );
                        }
                        helper.write_attrib(&mut bytes, "code", &self.value.code)?;
                        return Ok(Some(Event::Start(bytes)));
                    }
                    SimpleContentTokenTypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = SimpleContentTokenTypeSerializerState::End__,
                        }
                    }
                    SimpleContentTokenTypeSerializerState::End__ => {
                        *self.state = SimpleContentTokenTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    SimpleContentTokenTypeSerializerState::Done__ => return Ok(None),
                    SimpleContentTokenTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for SimpleContentTokenTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = SimpleContentTokenTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct SimpleContentNormalizedTypeSerializer<'ser> {
        pub(super) value: &'ser super::SimpleContentNormalizedType,
        pub(super) state: Box<SimpleContentNormalizedTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum SimpleContentNormalizedTypeSerializerState<'ser> {
        Init__,
        Content__(<NormalizedString as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> SimpleContentNormalizedTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    SimpleContentNormalizedTypeSerializerState::Init__ => {
                        *self.state = SimpleContentNormalizedTypeSerializerState::Content__(
                            WithSerializer::serializer(&self.value.content, None, false)?,
                        );
                        let namespace = if self.is_root {
                            ElementNamespace::Namespace(super::NS_TNS)
                        } else {
                            self.namespace.clone()
                        };
                        self.name = helper.element_name(self.name, &namespace);
                        let mut bytes = BytesStart::new(self.name);
                        helper.begin_ns_scope();
                        helper.write_xmlns_for_element(&mut bytes, self.name, &namespace);
                        if self.is_root {
                            helper.write_default_namespace(&mut bytes, self.name, &namespace);
                        }
                        if self.is_root {
                            helper.write_xmlns_unless_default(
                                &mut bytes,
                                Some(&super::PREFIX_TNS),
                                &super::NS_TNS,
                            );
                        }
                        helper.write_attrib(&mut bytes, "label", &self.value.label)?;
                        return Ok(Some(Event::Start(bytes)));
                    }
                    SimpleContentNormalizedTypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = SimpleContentNormalizedTypeSerializerState::End__,
                        }
                    }
                    SimpleContentNormalizedTypeSerializerState::End__ => {
                        *self.state = SimpleContentNormalizedTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    SimpleContentNormalizedTypeSerializerState::Done__ => return Ok(None),
                    SimpleContentNormalizedTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for SimpleContentNormalizedTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = SimpleContentNormalizedTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
}
