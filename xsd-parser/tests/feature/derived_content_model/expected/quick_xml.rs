use std::borrow::Cow;
use xsd_parser_runtime::{
    misc::{Namespace, NamespacePrefix},
    quick_xml::{
        DeserializeBytes, DeserializeHelper, ElementNamespace, Error, RootNames, SerializeBytes,
        SerializeHelper, WithDeserializer, WithDeserializerFromBytes, WithSerializeToBytes,
        WithSerializer,
    },
    xml::{Base64String, HexString, NormalizedString, Token},
};
pub const NS_XS: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema");
pub const NS_XML: Namespace = Namespace::new_const(b"http://www.w3.org/XML/1998/namespace");
pub const NS_XSI: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema-instance");
pub const NS_TNS: Namespace = Namespace::new_const(b"http://example.com");
pub const PREFIX_XS: NamespacePrefix = NamespacePrefix::new_const(b"xs");
pub const PREFIX_XML: NamespacePrefix = NamespacePrefix::new_const(b"xml");
pub const PREFIX_XSI: NamespacePrefix = NamespacePrefix::new_const(b"xsi");
pub const PREFIX_TNS: NamespacePrefix = NamespacePrefix::new_const(b"tns");
#[derive(Debug, Default)]
pub struct EntitiesType(pub Vec<EntityType>);
impl SerializeBytes for EntitiesType {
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
impl WithSerializeToBytes for EntitiesType {}
impl DeserializeBytes for EntitiesType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(helper.deserialize_list(bytes)?))
    }
}
impl WithDeserializerFromBytes for EntitiesType {}
pub type EntityType = Token;
pub type IdType = Token;
pub type IdrefType = Token;
#[derive(Debug, Default)]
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
pub type NcNameType = Token;
pub type NmtokenType = Token;
#[derive(Debug, Default)]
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
pub type NotationType = Token;
pub type NameType = Token;
pub type QNameType = Token;
pub type AnySimpleType = String;
#[derive(Debug)]
pub struct AnyType;
impl WithSerializer for AnyType {
    type Serializer<'x> = quick_xml_serialize::AnyTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::AnyTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::AnyTypeSerializerState::Init__),
            name: name.unwrap_or("anyType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for AnyType {
    type Deserializer = quick_xml_deserialize::AnyTypeDeserializer;
}
pub type AnyUriType = Token;
pub type Base64BinaryType = Base64String;
pub type BooleanType = bool;
pub type ByteType = i8;
pub type DateType = Token;
pub type DateTimeType = Token;
pub type DecimalType = f64;
pub type DoubleType = f64;
pub type DurationType = Token;
pub type FloatType = f32;
pub type GDayType = Token;
pub type GMonthType = Token;
pub type GMonthDayType = Token;
pub type GYearType = Token;
pub type GYearMonthType = Token;
pub type HexBinaryType = HexString;
pub type IntType = i32;
pub type IntegerType = i32;
pub type LanguageType = Token;
pub type LongType = i64;
pub type NegativeIntegerType = isize;
pub type NonNegativeIntegerType = usize;
pub type NonPositiveIntegerType = isize;
pub type NormalizedStringType = NormalizedString;
pub type PositiveIntegerType = usize;
pub type ShortType = i16;
pub type StringType = String;
pub type TimeType = Token;
pub type TokenType = Token;
pub type UnsignedByteType = u8;
pub type UnsignedIntType = u32;
pub type UnsignedLongType = u64;
pub type UnsignedShortType = u16;
#[derive(Debug)]
pub struct AllBaseType {
    pub x: i32,
    pub y: Option<i32>,
}
impl WithSerializer for AllBaseType {
    type Serializer<'x> = quick_xml_serialize::AllBaseTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::AllBaseTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::AllBaseTypeSerializerState::Init__),
            name: name.unwrap_or("tns:AllBaseType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for AllBaseType {
    type Deserializer = quick_xml_deserialize::AllBaseTypeDeserializer;
}
pub type AllExtended = AllExtendedType;
#[derive(Debug)]
pub struct AllExtendedType {
    pub x: i32,
    pub y: Option<i32>,
    pub z: i32,
}
impl WithSerializer for AllExtendedType {
    type Serializer<'x> = quick_xml_serialize::AllExtendedTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::AllExtendedTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::AllExtendedTypeSerializerState::Init__),
            name: name.unwrap_or("tns:AllExtendedType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for AllExtendedType {
    type Deserializer = quick_xml_deserialize::AllExtendedTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"AllExtended")];
}
#[derive(Debug)]
pub struct ChoiceBaseType {
    pub content: ChoiceBaseTypeContent,
}
#[derive(Debug)]
pub enum ChoiceBaseTypeContent {
    A(String),
    B(String),
}
impl WithSerializer for ChoiceBaseType {
    type Serializer<'x> = quick_xml_serialize::ChoiceBaseTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ChoiceBaseTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceBaseTypeSerializerState::Init__),
            name: name.unwrap_or("tns:ChoiceBaseType"),
            namespace,
            is_root,
        })
    }
}
impl WithSerializer for ChoiceBaseTypeContent {
    type Serializer<'x> = quick_xml_serialize::ChoiceBaseTypeContentSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(quick_xml_serialize::ChoiceBaseTypeContentSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceBaseTypeContentSerializerState::Init__),
        })
    }
}
impl WithDeserializer for ChoiceBaseType {
    type Deserializer = quick_xml_deserialize::ChoiceBaseTypeDeserializer;
}
impl WithDeserializer for ChoiceBaseTypeContent {
    type Deserializer = quick_xml_deserialize::ChoiceBaseTypeContentDeserializer;
}
pub type ChoiceChoice = ChoiceChoiceType;
#[derive(Debug)]
pub struct ChoiceChoiceType {
    pub content10: ChoiceChoiceContent8Type,
    pub content9: ChoiceChoiceContent9Type,
}
impl WithSerializer for ChoiceChoiceType {
    type Serializer<'x> = quick_xml_serialize::ChoiceChoiceTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ChoiceChoiceTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceChoiceTypeSerializerState::Init__),
            name: name.unwrap_or("tns:ChoiceChoiceType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for ChoiceChoiceType {
    type Deserializer = quick_xml_deserialize::ChoiceChoiceTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"ChoiceChoice")];
}
pub type ChoiceEmpty = ChoiceEmptyType;
#[derive(Debug)]
pub struct ChoiceEmptyType {
    pub id: Option<String>,
    pub content: ChoiceEmptyTypeContent,
}
#[derive(Debug)]
pub enum ChoiceEmptyTypeContent {
    A(String),
    B(String),
}
impl WithSerializer for ChoiceEmptyType {
    type Serializer<'x> = quick_xml_serialize::ChoiceEmptyTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ChoiceEmptyTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceEmptyTypeSerializerState::Init__),
            name: name.unwrap_or("tns:ChoiceEmptyType"),
            namespace,
            is_root,
        })
    }
}
impl WithSerializer for ChoiceEmptyTypeContent {
    type Serializer<'x> = quick_xml_serialize::ChoiceEmptyTypeContentSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(quick_xml_serialize::ChoiceEmptyTypeContentSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceEmptyTypeContentSerializerState::Init__),
        })
    }
}
impl WithDeserializer for ChoiceEmptyType {
    type Deserializer = quick_xml_deserialize::ChoiceEmptyTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"ChoiceEmpty")];
}
impl WithDeserializer for ChoiceEmptyTypeContent {
    type Deserializer = quick_xml_deserialize::ChoiceEmptyTypeContentDeserializer;
}
pub type ChoiceExtended = ChoiceExtendedType;
#[derive(Debug)]
pub struct ChoiceExtendedType {
    pub content4: ChoiceExtendedContent2Type,
    pub c: String,
}
impl WithSerializer for ChoiceExtendedType {
    type Serializer<'x> = quick_xml_serialize::ChoiceExtendedTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ChoiceExtendedTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceExtendedTypeSerializerState::Init__),
            name: name.unwrap_or("tns:ChoiceExtendedType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for ChoiceExtendedType {
    type Deserializer = quick_xml_deserialize::ChoiceExtendedTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"ChoiceExtended")];
}
pub type ChoiceRestricted = ChoiceRestrictedType;
#[derive(Debug)]
pub struct ChoiceRestrictedType {
    pub content: ChoiceRestrictedTypeContent,
}
#[derive(Debug)]
pub enum ChoiceRestrictedTypeContent {
    A(String),
}
impl WithSerializer for ChoiceRestrictedType {
    type Serializer<'x> = quick_xml_serialize::ChoiceRestrictedTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ChoiceRestrictedTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceRestrictedTypeSerializerState::Init__),
            name: name.unwrap_or("tns:ChoiceRestrictedType"),
            namespace,
            is_root,
        })
    }
}
impl WithSerializer for ChoiceRestrictedTypeContent {
    type Serializer<'x> = quick_xml_serialize::ChoiceRestrictedTypeContentSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(quick_xml_serialize::ChoiceRestrictedTypeContentSerializer {
            value: self,
            state: Box::new(
                quick_xml_serialize::ChoiceRestrictedTypeContentSerializerState::Init__,
            ),
        })
    }
}
impl WithDeserializer for ChoiceRestrictedType {
    type Deserializer = quick_xml_deserialize::ChoiceRestrictedTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"ChoiceRestricted")];
}
impl WithDeserializer for ChoiceRestrictedTypeContent {
    type Deserializer = quick_xml_deserialize::ChoiceRestrictedTypeContentDeserializer;
}
pub type ChoiceTwice = ChoiceTwiceType;
#[derive(Debug)]
pub struct ChoiceTwiceType {
    pub content4: ChoiceExtendedContent2Type,
    pub c: String,
    pub d: String,
}
impl WithSerializer for ChoiceTwiceType {
    type Serializer<'x> = quick_xml_serialize::ChoiceTwiceTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ChoiceTwiceTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceTwiceTypeSerializerState::Init__),
            name: name.unwrap_or("tns:ChoiceTwiceType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for ChoiceTwiceType {
    type Deserializer = quick_xml_deserialize::ChoiceTwiceTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"ChoiceTwice")];
}
#[derive(Debug)]
pub struct GroupBaseType {
    pub content: GroupBaseTypeContent,
}
#[derive(Debug)]
pub enum GroupBaseTypeContent {
    A(String),
    B(String),
}
impl WithSerializer for GroupBaseType {
    type Serializer<'x> = quick_xml_serialize::GroupBaseTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::GroupBaseTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::GroupBaseTypeSerializerState::Init__),
            name: name.unwrap_or("tns:GroupBaseType"),
            namespace,
            is_root,
        })
    }
}
impl WithSerializer for GroupBaseTypeContent {
    type Serializer<'x> = quick_xml_serialize::GroupBaseTypeContentSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(quick_xml_serialize::GroupBaseTypeContentSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::GroupBaseTypeContentSerializerState::Init__),
        })
    }
}
impl WithDeserializer for GroupBaseType {
    type Deserializer = quick_xml_deserialize::GroupBaseTypeDeserializer;
}
impl WithDeserializer for GroupBaseTypeContent {
    type Deserializer = quick_xml_deserialize::GroupBaseTypeContentDeserializer;
}
pub type GroupExtended = GroupExtendedType;
#[derive(Debug)]
pub struct GroupExtendedType {
    pub content26: GroupExtendedContent25Type,
    pub sequence_group: Option<GroupExtendedSequenceGroupType>,
}
impl WithSerializer for GroupExtendedType {
    type Serializer<'x> = quick_xml_serialize::GroupExtendedTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::GroupExtendedTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::GroupExtendedTypeSerializerState::Init__),
            name: name.unwrap_or("tns:GroupExtendedType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for GroupExtendedType {
    type Deserializer = quick_xml_deserialize::GroupExtendedTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"GroupExtended")];
}
#[derive(Debug)]
pub struct RepeatBaseType {
    pub content: Vec<RepeatBaseTypeContent>,
}
#[derive(Debug)]
pub struct RepeatBaseTypeContent {
    pub a: i32,
    pub b: i32,
}
impl WithSerializer for RepeatBaseType {
    type Serializer<'x> = quick_xml_serialize::RepeatBaseTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::RepeatBaseTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::RepeatBaseTypeSerializerState::Init__),
            name: name.unwrap_or("tns:RepeatBaseType"),
            namespace,
            is_root,
        })
    }
}
impl WithSerializer for RepeatBaseTypeContent {
    type Serializer<'x> = quick_xml_serialize::RepeatBaseTypeContentSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(quick_xml_serialize::RepeatBaseTypeContentSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::RepeatBaseTypeContentSerializerState::Init__),
        })
    }
}
impl WithDeserializer for RepeatBaseType {
    type Deserializer = quick_xml_deserialize::RepeatBaseTypeDeserializer;
}
impl WithDeserializer for RepeatBaseTypeContent {
    type Deserializer = quick_xml_deserialize::RepeatBaseTypeContentDeserializer;
}
pub type RepeatExtended = RepeatExtendedType;
#[derive(Debug)]
pub struct RepeatExtendedType {
    pub content23: Vec<RepeatExtendedContent21Type>,
    pub c: i32,
}
impl WithSerializer for RepeatExtendedType {
    type Serializer<'x> = quick_xml_serialize::RepeatExtendedTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::RepeatExtendedTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::RepeatExtendedTypeSerializerState::Init__),
            name: name.unwrap_or("tns:RepeatExtendedType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for RepeatExtendedType {
    type Deserializer = quick_xml_deserialize::RepeatExtendedTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"RepeatExtended")];
}
#[derive(Debug)]
pub struct SequenceBaseType {
    pub id: Option<String>,
    pub x: i32,
    pub y: Option<i32>,
    pub z: Vec<i32>,
}
impl WithSerializer for SequenceBaseType {
    type Serializer<'x> = quick_xml_serialize::SequenceBaseTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::SequenceBaseTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::SequenceBaseTypeSerializerState::Init__),
            name: name.unwrap_or("tns:SequenceBaseType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for SequenceBaseType {
    type Deserializer = quick_xml_deserialize::SequenceBaseTypeDeserializer;
}
pub type SequenceExtended = SequenceExtendedType;
#[derive(Debug)]
pub struct SequenceExtendedType {
    pub id: Option<String>,
    pub x: i32,
    pub y: Option<i32>,
    pub z: Vec<i32>,
    pub content17: Vec<SequenceExtendedContent17Type>,
}
impl WithSerializer for SequenceExtendedType {
    type Serializer<'x> = quick_xml_serialize::SequenceExtendedTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::SequenceExtendedTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::SequenceExtendedTypeSerializerState::Init__),
            name: name.unwrap_or("tns:SequenceExtendedType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for SequenceExtendedType {
    type Deserializer = quick_xml_deserialize::SequenceExtendedTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"SequenceExtended")];
}
pub type SequenceRestricted = SequenceRestrictedType;
pub type SequenceRestrictedEmpty = SequenceRestrictedEmptyType;
#[derive(Debug)]
pub struct SequenceRestrictedEmptyType {
    pub id: Option<String>,
}
impl WithSerializer for SequenceRestrictedEmptyType {
    type Serializer<'x> = quick_xml_serialize::SequenceRestrictedEmptyTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::SequenceRestrictedEmptyTypeSerializer {
            value: self,
            state: Box::new(
                quick_xml_serialize::SequenceRestrictedEmptyTypeSerializerState::Init__,
            ),
            name: name.unwrap_or("tns:SequenceRestrictedEmptyType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for SequenceRestrictedEmptyType {
    type Deserializer = quick_xml_deserialize::SequenceRestrictedEmptyTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"SequenceRestrictedEmpty")];
}
#[derive(Debug)]
pub struct SequenceRestrictedType {
    pub id: Option<String>,
    pub x: i32,
    pub content19: SequenceRestrictedContent19Type,
}
impl WithSerializer for SequenceRestrictedType {
    type Serializer<'x> = quick_xml_serialize::SequenceRestrictedTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::SequenceRestrictedTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::SequenceRestrictedTypeSerializerState::Init__),
            name: name.unwrap_or("tns:SequenceRestrictedType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for SequenceRestrictedType {
    type Deserializer = quick_xml_deserialize::SequenceRestrictedTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"SequenceRestricted")];
}
#[derive(Debug)]
pub struct ChoiceChoiceContent8Type {
    pub content: ChoiceChoiceContent8TypeContent,
}
#[derive(Debug)]
pub enum ChoiceChoiceContent8TypeContent {
    A(String),
    B(String),
}
impl WithSerializer for ChoiceChoiceContent8Type {
    type Serializer<'x> = quick_xml_serialize::ChoiceChoiceContent8TypeSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(quick_xml_serialize::ChoiceChoiceContent8TypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceChoiceContent8TypeSerializerState::Init__),
        })
    }
}
impl WithSerializer for ChoiceChoiceContent8TypeContent {
    type Serializer<'x> = quick_xml_serialize::ChoiceChoiceContent8TypeContentSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(
            quick_xml_serialize::ChoiceChoiceContent8TypeContentSerializer {
                value: self,
                state: Box::new(
                    quick_xml_serialize::ChoiceChoiceContent8TypeContentSerializerState::Init__,
                ),
            },
        )
    }
}
impl WithDeserializer for ChoiceChoiceContent8Type {
    type Deserializer = quick_xml_deserialize::ChoiceChoiceContent8TypeDeserializer;
}
impl WithDeserializer for ChoiceChoiceContent8TypeContent {
    type Deserializer = quick_xml_deserialize::ChoiceChoiceContent8TypeContentDeserializer;
}
#[derive(Debug)]
pub struct ChoiceChoiceContent9Type {
    pub content: ChoiceChoiceContent9TypeContent,
}
#[derive(Debug)]
pub enum ChoiceChoiceContent9TypeContent {
    C(String),
    D(String),
}
impl WithSerializer for ChoiceChoiceContent9Type {
    type Serializer<'x> = quick_xml_serialize::ChoiceChoiceContent9TypeSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(quick_xml_serialize::ChoiceChoiceContent9TypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceChoiceContent9TypeSerializerState::Init__),
        })
    }
}
impl WithSerializer for ChoiceChoiceContent9TypeContent {
    type Serializer<'x> = quick_xml_serialize::ChoiceChoiceContent9TypeContentSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(
            quick_xml_serialize::ChoiceChoiceContent9TypeContentSerializer {
                value: self,
                state: Box::new(
                    quick_xml_serialize::ChoiceChoiceContent9TypeContentSerializerState::Init__,
                ),
            },
        )
    }
}
impl WithDeserializer for ChoiceChoiceContent9Type {
    type Deserializer = quick_xml_deserialize::ChoiceChoiceContent9TypeDeserializer;
}
impl WithDeserializer for ChoiceChoiceContent9TypeContent {
    type Deserializer = quick_xml_deserialize::ChoiceChoiceContent9TypeContentDeserializer;
}
#[derive(Debug)]
pub struct ChoiceExtendedContent2Type {
    pub content: ChoiceExtendedContent2TypeContent,
}
#[derive(Debug)]
pub enum ChoiceExtendedContent2TypeContent {
    A(String),
    B(String),
}
impl WithSerializer for ChoiceExtendedContent2Type {
    type Serializer<'x> = quick_xml_serialize::ChoiceExtendedContent2TypeSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(quick_xml_serialize::ChoiceExtendedContent2TypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceExtendedContent2TypeSerializerState::Init__),
        })
    }
}
impl WithSerializer for ChoiceExtendedContent2TypeContent {
    type Serializer<'x> = quick_xml_serialize::ChoiceExtendedContent2TypeContentSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(
            quick_xml_serialize::ChoiceExtendedContent2TypeContentSerializer {
                value: self,
                state: Box::new(
                    quick_xml_serialize::ChoiceExtendedContent2TypeContentSerializerState::Init__,
                ),
            },
        )
    }
}
impl WithDeserializer for ChoiceExtendedContent2Type {
    type Deserializer = quick_xml_deserialize::ChoiceExtendedContent2TypeDeserializer;
}
impl WithDeserializer for ChoiceExtendedContent2TypeContent {
    type Deserializer = quick_xml_deserialize::ChoiceExtendedContent2TypeContentDeserializer;
}
#[derive(Debug)]
pub struct GroupExtendedContent25Type {
    pub content: GroupExtendedContent25TypeContent,
}
#[derive(Debug)]
pub enum GroupExtendedContent25TypeContent {
    A(String),
    B(String),
}
impl WithSerializer for GroupExtendedContent25Type {
    type Serializer<'x> = quick_xml_serialize::GroupExtendedContent25TypeSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(quick_xml_serialize::GroupExtendedContent25TypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::GroupExtendedContent25TypeSerializerState::Init__),
        })
    }
}
impl WithSerializer for GroupExtendedContent25TypeContent {
    type Serializer<'x> = quick_xml_serialize::GroupExtendedContent25TypeContentSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(
            quick_xml_serialize::GroupExtendedContent25TypeContentSerializer {
                value: self,
                state: Box::new(
                    quick_xml_serialize::GroupExtendedContent25TypeContentSerializerState::Init__,
                ),
            },
        )
    }
}
impl WithDeserializer for GroupExtendedContent25Type {
    type Deserializer = quick_xml_deserialize::GroupExtendedContent25TypeDeserializer;
}
impl WithDeserializer for GroupExtendedContent25TypeContent {
    type Deserializer = quick_xml_deserialize::GroupExtendedContent25TypeContentDeserializer;
}
#[derive(Debug)]
pub struct GroupExtendedSequenceGroupType {
    pub c: String,
    pub d: String,
}
impl WithSerializer for GroupExtendedSequenceGroupType {
    type Serializer<'x> = quick_xml_serialize::GroupExtendedSequenceGroupTypeSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(
            quick_xml_serialize::GroupExtendedSequenceGroupTypeSerializer {
                value: self,
                state: Box::new(
                    quick_xml_serialize::GroupExtendedSequenceGroupTypeSerializerState::Init__,
                ),
            },
        )
    }
}
impl WithDeserializer for GroupExtendedSequenceGroupType {
    type Deserializer = quick_xml_deserialize::GroupExtendedSequenceGroupTypeDeserializer;
}
#[derive(Debug)]
pub struct RepeatExtendedContent21Type {
    pub a: i32,
    pub b: i32,
}
impl WithSerializer for RepeatExtendedContent21Type {
    type Serializer<'x> = quick_xml_serialize::RepeatExtendedContent21TypeSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(quick_xml_serialize::RepeatExtendedContent21TypeSerializer {
            value: self,
            state: Box::new(
                quick_xml_serialize::RepeatExtendedContent21TypeSerializerState::Init__,
            ),
        })
    }
}
impl WithDeserializer for RepeatExtendedContent21Type {
    type Deserializer = quick_xml_deserialize::RepeatExtendedContent21TypeDeserializer;
}
#[derive(Debug)]
pub struct SequenceExtendedContent17Type {
    pub e: i32,
}
impl WithSerializer for SequenceExtendedContent17Type {
    type Serializer<'x> = quick_xml_serialize::SequenceExtendedContent17TypeSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(
            quick_xml_serialize::SequenceExtendedContent17TypeSerializer {
                value: self,
                state: Box::new(
                    quick_xml_serialize::SequenceExtendedContent17TypeSerializerState::Init__,
                ),
            },
        )
    }
}
impl WithDeserializer for SequenceExtendedContent17Type {
    type Deserializer = quick_xml_deserialize::SequenceExtendedContent17TypeDeserializer;
}
#[derive(Debug)]
pub struct SequenceRestrictedContent19Type {
    pub z: i32,
}
impl WithSerializer for SequenceRestrictedContent19Type {
    type Serializer<'x> = quick_xml_serialize::SequenceRestrictedContent19TypeSerializer<'x>;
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
        let _name = name;
        let _namespace = namespace;
        let _is_root = is_root;
        Ok(
            quick_xml_serialize::SequenceRestrictedContent19TypeSerializer {
                value: self,
                state: Box::new(
                    quick_xml_serialize::SequenceRestrictedContent19TypeSerializerState::Init__,
                ),
            },
        )
    }
}
impl WithDeserializer for SequenceRestrictedContent19Type {
    type Deserializer = quick_xml_deserialize::SequenceRestrictedContent19TypeDeserializer;
}
pub mod quick_xml_deserialize {
    use core::mem::replace;
    use xsd_parser_runtime::quick_xml::{
        BytesStart, DeserializeHelper, Deserializer, DeserializerArtifact, DeserializerEvent,
        DeserializerOutput, DeserializerResult, ElementHandlerOutput, Error, ErrorKind, Event,
        RawByteStr, WithDeserializer,
    };
    #[derive(Debug)]
    pub struct AnyTypeDeserializer {
        state__: Box<AnyTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum AnyTypeDeserializerState {
        Init__,
        Unknown__,
    }
    impl AnyTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            Ok(Self {
                state__: Box::new(AnyTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AnyTypeDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::AnyType> for AnyTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AnyType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AnyType> {
            if let Event::End(_) = &event {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(self.finish(helper)?),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            } else if matches!(&event, Event::Text(_) | Event::CData(_)) {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::None,
                    allow_any: true,
                })
            } else {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::Break(event),
                    allow_any: true,
                })
            }
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::AnyType, Error> {
            let state = replace(&mut *self.state__, AnyTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::AnyType {})
        }
    }
    #[derive(Debug)]
    pub struct AllBaseTypeDeserializer {
        x: Option<i32>,
        y: Option<i32>,
        state__: Box<AllBaseTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum AllBaseTypeDeserializerState {
        Init__,
        Next__,
        X(<i32 as WithDeserializer>::Deserializer),
        Y(<i32 as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl AllBaseTypeDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
            fallback: &mut Option<AllBaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"x")
                ) {
                    let output = <i32 as WithDeserializer>::init(helper, event)?;
                    return self.handle_x(helper, output, &mut *fallback);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"y")
                ) {
                    let output = <i32 as WithDeserializer>::init(helper, event)?;
                    return self.handle_y(helper, output, &mut *fallback);
                }
            }
            *self.state__ = fallback
                .take()
                .unwrap_or(AllBaseTypeDeserializerState::Init__);
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                x: None,
                y: None,
                state__: Box::new(AllBaseTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AllBaseTypeDeserializerState,
        ) -> Result<(), Error> {
            use AllBaseTypeDeserializerState as S;
            match state {
                S::X(deserializer) => self.store_x(deserializer.finish(helper)?)?,
                S::Y(deserializer) => self.store_y(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_x(&mut self, value: i32) -> Result<(), Error> {
            if self.x.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"x")))?;
            }
            self.x = Some(value);
            Ok(())
        }
        fn store_y(&mut self, value: i32) -> Result<(), Error> {
            if self.y.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"y")))?;
            }
            self.y = Some(value);
            Ok(())
        }
        fn handle_x<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<AllBaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AllBaseTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Next__;
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_x(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::X(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_y<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<AllBaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AllBaseTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Next__;
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_y(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Y(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AllBaseType> for AllBaseTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AllBaseType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AllBaseType> {
            use AllBaseTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::X(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, .. } => event,
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Y(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_y(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, .. } => event,
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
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
                        match self.find_suitable(helper, event, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, .. } => event,
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::AllBaseType, Error> {
            let state = replace(&mut *self.state__, AllBaseTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::AllBaseType {
                x: helper.finish_element("x", self.x)?,
                y: self.y,
            })
        }
    }
    #[derive(Debug)]
    pub struct AllExtendedTypeDeserializer {
        x: Option<i32>,
        y: Option<i32>,
        z: Option<i32>,
        state__: Box<AllExtendedTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum AllExtendedTypeDeserializerState {
        Init__,
        Next__,
        X(<i32 as WithDeserializer>::Deserializer),
        Y(<i32 as WithDeserializer>::Deserializer),
        Z(<i32 as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl AllExtendedTypeDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
            fallback: &mut Option<AllExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"x")
                ) {
                    let output = <i32 as WithDeserializer>::init(helper, event)?;
                    return self.handle_x(helper, output, &mut *fallback);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"y")
                ) {
                    let output = <i32 as WithDeserializer>::init(helper, event)?;
                    return self.handle_y(helper, output, &mut *fallback);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"z")
                ) {
                    let output = <i32 as WithDeserializer>::init(helper, event)?;
                    return self.handle_z(helper, output, &mut *fallback);
                }
            }
            *self.state__ = fallback
                .take()
                .unwrap_or(AllExtendedTypeDeserializerState::Init__);
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                x: None,
                y: None,
                z: None,
                state__: Box::new(AllExtendedTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AllExtendedTypeDeserializerState,
        ) -> Result<(), Error> {
            use AllExtendedTypeDeserializerState as S;
            match state {
                S::X(deserializer) => self.store_x(deserializer.finish(helper)?)?,
                S::Y(deserializer) => self.store_y(deserializer.finish(helper)?)?,
                S::Z(deserializer) => self.store_z(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_x(&mut self, value: i32) -> Result<(), Error> {
            if self.x.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"x")))?;
            }
            self.x = Some(value);
            Ok(())
        }
        fn store_y(&mut self, value: i32) -> Result<(), Error> {
            if self.y.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"y")))?;
            }
            self.y = Some(value);
            Ok(())
        }
        fn store_z(&mut self, value: i32) -> Result<(), Error> {
            if self.z.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"z")))?;
            }
            self.z = Some(value);
            Ok(())
        }
        fn handle_x<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<AllExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AllExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Next__;
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_x(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::X(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_y<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<AllExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AllExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Next__;
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_y(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Y(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_z<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<AllExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AllExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Next__;
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_z(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Z(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AllExtendedType> for AllExtendedTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AllExtendedType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AllExtendedType> {
            use AllExtendedTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::X(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, .. } => event,
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Y(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_y(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, .. } => event,
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Z(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_z(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, .. } => event,
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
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
                        match self.find_suitable(helper, event, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, .. } => event,
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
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
        ) -> Result<super::AllExtendedType, Error> {
            let state = replace(
                &mut *self.state__,
                AllExtendedTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::AllExtendedType {
                x: helper.finish_element("x", self.x)?,
                y: self.y,
                z: helper.finish_element("z", self.z)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceBaseTypeDeserializer {
        content: Option<super::ChoiceBaseTypeContent>,
        state__: Box<ChoiceBaseTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ChoiceBaseTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::ChoiceBaseTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl ChoiceBaseTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                content: None,
                state__: Box::new(ChoiceBaseTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ChoiceBaseTypeDeserializerState,
        ) -> Result<(), Error> {
            if let ChoiceBaseTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::ChoiceBaseTypeContent) -> Result<(), Error> {
            if self.content.is_some() {
                Err(ErrorKind::DuplicateContent)?;
            }
            self.content = Some(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceBaseTypeContent>,
            fallback: &mut Option<ChoiceBaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceBaseTypeDeserializerState as S;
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
                    *self.state__ = S::Content__(deserializer);
                    Ok(ElementHandlerOutput::from_event_end(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceBaseType> for ChoiceBaseTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceBaseType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceBaseType> {
            use ChoiceBaseTypeDeserializerState as S;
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
                        let output = <super::ChoiceBaseTypeContent as WithDeserializer>::init(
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
        ) -> Result<super::ChoiceBaseType, Error> {
            let state = replace(
                &mut *self.state__,
                ChoiceBaseTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ChoiceBaseType {
                content: helper.finish_content(self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceBaseTypeContentDeserializer {
        state__: Box<ChoiceBaseTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ChoiceBaseTypeContentDeserializerState {
        Init__,
        A(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        B(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ChoiceBaseTypeContent),
        Unknown__,
    }
    impl ChoiceBaseTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"A")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_a(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"B")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_b(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ChoiceBaseTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ChoiceBaseTypeContentDeserializerState,
        ) -> Result<super::ChoiceBaseTypeContent, Error> {
            use ChoiceBaseTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::A(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_a(&mut values, value)?;
                    }
                    Ok(super::ChoiceBaseTypeContent::A(
                        helper.finish_element("A", values)?,
                    ))
                }
                S::B(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_b(&mut values, value)?;
                    }
                    Ok(super::ChoiceBaseTypeContent::B(
                        helper.finish_element("B", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_a(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"A")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_b(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"B")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_a<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceBaseTypeContentDeserializerState as S;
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
                Self::store_a(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_a(&mut values, data)?;
                    let data = Self::finish_state(helper, S::A(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::A(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_b<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceBaseTypeContentDeserializerState as S;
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
                Self::store_b(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_b(&mut values, data)?;
                    let data = Self::finish_state(helper, S::B(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::B(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceBaseTypeContent> for ChoiceBaseTypeContentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceBaseTypeContent> {
            let deserializer = Self {
                state__: Box::new(ChoiceBaseTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, ChoiceBaseTypeContentDeserializerState::Init__) =>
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
        ) -> DeserializerResult<'de, super::ChoiceBaseTypeContent> {
            use ChoiceBaseTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::A(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_b(helper, values, fallback, output)? {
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
                    (S::A(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"A",
                            false,
                        )?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"B",
                            false,
                        )?;
                        match self.handle_b(helper, values, fallback, output)? {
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
        ) -> Result<super::ChoiceBaseTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ChoiceChoiceTypeDeserializer {
        content10: Option<super::ChoiceChoiceContent8Type>,
        content9: Option<super::ChoiceChoiceContent9Type>,
        state__: Box<ChoiceChoiceTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ChoiceChoiceTypeDeserializerState {
        Init__,
        Content10(Option<<super::ChoiceChoiceContent8Type as WithDeserializer>::Deserializer>),
        Content9(Option<<super::ChoiceChoiceContent9Type as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ChoiceChoiceTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                content10: None,
                content9: None,
                state__: Box::new(ChoiceChoiceTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ChoiceChoiceTypeDeserializerState,
        ) -> Result<(), Error> {
            use ChoiceChoiceTypeDeserializerState as S;
            match state {
                S::Content10(Some(deserializer)) => {
                    self.store_content10(deserializer.finish(helper)?)?
                }
                S::Content9(Some(deserializer)) => {
                    self.store_content9(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_content10(&mut self, value: super::ChoiceChoiceContent8Type) -> Result<(), Error> {
            if self.content10.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Content10",
                )))?;
            }
            self.content10 = Some(value);
            Ok(())
        }
        fn store_content9(&mut self, value: super::ChoiceChoiceContent9Type) -> Result<(), Error> {
            if self.content9.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Content9",
                )))?;
            }
            self.content9 = Some(value);
            Ok(())
        }
        fn handle_content10<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceChoiceContent8Type>,
            fallback: &mut Option<ChoiceChoiceTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceChoiceTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Content10(None));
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
                    self.store_content10(data)?;
                    *self.state__ = S::Content9(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content10(Some(deserializer)));
                    *self.state__ = S::Content9(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content9<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceChoiceContent9Type>,
            fallback: &mut Option<ChoiceChoiceTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceChoiceTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Content9(None));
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
                    self.store_content9(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content9(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceChoiceType> for ChoiceChoiceTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceChoiceType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceChoiceType> {
            use ChoiceChoiceTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content10(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content10(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content9(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content9(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Content10(None);
                        event
                    }
                    (S::Content10(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = <super::ChoiceChoiceContent8Type as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content10(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Content9(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = <super::ChoiceChoiceContent9Type as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content9(helper, output, &mut fallback)? {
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
        ) -> Result<super::ChoiceChoiceType, Error> {
            let state = replace(
                &mut *self.state__,
                ChoiceChoiceTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ChoiceChoiceType {
                content10: helper.finish_element("Content10", self.content10)?,
                content9: helper.finish_element("Content9", self.content9)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceEmptyTypeDeserializer {
        id: Option<String>,
        content: Option<super::ChoiceEmptyTypeContent>,
        state__: Box<ChoiceEmptyTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ChoiceEmptyTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::ChoiceEmptyTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl ChoiceEmptyTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut id: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                id: id,
                content: None,
                state__: Box::new(ChoiceEmptyTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ChoiceEmptyTypeDeserializerState,
        ) -> Result<(), Error> {
            if let ChoiceEmptyTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::ChoiceEmptyTypeContent) -> Result<(), Error> {
            if self.content.is_some() {
                Err(ErrorKind::DuplicateContent)?;
            }
            self.content = Some(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceEmptyTypeContent>,
            fallback: &mut Option<ChoiceEmptyTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceEmptyTypeDeserializerState as S;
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
                    *self.state__ = S::Content__(deserializer);
                    Ok(ElementHandlerOutput::from_event_end(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceEmptyType> for ChoiceEmptyTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceEmptyType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceEmptyType> {
            use ChoiceEmptyTypeDeserializerState as S;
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
                        let output = <super::ChoiceEmptyTypeContent as WithDeserializer>::init(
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
        ) -> Result<super::ChoiceEmptyType, Error> {
            let state = replace(
                &mut *self.state__,
                ChoiceEmptyTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ChoiceEmptyType {
                id: self.id,
                content: helper.finish_content(self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceEmptyTypeContentDeserializer {
        state__: Box<ChoiceEmptyTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ChoiceEmptyTypeContentDeserializerState {
        Init__,
        A(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        B(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ChoiceEmptyTypeContent),
        Unknown__,
    }
    impl ChoiceEmptyTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"A")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_a(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"B")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_b(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ChoiceEmptyTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ChoiceEmptyTypeContentDeserializerState,
        ) -> Result<super::ChoiceEmptyTypeContent, Error> {
            use ChoiceEmptyTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::A(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_a(&mut values, value)?;
                    }
                    Ok(super::ChoiceEmptyTypeContent::A(
                        helper.finish_element("A", values)?,
                    ))
                }
                S::B(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_b(&mut values, value)?;
                    }
                    Ok(super::ChoiceEmptyTypeContent::B(
                        helper.finish_element("B", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_a(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"A")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_b(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"B")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_a<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceEmptyTypeContentDeserializerState as S;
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
                Self::store_a(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_a(&mut values, data)?;
                    let data = Self::finish_state(helper, S::A(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::A(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_b<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceEmptyTypeContentDeserializerState as S;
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
                Self::store_b(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_b(&mut values, data)?;
                    let data = Self::finish_state(helper, S::B(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::B(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceEmptyTypeContent> for ChoiceEmptyTypeContentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceEmptyTypeContent> {
            let deserializer = Self {
                state__: Box::new(ChoiceEmptyTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, ChoiceEmptyTypeContentDeserializerState::Init__) =>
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
        ) -> DeserializerResult<'de, super::ChoiceEmptyTypeContent> {
            use ChoiceEmptyTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::A(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_b(helper, values, fallback, output)? {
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
                    (S::A(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"A",
                            false,
                        )?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"B",
                            false,
                        )?;
                        match self.handle_b(helper, values, fallback, output)? {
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
        ) -> Result<super::ChoiceEmptyTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ChoiceExtendedTypeDeserializer {
        content4: Option<super::ChoiceExtendedContent2Type>,
        c: Option<String>,
        state__: Box<ChoiceExtendedTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ChoiceExtendedTypeDeserializerState {
        Init__,
        Content4(Option<<super::ChoiceExtendedContent2Type as WithDeserializer>::Deserializer>),
        C(Option<<String as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ChoiceExtendedTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                content4: None,
                c: None,
                state__: Box::new(ChoiceExtendedTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ChoiceExtendedTypeDeserializerState,
        ) -> Result<(), Error> {
            use ChoiceExtendedTypeDeserializerState as S;
            match state {
                S::Content4(Some(deserializer)) => {
                    self.store_content4(deserializer.finish(helper)?)?
                }
                S::C(Some(deserializer)) => self.store_c(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_content4(
            &mut self,
            value: super::ChoiceExtendedContent2Type,
        ) -> Result<(), Error> {
            if self.content4.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Content4",
                )))?;
            }
            self.content4 = Some(value);
            Ok(())
        }
        fn store_c(&mut self, value: String) -> Result<(), Error> {
            if self.c.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"C")))?;
            }
            self.c = Some(value);
            Ok(())
        }
        fn handle_content4<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceExtendedContent2Type>,
            fallback: &mut Option<ChoiceExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Content4(None));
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
                    self.store_content4(data)?;
                    *self.state__ = S::C(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content4(Some(deserializer)));
                    *self.state__ = S::C(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_c<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ChoiceExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::C(None));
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
                    self.store_c(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::C(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceExtendedType> for ChoiceExtendedTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceExtendedType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceExtendedType> {
            use ChoiceExtendedTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content4(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content4(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::C(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_c(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Content4(None);
                        event
                    }
                    (S::Content4(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = <super::ChoiceExtendedContent2Type as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content4(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::C(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"C",
                            false,
                        )?;
                        match self.handle_c(helper, output, &mut fallback)? {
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
        ) -> Result<super::ChoiceExtendedType, Error> {
            let state = replace(
                &mut *self.state__,
                ChoiceExtendedTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ChoiceExtendedType {
                content4: helper.finish_element("Content4", self.content4)?,
                c: helper.finish_element("C", self.c)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceRestrictedTypeDeserializer {
        content: Option<super::ChoiceRestrictedTypeContent>,
        state__: Box<ChoiceRestrictedTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ChoiceRestrictedTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::ChoiceRestrictedTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl ChoiceRestrictedTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                content: None,
                state__: Box::new(ChoiceRestrictedTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ChoiceRestrictedTypeDeserializerState,
        ) -> Result<(), Error> {
            if let ChoiceRestrictedTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(
            &mut self,
            value: super::ChoiceRestrictedTypeContent,
        ) -> Result<(), Error> {
            if self.content.is_some() {
                Err(ErrorKind::DuplicateContent)?;
            }
            self.content = Some(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceRestrictedTypeContent>,
            fallback: &mut Option<ChoiceRestrictedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceRestrictedTypeDeserializerState as S;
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
                    *self.state__ = S::Content__(deserializer);
                    Ok(ElementHandlerOutput::from_event_end(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceRestrictedType> for ChoiceRestrictedTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceRestrictedType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceRestrictedType> {
            use ChoiceRestrictedTypeDeserializerState as S;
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
                            <super::ChoiceRestrictedTypeContent as WithDeserializer>::init(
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
        ) -> Result<super::ChoiceRestrictedType, Error> {
            let state = replace(
                &mut *self.state__,
                ChoiceRestrictedTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ChoiceRestrictedType {
                content: helper.finish_content(self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceRestrictedTypeContentDeserializer {
        state__: Box<ChoiceRestrictedTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ChoiceRestrictedTypeContentDeserializerState {
        Init__,
        A(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ChoiceRestrictedTypeContent),
        Unknown__,
    }
    impl ChoiceRestrictedTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"A")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_a(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ChoiceRestrictedTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ChoiceRestrictedTypeContentDeserializerState,
        ) -> Result<super::ChoiceRestrictedTypeContent, Error> {
            use ChoiceRestrictedTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::A(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_a(&mut values, value)?;
                    }
                    Ok(super::ChoiceRestrictedTypeContent::A(
                        helper.finish_element("A", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_a(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"A")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_a<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceRestrictedTypeContentDeserializerState as S;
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
                Self::store_a(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_a(&mut values, data)?;
                    let data = Self::finish_state(helper, S::A(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::A(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceRestrictedTypeContent>
        for ChoiceRestrictedTypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceRestrictedTypeContent> {
            let deserializer = Self {
                state__: Box::new(ChoiceRestrictedTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        ChoiceRestrictedTypeContentDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::ChoiceRestrictedTypeContent> {
            use ChoiceRestrictedTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::A(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_a(helper, values, fallback, output)? {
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
                    (S::A(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"A",
                            false,
                        )?;
                        match self.handle_a(helper, values, fallback, output)? {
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
        ) -> Result<super::ChoiceRestrictedTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ChoiceTwiceTypeDeserializer {
        content4: Option<super::ChoiceExtendedContent2Type>,
        c: Option<String>,
        d: Option<String>,
        state__: Box<ChoiceTwiceTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ChoiceTwiceTypeDeserializerState {
        Init__,
        Content4(Option<<super::ChoiceExtendedContent2Type as WithDeserializer>::Deserializer>),
        C(Option<<String as WithDeserializer>::Deserializer>),
        D(Option<<String as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ChoiceTwiceTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                content4: None,
                c: None,
                d: None,
                state__: Box::new(ChoiceTwiceTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ChoiceTwiceTypeDeserializerState,
        ) -> Result<(), Error> {
            use ChoiceTwiceTypeDeserializerState as S;
            match state {
                S::Content4(Some(deserializer)) => {
                    self.store_content4(deserializer.finish(helper)?)?
                }
                S::C(Some(deserializer)) => self.store_c(deserializer.finish(helper)?)?,
                S::D(Some(deserializer)) => self.store_d(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_content4(
            &mut self,
            value: super::ChoiceExtendedContent2Type,
        ) -> Result<(), Error> {
            if self.content4.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Content4",
                )))?;
            }
            self.content4 = Some(value);
            Ok(())
        }
        fn store_c(&mut self, value: String) -> Result<(), Error> {
            if self.c.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"C")))?;
            }
            self.c = Some(value);
            Ok(())
        }
        fn store_d(&mut self, value: String) -> Result<(), Error> {
            if self.d.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"D")))?;
            }
            self.d = Some(value);
            Ok(())
        }
        fn handle_content4<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceExtendedContent2Type>,
            fallback: &mut Option<ChoiceTwiceTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceTwiceTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Content4(None));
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
                    self.store_content4(data)?;
                    *self.state__ = S::C(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content4(Some(deserializer)));
                    *self.state__ = S::C(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_c<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ChoiceTwiceTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceTwiceTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::C(None));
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
                    self.store_c(data)?;
                    *self.state__ = S::D(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::C(Some(deserializer)));
                    *self.state__ = S::D(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_d<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ChoiceTwiceTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceTwiceTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::D(None));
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
                    self.store_d(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::D(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceTwiceType> for ChoiceTwiceTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceTwiceType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceTwiceType> {
            use ChoiceTwiceTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content4(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content4(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::C(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_c(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::D(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_d(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Content4(None);
                        event
                    }
                    (S::Content4(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = <super::ChoiceExtendedContent2Type as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content4(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::C(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"C",
                            false,
                        )?;
                        match self.handle_c(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::D(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"D",
                            false,
                        )?;
                        match self.handle_d(helper, output, &mut fallback)? {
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
        ) -> Result<super::ChoiceTwiceType, Error> {
            let state = replace(
                &mut *self.state__,
                ChoiceTwiceTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ChoiceTwiceType {
                content4: helper.finish_element("Content4", self.content4)?,
                c: helper.finish_element("C", self.c)?,
                d: helper.finish_element("D", self.d)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct GroupBaseTypeDeserializer {
        content: Option<super::GroupBaseTypeContent>,
        state__: Box<GroupBaseTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum GroupBaseTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::GroupBaseTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl GroupBaseTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                content: None,
                state__: Box::new(GroupBaseTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: GroupBaseTypeDeserializerState,
        ) -> Result<(), Error> {
            if let GroupBaseTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::GroupBaseTypeContent) -> Result<(), Error> {
            if self.content.is_some() {
                Err(ErrorKind::DuplicateContent)?;
            }
            self.content = Some(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::GroupBaseTypeContent>,
            fallback: &mut Option<GroupBaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupBaseTypeDeserializerState as S;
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
                    *self.state__ = S::Content__(deserializer);
                    Ok(ElementHandlerOutput::from_event_end(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::GroupBaseType> for GroupBaseTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupBaseType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupBaseType> {
            use GroupBaseTypeDeserializerState as S;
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
                            <super::GroupBaseTypeContent as WithDeserializer>::init(helper, event)?;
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::GroupBaseType, Error> {
            let state = replace(
                &mut *self.state__,
                GroupBaseTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::GroupBaseType {
                content: helper.finish_content(self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct GroupBaseTypeContentDeserializer {
        state__: Box<GroupBaseTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum GroupBaseTypeContentDeserializerState {
        Init__,
        A(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        B(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        Done__(super::GroupBaseTypeContent),
        Unknown__,
    }
    impl GroupBaseTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"A")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_a(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"B")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_b(helper, Default::default(), None, output);
                }
            }
            *self.state__ = GroupBaseTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: GroupBaseTypeContentDeserializerState,
        ) -> Result<super::GroupBaseTypeContent, Error> {
            use GroupBaseTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::A(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_a(&mut values, value)?;
                    }
                    Ok(super::GroupBaseTypeContent::A(
                        helper.finish_element("A", values)?,
                    ))
                }
                S::B(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_b(&mut values, value)?;
                    }
                    Ok(super::GroupBaseTypeContent::B(
                        helper.finish_element("B", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_a(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"A")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_b(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"B")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_a<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupBaseTypeContentDeserializerState as S;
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
                Self::store_a(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_a(&mut values, data)?;
                    let data = Self::finish_state(helper, S::A(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::A(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_b<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupBaseTypeContentDeserializerState as S;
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
                Self::store_b(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_b(&mut values, data)?;
                    let data = Self::finish_state(helper, S::B(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::B(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::GroupBaseTypeContent> for GroupBaseTypeContentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupBaseTypeContent> {
            let deserializer = Self {
                state__: Box::new(GroupBaseTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, GroupBaseTypeContentDeserializerState::Init__) =>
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
        ) -> DeserializerResult<'de, super::GroupBaseTypeContent> {
            use GroupBaseTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::A(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_b(helper, values, fallback, output)? {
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
                    (S::A(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"A",
                            false,
                        )?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"B",
                            false,
                        )?;
                        match self.handle_b(helper, values, fallback, output)? {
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
        ) -> Result<super::GroupBaseTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct GroupExtendedTypeDeserializer {
        content26: Option<super::GroupExtendedContent25Type>,
        sequence_group: Option<super::GroupExtendedSequenceGroupType>,
        state__: Box<GroupExtendedTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum GroupExtendedTypeDeserializerState {
        Init__,
        Content26(Option<<super::GroupExtendedContent25Type as WithDeserializer>::Deserializer>),
        SequenceGroup(
            Option<<super::GroupExtendedSequenceGroupType as WithDeserializer>::Deserializer>,
        ),
        Done__,
        Unknown__,
    }
    impl GroupExtendedTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                content26: None,
                sequence_group: None,
                state__: Box::new(GroupExtendedTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: GroupExtendedTypeDeserializerState,
        ) -> Result<(), Error> {
            use GroupExtendedTypeDeserializerState as S;
            match state {
                S::Content26(Some(deserializer)) => {
                    self.store_content26(deserializer.finish(helper)?)?
                }
                S::SequenceGroup(Some(deserializer)) => {
                    self.store_sequence_group(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_content26(
            &mut self,
            value: super::GroupExtendedContent25Type,
        ) -> Result<(), Error> {
            if self.content26.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Content26",
                )))?;
            }
            self.content26 = Some(value);
            Ok(())
        }
        fn store_sequence_group(
            &mut self,
            value: super::GroupExtendedSequenceGroupType,
        ) -> Result<(), Error> {
            if self.sequence_group.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"SequenceGroup",
                )))?;
            }
            self.sequence_group = Some(value);
            Ok(())
        }
        fn handle_content26<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::GroupExtendedContent25Type>,
            fallback: &mut Option<GroupExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Content26(None));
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
                    self.store_content26(data)?;
                    *self.state__ = S::SequenceGroup(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content26(Some(deserializer)));
                    *self.state__ = S::SequenceGroup(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_sequence_group<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::GroupExtendedSequenceGroupType>,
            fallback: &mut Option<GroupExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupExtendedTypeDeserializerState as S;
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
                    self.store_sequence_group(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::SequenceGroup(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::GroupExtendedType> for GroupExtendedTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupExtendedType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupExtendedType> {
            use GroupExtendedTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content26(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content26(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::SequenceGroup(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_sequence_group(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Content26(None);
                        event
                    }
                    (S::Content26(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = <super::GroupExtendedContent25Type as WithDeserializer>::init(
                            helper, event,
                        )?;
                        match self.handle_content26(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::SequenceGroup(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            <super::GroupExtendedSequenceGroupType as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_sequence_group(helper, output, &mut fallback)? {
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
        ) -> Result<super::GroupExtendedType, Error> {
            let state = replace(
                &mut *self.state__,
                GroupExtendedTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::GroupExtendedType {
                content26: helper.finish_element("Content26", self.content26)?,
                sequence_group: self.sequence_group,
            })
        }
    }
    #[derive(Debug)]
    pub struct RepeatBaseTypeDeserializer {
        content: Vec<super::RepeatBaseTypeContent>,
        state__: Box<RepeatBaseTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum RepeatBaseTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::RepeatBaseTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl RepeatBaseTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                content: Vec::new(),
                state__: Box::new(RepeatBaseTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: RepeatBaseTypeDeserializerState,
        ) -> Result<(), Error> {
            if let RepeatBaseTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::RepeatBaseTypeContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::RepeatBaseTypeContent>,
            fallback: &mut Option<RepeatBaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RepeatBaseTypeDeserializerState as S;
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
    impl<'de> Deserializer<'de, super::RepeatBaseType> for RepeatBaseTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RepeatBaseType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RepeatBaseType> {
            use RepeatBaseTypeDeserializerState as S;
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
                        let output = <super::RepeatBaseTypeContent as WithDeserializer>::init(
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
        ) -> Result<super::RepeatBaseType, Error> {
            let state = replace(
                &mut *self.state__,
                RepeatBaseTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::RepeatBaseType {
                content: helper.finish_vec(0usize, Some(2usize), self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct RepeatBaseTypeContentDeserializer {
        a: Option<i32>,
        b: Option<i32>,
        state__: Box<RepeatBaseTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    enum RepeatBaseTypeContentDeserializerState {
        Init__,
        A(Option<<i32 as WithDeserializer>::Deserializer>),
        B(Option<<i32 as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl RepeatBaseTypeContentDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: RepeatBaseTypeContentDeserializerState,
        ) -> Result<(), Error> {
            use RepeatBaseTypeContentDeserializerState as S;
            match state {
                S::A(Some(deserializer)) => self.store_a(deserializer.finish(helper)?)?,
                S::B(Some(deserializer)) => self.store_b(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_a(&mut self, value: i32) -> Result<(), Error> {
            if self.a.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"a")))?;
            }
            self.a = Some(value);
            Ok(())
        }
        fn store_b(&mut self, value: i32) -> Result<(), Error> {
            if self.b.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"b")))?;
            }
            self.b = Some(value);
            Ok(())
        }
        fn handle_a<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<RepeatBaseTypeContentDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RepeatBaseTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::A(None));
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
                    self.store_a(data)?;
                    *self.state__ = S::B(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::A(Some(deserializer)));
                    *self.state__ = S::B(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_b<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<RepeatBaseTypeContentDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RepeatBaseTypeContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::B(None));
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
                    self.store_b(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::B(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RepeatBaseTypeContent> for RepeatBaseTypeContentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RepeatBaseTypeContent> {
            let deserializer = Self {
                a: None,
                b: None,
                state__: Box::new(RepeatBaseTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, RepeatBaseTypeContentDeserializerState::Init__) =>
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
        ) -> DeserializerResult<'de, super::RepeatBaseTypeContent> {
            use RepeatBaseTypeContentDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::A(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_a(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::B(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_b(helper, output, &mut fallback)? {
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
                        *self.state__ = S::A(None);
                        event
                    }
                    (S::A(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"a",
                            false,
                        )?;
                        match self.handle_a(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::B(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"b",
                            false,
                        )?;
                        match self.handle_b(helper, output, &mut fallback)? {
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
        ) -> Result<super::RepeatBaseTypeContent, Error> {
            let state = replace(
                &mut *self.state__,
                RepeatBaseTypeContentDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::RepeatBaseTypeContent {
                a: helper.finish_element("a", self.a)?,
                b: helper.finish_element("b", self.b)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct RepeatExtendedTypeDeserializer {
        content23: Vec<super::RepeatExtendedContent21Type>,
        c: Option<i32>,
        state__: Box<RepeatExtendedTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum RepeatExtendedTypeDeserializerState {
        Init__,
        Content23(Option<<super::RepeatExtendedContent21Type as WithDeserializer>::Deserializer>),
        C(Option<<i32 as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl RepeatExtendedTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                content23: Vec::new(),
                c: None,
                state__: Box::new(RepeatExtendedTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: RepeatExtendedTypeDeserializerState,
        ) -> Result<(), Error> {
            use RepeatExtendedTypeDeserializerState as S;
            match state {
                S::Content23(Some(deserializer)) => {
                    self.store_content23(deserializer.finish(helper)?)?
                }
                S::C(Some(deserializer)) => self.store_c(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_content23(
            &mut self,
            value: super::RepeatExtendedContent21Type,
        ) -> Result<(), Error> {
            self.content23.push(value);
            Ok(())
        }
        fn store_c(&mut self, value: i32) -> Result<(), Error> {
            if self.c.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"c")))?;
            }
            self.c = Some(value);
            Ok(())
        }
        fn handle_content23<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::RepeatExtendedContent21Type>,
            fallback: &mut Option<RepeatExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RepeatExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::C(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content23(data)?;
                    if self.content23.len() < 2usize {
                        *self.state__ = S::Content23(None);
                    } else {
                        *self.state__ = S::C(None);
                    }
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content23(Some(deserializer)));
                    if self.content23.len() < 1usize {
                        *self.state__ = S::Content23(None);
                    } else {
                        *self.state__ = S::C(None);
                    }
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_c<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<RepeatExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RepeatExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::C(None));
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
                    self.store_c(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::C(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RepeatExtendedType> for RepeatExtendedTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RepeatExtendedType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RepeatExtendedType> {
            use RepeatExtendedTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content23(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content23(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::C(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_c(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Content23(None);
                        event
                    }
                    (S::Content23(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            <super::RepeatExtendedContent21Type as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content23(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::C(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"c",
                            false,
                        )?;
                        match self.handle_c(helper, output, &mut fallback)? {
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
        ) -> Result<super::RepeatExtendedType, Error> {
            let state = replace(
                &mut *self.state__,
                RepeatExtendedTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::RepeatExtendedType {
                content23: self.content23,
                c: helper.finish_element("c", self.c)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SequenceBaseTypeDeserializer {
        id: Option<String>,
        x: Option<i32>,
        y: Option<i32>,
        z: Vec<i32>,
        state__: Box<SequenceBaseTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SequenceBaseTypeDeserializerState {
        Init__,
        X(Option<<i32 as WithDeserializer>::Deserializer>),
        Y(Option<<i32 as WithDeserializer>::Deserializer>),
        Z(Option<<i32 as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl SequenceBaseTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut id: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                id: id,
                x: None,
                y: None,
                z: Vec::new(),
                state__: Box::new(SequenceBaseTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SequenceBaseTypeDeserializerState,
        ) -> Result<(), Error> {
            use SequenceBaseTypeDeserializerState as S;
            match state {
                S::X(Some(deserializer)) => self.store_x(deserializer.finish(helper)?)?,
                S::Y(Some(deserializer)) => self.store_y(deserializer.finish(helper)?)?,
                S::Z(Some(deserializer)) => self.store_z(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_x(&mut self, value: i32) -> Result<(), Error> {
            if self.x.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"x")))?;
            }
            self.x = Some(value);
            Ok(())
        }
        fn store_y(&mut self, value: i32) -> Result<(), Error> {
            if self.y.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"y")))?;
            }
            self.y = Some(value);
            Ok(())
        }
        fn store_z(&mut self, value: i32) -> Result<(), Error> {
            self.z.push(value);
            Ok(())
        }
        fn handle_x<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<SequenceBaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceBaseTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::X(None));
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
                    self.store_x(data)?;
                    *self.state__ = S::Y(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::X(Some(deserializer)));
                    *self.state__ = S::Y(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_y<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<SequenceBaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceBaseTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Z(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_y(data)?;
                    *self.state__ = S::Z(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Y(Some(deserializer)));
                    *self.state__ = S::Z(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_z<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<SequenceBaseTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceBaseTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                if matches!(&fallback, Some(S::Init__)) {
                    return Ok(ElementHandlerOutput::break_(event, allow_any));
                }
                if let Some(fallback) = fallback.take() {
                    self.finish_state(helper, fallback)?;
                }
                if self.z.len() < 1usize {
                    fallback.get_or_insert(S::Z(None));
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                } else {
                    *self.state__ = S::Done__;
                    return Ok(ElementHandlerOutput::from_event(event, allow_any));
                }
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_z(data)?;
                    if self.z.len() < 5usize {
                        *self.state__ = S::Z(None);
                    } else {
                        *self.state__ = S::Done__;
                    }
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Z(Some(deserializer)));
                    if self.z.len() < 4usize {
                        *self.state__ = S::Z(None);
                    } else {
                        *self.state__ = S::Done__;
                    }
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SequenceBaseType> for SequenceBaseTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SequenceBaseType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SequenceBaseType> {
            use SequenceBaseTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::X(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Y(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_y(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Z(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_z(helper, output, &mut fallback)? {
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
                        *self.state__ = S::X(None);
                        event
                    }
                    (S::X(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"x",
                            false,
                        )?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Y(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"y",
                            false,
                        )?;
                        match self.handle_y(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Z(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"z",
                            false,
                        )?;
                        match self.handle_z(helper, output, &mut fallback)? {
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
        ) -> Result<super::SequenceBaseType, Error> {
            let state = replace(
                &mut *self.state__,
                SequenceBaseTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SequenceBaseType {
                id: self.id,
                x: helper.finish_element("x", self.x)?,
                y: self.y,
                z: helper.finish_vec(1usize, Some(5usize), self.z)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SequenceExtendedTypeDeserializer {
        id: Option<String>,
        x: Option<i32>,
        y: Option<i32>,
        z: Vec<i32>,
        content17: Vec<super::SequenceExtendedContent17Type>,
        state__: Box<SequenceExtendedTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SequenceExtendedTypeDeserializerState {
        Init__,
        X(Option<<i32 as WithDeserializer>::Deserializer>),
        Y(Option<<i32 as WithDeserializer>::Deserializer>),
        Z(Option<<i32 as WithDeserializer>::Deserializer>),
        Content17(Option<<super::SequenceExtendedContent17Type as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl SequenceExtendedTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut id: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                id: id,
                x: None,
                y: None,
                z: Vec::new(),
                content17: Vec::new(),
                state__: Box::new(SequenceExtendedTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SequenceExtendedTypeDeserializerState,
        ) -> Result<(), Error> {
            use SequenceExtendedTypeDeserializerState as S;
            match state {
                S::X(Some(deserializer)) => self.store_x(deserializer.finish(helper)?)?,
                S::Y(Some(deserializer)) => self.store_y(deserializer.finish(helper)?)?,
                S::Z(Some(deserializer)) => self.store_z(deserializer.finish(helper)?)?,
                S::Content17(Some(deserializer)) => {
                    self.store_content17(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_x(&mut self, value: i32) -> Result<(), Error> {
            if self.x.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"x")))?;
            }
            self.x = Some(value);
            Ok(())
        }
        fn store_y(&mut self, value: i32) -> Result<(), Error> {
            if self.y.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"y")))?;
            }
            self.y = Some(value);
            Ok(())
        }
        fn store_z(&mut self, value: i32) -> Result<(), Error> {
            self.z.push(value);
            Ok(())
        }
        fn store_content17(
            &mut self,
            value: super::SequenceExtendedContent17Type,
        ) -> Result<(), Error> {
            self.content17.push(value);
            Ok(())
        }
        fn handle_x<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<SequenceExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::X(None));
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
                    self.store_x(data)?;
                    *self.state__ = S::Y(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::X(Some(deserializer)));
                    *self.state__ = S::Y(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_y<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<SequenceExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Z(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_y(data)?;
                    *self.state__ = S::Z(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Y(Some(deserializer)));
                    *self.state__ = S::Z(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_z<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<SequenceExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceExtendedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                if matches!(&fallback, Some(S::Init__)) {
                    return Ok(ElementHandlerOutput::break_(event, allow_any));
                }
                if let Some(fallback) = fallback.take() {
                    self.finish_state(helper, fallback)?;
                }
                if self.z.len() < 1usize {
                    fallback.get_or_insert(S::Z(None));
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                } else {
                    *self.state__ = S::Content17(None);
                    return Ok(ElementHandlerOutput::from_event(event, allow_any));
                }
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_z(data)?;
                    if self.z.len() < 5usize {
                        *self.state__ = S::Z(None);
                    } else {
                        *self.state__ = S::Content17(None);
                    }
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Z(Some(deserializer)));
                    if self.z.len() < 4usize {
                        *self.state__ = S::Z(None);
                    } else {
                        *self.state__ = S::Content17(None);
                    }
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content17<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SequenceExtendedContent17Type>,
            fallback: &mut Option<SequenceExtendedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceExtendedTypeDeserializerState as S;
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
                    self.store_content17(data)?;
                    if self.content17.len() < 3usize {
                        *self.state__ = S::Content17(None);
                    } else {
                        *self.state__ = S::Done__;
                    }
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content17(Some(deserializer)));
                    if self.content17.len() < 2usize {
                        *self.state__ = S::Content17(None);
                    } else {
                        *self.state__ = S::Done__;
                    }
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SequenceExtendedType> for SequenceExtendedTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SequenceExtendedType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SequenceExtendedType> {
            use SequenceExtendedTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::X(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Y(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_y(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Z(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_z(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content17(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content17(helper, output, &mut fallback)? {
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
                        *self.state__ = S::X(None);
                        event
                    }
                    (S::X(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"x",
                            false,
                        )?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Y(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"y",
                            false,
                        )?;
                        match self.handle_y(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Z(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"z",
                            false,
                        )?;
                        match self.handle_z(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Content17(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            <super::SequenceExtendedContent17Type as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content17(helper, output, &mut fallback)? {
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
        ) -> Result<super::SequenceExtendedType, Error> {
            let state = replace(
                &mut *self.state__,
                SequenceExtendedTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SequenceExtendedType {
                id: self.id,
                x: helper.finish_element("x", self.x)?,
                y: self.y,
                z: helper.finish_vec(1usize, Some(5usize), self.z)?,
                content17: self.content17,
            })
        }
    }
    #[derive(Debug)]
    pub struct SequenceRestrictedEmptyTypeDeserializer {
        id: Option<String>,
        state__: Box<SequenceRestrictedEmptyTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SequenceRestrictedEmptyTypeDeserializerState {
        Init__,
        Unknown__,
    }
    impl SequenceRestrictedEmptyTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut id: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                id: id,
                state__: Box::new(SequenceRestrictedEmptyTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SequenceRestrictedEmptyTypeDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::SequenceRestrictedEmptyType>
        for SequenceRestrictedEmptyTypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SequenceRestrictedEmptyType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SequenceRestrictedEmptyType> {
            if let Event::End(_) = &event {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(self.finish(helper)?),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            } else {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::Break(event),
                    allow_any: false,
                })
            }
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::SequenceRestrictedEmptyType, Error> {
            let state = replace(
                &mut *self.state__,
                SequenceRestrictedEmptyTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SequenceRestrictedEmptyType { id: self.id })
        }
    }
    #[derive(Debug)]
    pub struct SequenceRestrictedTypeDeserializer {
        id: Option<String>,
        x: Option<i32>,
        content19: Option<super::SequenceRestrictedContent19Type>,
        state__: Box<SequenceRestrictedTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SequenceRestrictedTypeDeserializerState {
        Init__,
        X(Option<<i32 as WithDeserializer>::Deserializer>),
        Content19(
            Option<<super::SequenceRestrictedContent19Type as WithDeserializer>::Deserializer>,
        ),
        Done__,
        Unknown__,
    }
    impl SequenceRestrictedTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut id: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                id: id,
                x: None,
                content19: None,
                state__: Box::new(SequenceRestrictedTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SequenceRestrictedTypeDeserializerState,
        ) -> Result<(), Error> {
            use SequenceRestrictedTypeDeserializerState as S;
            match state {
                S::X(Some(deserializer)) => self.store_x(deserializer.finish(helper)?)?,
                S::Content19(Some(deserializer)) => {
                    self.store_content19(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_x(&mut self, value: i32) -> Result<(), Error> {
            if self.x.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"x")))?;
            }
            self.x = Some(value);
            Ok(())
        }
        fn store_content19(
            &mut self,
            value: super::SequenceRestrictedContent19Type,
        ) -> Result<(), Error> {
            if self.content19.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Content19",
                )))?;
            }
            self.content19 = Some(value);
            Ok(())
        }
        fn handle_x<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<SequenceRestrictedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceRestrictedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::X(None));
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
                    self.store_x(data)?;
                    *self.state__ = S::Content19(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::X(Some(deserializer)));
                    *self.state__ = S::Content19(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content19<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SequenceRestrictedContent19Type>,
            fallback: &mut Option<SequenceRestrictedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceRestrictedTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Content19(None));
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
                    self.store_content19(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content19(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SequenceRestrictedType> for SequenceRestrictedTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SequenceRestrictedType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SequenceRestrictedType> {
            use SequenceRestrictedTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::X(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content19(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content19(helper, output, &mut fallback)? {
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
                        *self.state__ = S::X(None);
                        event
                    }
                    (S::X(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"x",
                            false,
                        )?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Content19(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            <super::SequenceRestrictedContent19Type as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content19(helper, output, &mut fallback)? {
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
        ) -> Result<super::SequenceRestrictedType, Error> {
            let state = replace(
                &mut *self.state__,
                SequenceRestrictedTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SequenceRestrictedType {
                id: self.id,
                x: helper.finish_element("x", self.x)?,
                content19: helper.finish_element("Content19", self.content19)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceChoiceContent8TypeDeserializer {
        content: Option<super::ChoiceChoiceContent8TypeContent>,
        state__: Box<ChoiceChoiceContent8TypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ChoiceChoiceContent8TypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::ChoiceChoiceContent8TypeContent as WithDeserializer>::Deserializer),
        Done__,
        Unknown__,
    }
    impl ChoiceChoiceContent8TypeDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ChoiceChoiceContent8TypeDeserializerState,
        ) -> Result<(), Error> {
            if let ChoiceChoiceContent8TypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(
            &mut self,
            value: super::ChoiceChoiceContent8TypeContent,
        ) -> Result<(), Error> {
            if self.content.is_some() {
                Err(ErrorKind::DuplicateContent)?;
            }
            self.content = Some(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceChoiceContent8TypeContent>,
            fallback: &mut Option<ChoiceChoiceContent8TypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceChoiceContent8TypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Init__;
                return Ok(ElementHandlerOutput::break_(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Content__(deserializer);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceChoiceContent8Type>
        for ChoiceChoiceContent8TypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceChoiceContent8Type> {
            let deserializer = Self {
                content: None,
                state__: Box::new(ChoiceChoiceContent8TypeDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        ChoiceChoiceContent8TypeDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::ChoiceChoiceContent8Type> {
            use ChoiceChoiceContent8TypeDeserializerState as S;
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
                    (_, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::ChoiceChoiceContent8TypeContent as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = match &*self.state__ {
                S::Done__ => DeserializerArtifact::Data(self.finish(helper)?),
                _ => DeserializerArtifact::Deserializer(self),
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ChoiceChoiceContent8Type, Error> {
            let state = replace(
                &mut *self.state__,
                ChoiceChoiceContent8TypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ChoiceChoiceContent8Type {
                content: helper.finish_content(self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceChoiceContent8TypeContentDeserializer {
        state__: Box<ChoiceChoiceContent8TypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ChoiceChoiceContent8TypeContentDeserializerState {
        Init__,
        A(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        B(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ChoiceChoiceContent8TypeContent),
        Unknown__,
    }
    impl ChoiceChoiceContent8TypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"A")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_a(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"B")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_b(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ChoiceChoiceContent8TypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ChoiceChoiceContent8TypeContentDeserializerState,
        ) -> Result<super::ChoiceChoiceContent8TypeContent, Error> {
            use ChoiceChoiceContent8TypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::A(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_a(&mut values, value)?;
                    }
                    Ok(super::ChoiceChoiceContent8TypeContent::A(
                        helper.finish_element("A", values)?,
                    ))
                }
                S::B(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_b(&mut values, value)?;
                    }
                    Ok(super::ChoiceChoiceContent8TypeContent::B(
                        helper.finish_element("B", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_a(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"A")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_b(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"B")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_a<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceChoiceContent8TypeContentDeserializerState as S;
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
                Self::store_a(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_a(&mut values, data)?;
                    let data = Self::finish_state(helper, S::A(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::A(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_b<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceChoiceContent8TypeContentDeserializerState as S;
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
                Self::store_b(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_b(&mut values, data)?;
                    let data = Self::finish_state(helper, S::B(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::B(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceChoiceContent8TypeContent>
        for ChoiceChoiceContent8TypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceChoiceContent8TypeContent> {
            let deserializer = Self {
                state__: Box::new(ChoiceChoiceContent8TypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        ChoiceChoiceContent8TypeContentDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::ChoiceChoiceContent8TypeContent> {
            use ChoiceChoiceContent8TypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::A(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_b(helper, values, fallback, output)? {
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
                    (S::A(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"A",
                            false,
                        )?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"B",
                            false,
                        )?;
                        match self.handle_b(helper, values, fallback, output)? {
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
        ) -> Result<super::ChoiceChoiceContent8TypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ChoiceChoiceContent9TypeDeserializer {
        content: Option<super::ChoiceChoiceContent9TypeContent>,
        state__: Box<ChoiceChoiceContent9TypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ChoiceChoiceContent9TypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::ChoiceChoiceContent9TypeContent as WithDeserializer>::Deserializer),
        Done__,
        Unknown__,
    }
    impl ChoiceChoiceContent9TypeDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ChoiceChoiceContent9TypeDeserializerState,
        ) -> Result<(), Error> {
            if let ChoiceChoiceContent9TypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(
            &mut self,
            value: super::ChoiceChoiceContent9TypeContent,
        ) -> Result<(), Error> {
            if self.content.is_some() {
                Err(ErrorKind::DuplicateContent)?;
            }
            self.content = Some(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceChoiceContent9TypeContent>,
            fallback: &mut Option<ChoiceChoiceContent9TypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceChoiceContent9TypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Init__;
                return Ok(ElementHandlerOutput::break_(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Content__(deserializer);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceChoiceContent9Type>
        for ChoiceChoiceContent9TypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceChoiceContent9Type> {
            let deserializer = Self {
                content: None,
                state__: Box::new(ChoiceChoiceContent9TypeDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        ChoiceChoiceContent9TypeDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::ChoiceChoiceContent9Type> {
            use ChoiceChoiceContent9TypeDeserializerState as S;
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
                    (_, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::ChoiceChoiceContent9TypeContent as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = match &*self.state__ {
                S::Done__ => DeserializerArtifact::Data(self.finish(helper)?),
                _ => DeserializerArtifact::Deserializer(self),
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ChoiceChoiceContent9Type, Error> {
            let state = replace(
                &mut *self.state__,
                ChoiceChoiceContent9TypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ChoiceChoiceContent9Type {
                content: helper.finish_content(self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceChoiceContent9TypeContentDeserializer {
        state__: Box<ChoiceChoiceContent9TypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ChoiceChoiceContent9TypeContentDeserializerState {
        Init__,
        C(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        D(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ChoiceChoiceContent9TypeContent),
        Unknown__,
    }
    impl ChoiceChoiceContent9TypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"C")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_c(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"D")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_d(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ChoiceChoiceContent9TypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ChoiceChoiceContent9TypeContentDeserializerState,
        ) -> Result<super::ChoiceChoiceContent9TypeContent, Error> {
            use ChoiceChoiceContent9TypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::C(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_c(&mut values, value)?;
                    }
                    Ok(super::ChoiceChoiceContent9TypeContent::C(
                        helper.finish_element("C", values)?,
                    ))
                }
                S::D(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_d(&mut values, value)?;
                    }
                    Ok(super::ChoiceChoiceContent9TypeContent::D(
                        helper.finish_element("D", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_c(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"C")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_d(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"D")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_c<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceChoiceContent9TypeContentDeserializerState as S;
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
                Self::store_c(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_c(&mut values, data)?;
                    let data = Self::finish_state(helper, S::C(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::C(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_d<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceChoiceContent9TypeContentDeserializerState as S;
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
                Self::store_d(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_d(&mut values, data)?;
                    let data = Self::finish_state(helper, S::D(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::D(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceChoiceContent9TypeContent>
        for ChoiceChoiceContent9TypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceChoiceContent9TypeContent> {
            let deserializer = Self {
                state__: Box::new(ChoiceChoiceContent9TypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        ChoiceChoiceContent9TypeContentDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::ChoiceChoiceContent9TypeContent> {
            use ChoiceChoiceContent9TypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::C(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_c(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::D(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_d(helper, values, fallback, output)? {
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
                    (S::C(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"C",
                            false,
                        )?;
                        match self.handle_c(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::D(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"D",
                            false,
                        )?;
                        match self.handle_d(helper, values, fallback, output)? {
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
        ) -> Result<super::ChoiceChoiceContent9TypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ChoiceExtendedContent2TypeDeserializer {
        content: Option<super::ChoiceExtendedContent2TypeContent>,
        state__: Box<ChoiceExtendedContent2TypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ChoiceExtendedContent2TypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::ChoiceExtendedContent2TypeContent as WithDeserializer>::Deserializer),
        Done__,
        Unknown__,
    }
    impl ChoiceExtendedContent2TypeDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ChoiceExtendedContent2TypeDeserializerState,
        ) -> Result<(), Error> {
            if let ChoiceExtendedContent2TypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(
            &mut self,
            value: super::ChoiceExtendedContent2TypeContent,
        ) -> Result<(), Error> {
            if self.content.is_some() {
                Err(ErrorKind::DuplicateContent)?;
            }
            self.content = Some(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceExtendedContent2TypeContent>,
            fallback: &mut Option<ChoiceExtendedContent2TypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceExtendedContent2TypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Init__;
                return Ok(ElementHandlerOutput::break_(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Content__(deserializer);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceExtendedContent2Type>
        for ChoiceExtendedContent2TypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceExtendedContent2Type> {
            let deserializer = Self {
                content: None,
                state__: Box::new(ChoiceExtendedContent2TypeDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        ChoiceExtendedContent2TypeDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::ChoiceExtendedContent2Type> {
            use ChoiceExtendedContent2TypeDeserializerState as S;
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
                    (_, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::ChoiceExtendedContent2TypeContent as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = match &*self.state__ {
                S::Done__ => DeserializerArtifact::Data(self.finish(helper)?),
                _ => DeserializerArtifact::Deserializer(self),
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ChoiceExtendedContent2Type, Error> {
            let state = replace(
                &mut *self.state__,
                ChoiceExtendedContent2TypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ChoiceExtendedContent2Type {
                content: helper.finish_content(self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceExtendedContent2TypeContentDeserializer {
        state__: Box<ChoiceExtendedContent2TypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ChoiceExtendedContent2TypeContentDeserializerState {
        Init__,
        A(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        B(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ChoiceExtendedContent2TypeContent),
        Unknown__,
    }
    impl ChoiceExtendedContent2TypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"A")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_a(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"B")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_b(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ChoiceExtendedContent2TypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ChoiceExtendedContent2TypeContentDeserializerState,
        ) -> Result<super::ChoiceExtendedContent2TypeContent, Error> {
            use ChoiceExtendedContent2TypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::A(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_a(&mut values, value)?;
                    }
                    Ok(super::ChoiceExtendedContent2TypeContent::A(
                        helper.finish_element("A", values)?,
                    ))
                }
                S::B(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_b(&mut values, value)?;
                    }
                    Ok(super::ChoiceExtendedContent2TypeContent::B(
                        helper.finish_element("B", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_a(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"A")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_b(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"B")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_a<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceExtendedContent2TypeContentDeserializerState as S;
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
                Self::store_a(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_a(&mut values, data)?;
                    let data = Self::finish_state(helper, S::A(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::A(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_b<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceExtendedContent2TypeContentDeserializerState as S;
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
                Self::store_b(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_b(&mut values, data)?;
                    let data = Self::finish_state(helper, S::B(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::B(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceExtendedContent2TypeContent>
        for ChoiceExtendedContent2TypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceExtendedContent2TypeContent> {
            let deserializer = Self {
                state__: Box::new(ChoiceExtendedContent2TypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        ChoiceExtendedContent2TypeContentDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::ChoiceExtendedContent2TypeContent> {
            use ChoiceExtendedContent2TypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::A(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_b(helper, values, fallback, output)? {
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
                    (S::A(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"A",
                            false,
                        )?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"B",
                            false,
                        )?;
                        match self.handle_b(helper, values, fallback, output)? {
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
        ) -> Result<super::ChoiceExtendedContent2TypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct GroupExtendedContent25TypeDeserializer {
        content: Option<super::GroupExtendedContent25TypeContent>,
        state__: Box<GroupExtendedContent25TypeDeserializerState>,
    }
    #[derive(Debug)]
    enum GroupExtendedContent25TypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::GroupExtendedContent25TypeContent as WithDeserializer>::Deserializer),
        Done__,
        Unknown__,
    }
    impl GroupExtendedContent25TypeDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: GroupExtendedContent25TypeDeserializerState,
        ) -> Result<(), Error> {
            if let GroupExtendedContent25TypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(
            &mut self,
            value: super::GroupExtendedContent25TypeContent,
        ) -> Result<(), Error> {
            if self.content.is_some() {
                Err(ErrorKind::DuplicateContent)?;
            }
            self.content = Some(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::GroupExtendedContent25TypeContent>,
            fallback: &mut Option<GroupExtendedContent25TypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupExtendedContent25TypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Init__;
                return Ok(ElementHandlerOutput::break_(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Content__(deserializer);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::GroupExtendedContent25Type>
        for GroupExtendedContent25TypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupExtendedContent25Type> {
            let deserializer = Self {
                content: None,
                state__: Box::new(GroupExtendedContent25TypeDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        GroupExtendedContent25TypeDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::GroupExtendedContent25Type> {
            use GroupExtendedContent25TypeDeserializerState as S;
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
                    (_, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::GroupExtendedContent25TypeContent as WithDeserializer>::init(
                                helper, event,
                            )?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = match &*self.state__ {
                S::Done__ => DeserializerArtifact::Data(self.finish(helper)?),
                _ => DeserializerArtifact::Deserializer(self),
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::GroupExtendedContent25Type, Error> {
            let state = replace(
                &mut *self.state__,
                GroupExtendedContent25TypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::GroupExtendedContent25Type {
                content: helper.finish_content(self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct GroupExtendedContent25TypeContentDeserializer {
        state__: Box<GroupExtendedContent25TypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum GroupExtendedContent25TypeContentDeserializerState {
        Init__,
        A(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        B(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        Done__(super::GroupExtendedContent25TypeContent),
        Unknown__,
    }
    impl GroupExtendedContent25TypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"A")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_a(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"B")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_b(helper, Default::default(), None, output);
                }
            }
            *self.state__ = GroupExtendedContent25TypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: GroupExtendedContent25TypeContentDeserializerState,
        ) -> Result<super::GroupExtendedContent25TypeContent, Error> {
            use GroupExtendedContent25TypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::A(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_a(&mut values, value)?;
                    }
                    Ok(super::GroupExtendedContent25TypeContent::A(
                        helper.finish_element("A", values)?,
                    ))
                }
                S::B(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_b(&mut values, value)?;
                    }
                    Ok(super::GroupExtendedContent25TypeContent::B(
                        helper.finish_element("B", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_a(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"A")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_b(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"B")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_a<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupExtendedContent25TypeContentDeserializerState as S;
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
                Self::store_a(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_a(&mut values, data)?;
                    let data = Self::finish_state(helper, S::A(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::A(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_b<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupExtendedContent25TypeContentDeserializerState as S;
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
                Self::store_b(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_b(&mut values, data)?;
                    let data = Self::finish_state(helper, S::B(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::B(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::GroupExtendedContent25TypeContent>
        for GroupExtendedContent25TypeContentDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupExtendedContent25TypeContent> {
            let deserializer = Self {
                state__: Box::new(GroupExtendedContent25TypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        GroupExtendedContent25TypeContentDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::GroupExtendedContent25TypeContent> {
            use GroupExtendedContent25TypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::A(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_b(helper, values, fallback, output)? {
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
                    (S::A(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"A",
                            false,
                        )?;
                        match self.handle_a(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::B(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"B",
                            false,
                        )?;
                        match self.handle_b(helper, values, fallback, output)? {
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
        ) -> Result<super::GroupExtendedContent25TypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct GroupExtendedSequenceGroupTypeDeserializer {
        c: Option<String>,
        d: Option<String>,
        state__: Box<GroupExtendedSequenceGroupTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum GroupExtendedSequenceGroupTypeDeserializerState {
        Init__,
        C(Option<<String as WithDeserializer>::Deserializer>),
        D(Option<<String as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl GroupExtendedSequenceGroupTypeDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: GroupExtendedSequenceGroupTypeDeserializerState,
        ) -> Result<(), Error> {
            use GroupExtendedSequenceGroupTypeDeserializerState as S;
            match state {
                S::C(Some(deserializer)) => self.store_c(deserializer.finish(helper)?)?,
                S::D(Some(deserializer)) => self.store_d(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_c(&mut self, value: String) -> Result<(), Error> {
            if self.c.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"C")))?;
            }
            self.c = Some(value);
            Ok(())
        }
        fn store_d(&mut self, value: String) -> Result<(), Error> {
            if self.d.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"D")))?;
            }
            self.d = Some(value);
            Ok(())
        }
        fn handle_c<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<GroupExtendedSequenceGroupTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupExtendedSequenceGroupTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::C(None));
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
                    self.store_c(data)?;
                    *self.state__ = S::D(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::C(Some(deserializer)));
                    *self.state__ = S::D(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_d<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<GroupExtendedSequenceGroupTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use GroupExtendedSequenceGroupTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::D(None));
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
                    self.store_d(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::D(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::GroupExtendedSequenceGroupType>
        for GroupExtendedSequenceGroupTypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::GroupExtendedSequenceGroupType> {
            let deserializer = Self {
                c: None,
                d: None,
                state__: Box::new(GroupExtendedSequenceGroupTypeDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        GroupExtendedSequenceGroupTypeDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::GroupExtendedSequenceGroupType> {
            use GroupExtendedSequenceGroupTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::C(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_c(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::D(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_d(helper, output, &mut fallback)? {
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
                        *self.state__ = S::C(None);
                        event
                    }
                    (S::C(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"C",
                            false,
                        )?;
                        match self.handle_c(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::D(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"D",
                            false,
                        )?;
                        match self.handle_d(helper, output, &mut fallback)? {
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
        ) -> Result<super::GroupExtendedSequenceGroupType, Error> {
            let state = replace(
                &mut *self.state__,
                GroupExtendedSequenceGroupTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::GroupExtendedSequenceGroupType {
                c: helper.finish_element("C", self.c)?,
                d: helper.finish_element("D", self.d)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct RepeatExtendedContent21TypeDeserializer {
        a: Option<i32>,
        b: Option<i32>,
        state__: Box<RepeatExtendedContent21TypeDeserializerState>,
    }
    #[derive(Debug)]
    enum RepeatExtendedContent21TypeDeserializerState {
        Init__,
        A(Option<<i32 as WithDeserializer>::Deserializer>),
        B(Option<<i32 as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl RepeatExtendedContent21TypeDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: RepeatExtendedContent21TypeDeserializerState,
        ) -> Result<(), Error> {
            use RepeatExtendedContent21TypeDeserializerState as S;
            match state {
                S::A(Some(deserializer)) => self.store_a(deserializer.finish(helper)?)?,
                S::B(Some(deserializer)) => self.store_b(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_a(&mut self, value: i32) -> Result<(), Error> {
            if self.a.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"a")))?;
            }
            self.a = Some(value);
            Ok(())
        }
        fn store_b(&mut self, value: i32) -> Result<(), Error> {
            if self.b.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"b")))?;
            }
            self.b = Some(value);
            Ok(())
        }
        fn handle_a<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<RepeatExtendedContent21TypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RepeatExtendedContent21TypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::A(None));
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
                    self.store_a(data)?;
                    *self.state__ = S::B(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::A(Some(deserializer)));
                    *self.state__ = S::B(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_b<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<RepeatExtendedContent21TypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RepeatExtendedContent21TypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::B(None));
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
                    self.store_b(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::B(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RepeatExtendedContent21Type>
        for RepeatExtendedContent21TypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RepeatExtendedContent21Type> {
            let deserializer = Self {
                a: None,
                b: None,
                state__: Box::new(RepeatExtendedContent21TypeDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        RepeatExtendedContent21TypeDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::RepeatExtendedContent21Type> {
            use RepeatExtendedContent21TypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::A(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_a(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::B(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_b(helper, output, &mut fallback)? {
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
                        *self.state__ = S::A(None);
                        event
                    }
                    (S::A(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"a",
                            false,
                        )?;
                        match self.handle_a(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::B(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"b",
                            false,
                        )?;
                        match self.handle_b(helper, output, &mut fallback)? {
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
        ) -> Result<super::RepeatExtendedContent21Type, Error> {
            let state = replace(
                &mut *self.state__,
                RepeatExtendedContent21TypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::RepeatExtendedContent21Type {
                a: helper.finish_element("a", self.a)?,
                b: helper.finish_element("b", self.b)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SequenceExtendedContent17TypeDeserializer {
        e: Option<i32>,
        state__: Box<SequenceExtendedContent17TypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SequenceExtendedContent17TypeDeserializerState {
        Init__,
        E(Option<<i32 as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl SequenceExtendedContent17TypeDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SequenceExtendedContent17TypeDeserializerState,
        ) -> Result<(), Error> {
            use SequenceExtendedContent17TypeDeserializerState as S;
            match state {
                S::E(Some(deserializer)) => self.store_e(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_e(&mut self, value: i32) -> Result<(), Error> {
            if self.e.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"e")))?;
            }
            self.e = Some(value);
            Ok(())
        }
        fn handle_e<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<SequenceExtendedContent17TypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceExtendedContent17TypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::E(None));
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
                    self.store_e(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::E(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SequenceExtendedContent17Type>
        for SequenceExtendedContent17TypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SequenceExtendedContent17Type> {
            let deserializer = Self {
                e: None,
                state__: Box::new(SequenceExtendedContent17TypeDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        SequenceExtendedContent17TypeDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::SequenceExtendedContent17Type> {
            use SequenceExtendedContent17TypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::E(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_e(helper, output, &mut fallback)? {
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
                        *self.state__ = S::E(None);
                        event
                    }
                    (S::E(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"e",
                            false,
                        )?;
                        match self.handle_e(helper, output, &mut fallback)? {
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
        ) -> Result<super::SequenceExtendedContent17Type, Error> {
            let state = replace(
                &mut *self.state__,
                SequenceExtendedContent17TypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SequenceExtendedContent17Type {
                e: helper.finish_element("e", self.e)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SequenceRestrictedContent19TypeDeserializer {
        z: Option<i32>,
        state__: Box<SequenceRestrictedContent19TypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SequenceRestrictedContent19TypeDeserializerState {
        Init__,
        Z(Option<<i32 as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl SequenceRestrictedContent19TypeDeserializer {
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SequenceRestrictedContent19TypeDeserializerState,
        ) -> Result<(), Error> {
            use SequenceRestrictedContent19TypeDeserializerState as S;
            match state {
                S::Z(Some(deserializer)) => self.store_z(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_z(&mut self, value: i32) -> Result<(), Error> {
            if self.z.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"z")))?;
            }
            self.z = Some(value);
            Ok(())
        }
        fn handle_z<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<SequenceRestrictedContent19TypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SequenceRestrictedContent19TypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Z(None));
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
                    self.store_z(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Z(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SequenceRestrictedContent19Type>
        for SequenceRestrictedContent19TypeDeserializer
    {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SequenceRestrictedContent19Type> {
            let deserializer = Self {
                z: None,
                state__: Box::new(SequenceRestrictedContent19TypeDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(
                        &*x.state__,
                        SequenceRestrictedContent19TypeDeserializerState::Init__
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
        ) -> DeserializerResult<'de, super::SequenceRestrictedContent19Type> {
            use SequenceRestrictedContent19TypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Z(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_z(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Z(None);
                        event
                    }
                    (S::Z(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"z",
                            false,
                        )?;
                        match self.handle_z(helper, output, &mut fallback)? {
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
        ) -> Result<super::SequenceRestrictedContent19Type, Error> {
            let state = replace(
                &mut *self.state__,
                SequenceRestrictedContent19TypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::SequenceRestrictedContent19Type {
                z: helper.finish_element("z", self.z)?,
            })
        }
    }
}
pub mod quick_xml_serialize {
    use xsd_parser_runtime::quick_xml::{
        BytesEnd, BytesStart, ElementNamespace, Error, Event, IterSerializer, SerializeHelper,
        Serializer, WithSerializer,
    };
    #[derive(Debug)]
    pub struct AnyTypeSerializer<'ser> {
        pub(super) value: &'ser super::AnyType,
        pub(super) state: Box<AnyTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum AnyTypeSerializerState<'ser> {
        Init__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> AnyTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    AnyTypeSerializerState::Init__ => {
                        *self.state = AnyTypeSerializerState::Done__;
                        let namespace = if self.is_root {
                            ElementNamespace::Namespace(super::NS_XS)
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
                        helper.end_ns_scope();
                        return Ok(Some(Event::Empty(bytes)));
                    }
                    AnyTypeSerializerState::Done__ => return Ok(None),
                    AnyTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for AnyTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = AnyTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct AllBaseTypeSerializer<'ser> {
        pub(super) value: &'ser super::AllBaseType,
        pub(super) state: Box<AllBaseTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum AllBaseTypeSerializerState<'ser> {
        Init__,
        X(<i32 as WithSerializer>::Serializer<'ser>),
        Y(IterSerializer<'ser, Option<&'ser i32>, i32>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> AllBaseTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    AllBaseTypeSerializerState::Init__ => {
                        *self.state = AllBaseTypeSerializerState::X(
                            WithSerializer::serializer_with_namespace(
                                &self.value.x,
                                Some("tns:x"),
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    AllBaseTypeSerializerState::X(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = AllBaseTypeSerializerState::Y(
                                IterSerializer::new(self.value.y.as_ref(), Some("tns:y"), false)
                                    .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
                            )
                        }
                    },
                    AllBaseTypeSerializerState::Y(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = AllBaseTypeSerializerState::End__,
                    },
                    AllBaseTypeSerializerState::End__ => {
                        *self.state = AllBaseTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    AllBaseTypeSerializerState::Done__ => return Ok(None),
                    AllBaseTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for AllBaseTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = AllBaseTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct AllExtendedTypeSerializer<'ser> {
        pub(super) value: &'ser super::AllExtendedType,
        pub(super) state: Box<AllExtendedTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum AllExtendedTypeSerializerState<'ser> {
        Init__,
        X(<i32 as WithSerializer>::Serializer<'ser>),
        Y(IterSerializer<'ser, Option<&'ser i32>, i32>),
        Z(<i32 as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> AllExtendedTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    AllExtendedTypeSerializerState::Init__ => {
                        *self.state = AllExtendedTypeSerializerState::X(
                            WithSerializer::serializer_with_namespace(
                                &self.value.x,
                                Some("tns:x"),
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    AllExtendedTypeSerializerState::X(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = AllExtendedTypeSerializerState::Y(
                                IterSerializer::new(self.value.y.as_ref(), Some("tns:y"), false)
                                    .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
                            )
                        }
                    },
                    AllExtendedTypeSerializerState::Y(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = AllExtendedTypeSerializerState::Z(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.z,
                                    Some("tns:z"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    AllExtendedTypeSerializerState::Z(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = AllExtendedTypeSerializerState::End__,
                    },
                    AllExtendedTypeSerializerState::End__ => {
                        *self.state = AllExtendedTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    AllExtendedTypeSerializerState::Done__ => return Ok(None),
                    AllExtendedTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for AllExtendedTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = AllExtendedTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceBaseTypeSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceBaseType,
        pub(super) state: Box<ChoiceBaseTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceBaseTypeSerializerState<'ser> {
        Init__,
        Content__(<super::ChoiceBaseTypeContent as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceBaseTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceBaseTypeSerializerState::Init__ => {
                        *self.state = ChoiceBaseTypeSerializerState::Content__(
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    ChoiceBaseTypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceBaseTypeSerializerState::End__,
                        }
                    }
                    ChoiceBaseTypeSerializerState::End__ => {
                        *self.state = ChoiceBaseTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ChoiceBaseTypeSerializerState::Done__ => return Ok(None),
                    ChoiceBaseTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceBaseTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceBaseTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceBaseTypeContentSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceBaseTypeContent,
        pub(super) state: Box<ChoiceBaseTypeContentSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceBaseTypeContentSerializerState<'ser> {
        Init__,
        A(<String as WithSerializer>::Serializer<'ser>),
        B(<String as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceBaseTypeContentSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceBaseTypeContentSerializerState::Init__ => match self.value {
                        super::ChoiceBaseTypeContent::A(x) => {
                            *self.state = ChoiceBaseTypeContentSerializerState::A(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:A"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                        super::ChoiceBaseTypeContent::B(x) => {
                            *self.state = ChoiceBaseTypeContentSerializerState::B(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:B"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    ChoiceBaseTypeContentSerializerState::A(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceBaseTypeContentSerializerState::Done__,
                        }
                    }
                    ChoiceBaseTypeContentSerializerState::B(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceBaseTypeContentSerializerState::Done__,
                        }
                    }
                    ChoiceBaseTypeContentSerializerState::Done__ => return Ok(None),
                    ChoiceBaseTypeContentSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceBaseTypeContentSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceBaseTypeContentSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceChoiceTypeSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceChoiceType,
        pub(super) state: Box<ChoiceChoiceTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceChoiceTypeSerializerState<'ser> {
        Init__,
        Content10(<super::ChoiceChoiceContent8Type as WithSerializer>::Serializer<'ser>),
        Content9(<super::ChoiceChoiceContent9Type as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceChoiceTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceChoiceTypeSerializerState::Init__ => {
                        *self.state = ChoiceChoiceTypeSerializerState::Content10(
                            WithSerializer::serializer_with_namespace(
                                &self.value.content10,
                                Some("Content10"),
                                ElementNamespace::None,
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    ChoiceChoiceTypeSerializerState::Content10(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ChoiceChoiceTypeSerializerState::Content9(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.content9,
                                        Some("Content9"),
                                        ElementNamespace::None,
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    ChoiceChoiceTypeSerializerState::Content9(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceChoiceTypeSerializerState::End__,
                        }
                    }
                    ChoiceChoiceTypeSerializerState::End__ => {
                        *self.state = ChoiceChoiceTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ChoiceChoiceTypeSerializerState::Done__ => return Ok(None),
                    ChoiceChoiceTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceChoiceTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceChoiceTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceEmptyTypeSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceEmptyType,
        pub(super) state: Box<ChoiceEmptyTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceEmptyTypeSerializerState<'ser> {
        Init__,
        Content__(<super::ChoiceEmptyTypeContent as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceEmptyTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceEmptyTypeSerializerState::Init__ => {
                        *self.state = ChoiceEmptyTypeSerializerState::Content__(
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
                        helper.write_attrib_opt(&mut bytes, "id", &self.value.id)?;
                        return Ok(Some(Event::Start(bytes)));
                    }
                    ChoiceEmptyTypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceEmptyTypeSerializerState::End__,
                        }
                    }
                    ChoiceEmptyTypeSerializerState::End__ => {
                        *self.state = ChoiceEmptyTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ChoiceEmptyTypeSerializerState::Done__ => return Ok(None),
                    ChoiceEmptyTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceEmptyTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceEmptyTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceEmptyTypeContentSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceEmptyTypeContent,
        pub(super) state: Box<ChoiceEmptyTypeContentSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceEmptyTypeContentSerializerState<'ser> {
        Init__,
        A(<String as WithSerializer>::Serializer<'ser>),
        B(<String as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceEmptyTypeContentSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceEmptyTypeContentSerializerState::Init__ => match self.value {
                        super::ChoiceEmptyTypeContent::A(x) => {
                            *self.state = ChoiceEmptyTypeContentSerializerState::A(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:A"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                        super::ChoiceEmptyTypeContent::B(x) => {
                            *self.state = ChoiceEmptyTypeContentSerializerState::B(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:B"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    ChoiceEmptyTypeContentSerializerState::A(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceEmptyTypeContentSerializerState::Done__,
                        }
                    }
                    ChoiceEmptyTypeContentSerializerState::B(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceEmptyTypeContentSerializerState::Done__,
                        }
                    }
                    ChoiceEmptyTypeContentSerializerState::Done__ => return Ok(None),
                    ChoiceEmptyTypeContentSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceEmptyTypeContentSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceEmptyTypeContentSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceExtendedTypeSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceExtendedType,
        pub(super) state: Box<ChoiceExtendedTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceExtendedTypeSerializerState<'ser> {
        Init__,
        Content4(<super::ChoiceExtendedContent2Type as WithSerializer>::Serializer<'ser>),
        C(<String as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceExtendedTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceExtendedTypeSerializerState::Init__ => {
                        *self.state = ChoiceExtendedTypeSerializerState::Content4(
                            WithSerializer::serializer_with_namespace(
                                &self.value.content4,
                                Some("Content4"),
                                ElementNamespace::None,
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    ChoiceExtendedTypeSerializerState::Content4(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ChoiceExtendedTypeSerializerState::C(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.c,
                                        Some("tns:C"),
                                        ElementNamespace::Namespace(super::NS_TNS),
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    ChoiceExtendedTypeSerializerState::C(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = ChoiceExtendedTypeSerializerState::End__,
                    },
                    ChoiceExtendedTypeSerializerState::End__ => {
                        *self.state = ChoiceExtendedTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ChoiceExtendedTypeSerializerState::Done__ => return Ok(None),
                    ChoiceExtendedTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceExtendedTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceExtendedTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceRestrictedTypeSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceRestrictedType,
        pub(super) state: Box<ChoiceRestrictedTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceRestrictedTypeSerializerState<'ser> {
        Init__,
        Content__(<super::ChoiceRestrictedTypeContent as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceRestrictedTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceRestrictedTypeSerializerState::Init__ => {
                        *self.state = ChoiceRestrictedTypeSerializerState::Content__(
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    ChoiceRestrictedTypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceRestrictedTypeSerializerState::End__,
                        }
                    }
                    ChoiceRestrictedTypeSerializerState::End__ => {
                        *self.state = ChoiceRestrictedTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ChoiceRestrictedTypeSerializerState::Done__ => return Ok(None),
                    ChoiceRestrictedTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceRestrictedTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceRestrictedTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceRestrictedTypeContentSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceRestrictedTypeContent,
        pub(super) state: Box<ChoiceRestrictedTypeContentSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceRestrictedTypeContentSerializerState<'ser> {
        Init__,
        A(<String as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceRestrictedTypeContentSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceRestrictedTypeContentSerializerState::Init__ => match self.value {
                        super::ChoiceRestrictedTypeContent::A(x) => {
                            *self.state = ChoiceRestrictedTypeContentSerializerState::A(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:A"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    ChoiceRestrictedTypeContentSerializerState::A(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ChoiceRestrictedTypeContentSerializerState::Done__
                            }
                        }
                    }
                    ChoiceRestrictedTypeContentSerializerState::Done__ => return Ok(None),
                    ChoiceRestrictedTypeContentSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceRestrictedTypeContentSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceRestrictedTypeContentSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceTwiceTypeSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceTwiceType,
        pub(super) state: Box<ChoiceTwiceTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceTwiceTypeSerializerState<'ser> {
        Init__,
        Content4(<super::ChoiceExtendedContent2Type as WithSerializer>::Serializer<'ser>),
        C(<String as WithSerializer>::Serializer<'ser>),
        D(<String as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceTwiceTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceTwiceTypeSerializerState::Init__ => {
                        *self.state = ChoiceTwiceTypeSerializerState::Content4(
                            WithSerializer::serializer_with_namespace(
                                &self.value.content4,
                                Some("Content4"),
                                ElementNamespace::None,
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    ChoiceTwiceTypeSerializerState::Content4(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ChoiceTwiceTypeSerializerState::C(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.c,
                                        Some("tns:C"),
                                        ElementNamespace::Namespace(super::NS_TNS),
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    ChoiceTwiceTypeSerializerState::C(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = ChoiceTwiceTypeSerializerState::D(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.d,
                                    Some("tns:D"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    ChoiceTwiceTypeSerializerState::D(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = ChoiceTwiceTypeSerializerState::End__,
                    },
                    ChoiceTwiceTypeSerializerState::End__ => {
                        *self.state = ChoiceTwiceTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ChoiceTwiceTypeSerializerState::Done__ => return Ok(None),
                    ChoiceTwiceTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceTwiceTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceTwiceTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct GroupBaseTypeSerializer<'ser> {
        pub(super) value: &'ser super::GroupBaseType,
        pub(super) state: Box<GroupBaseTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum GroupBaseTypeSerializerState<'ser> {
        Init__,
        Content__(<super::GroupBaseTypeContent as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> GroupBaseTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    GroupBaseTypeSerializerState::Init__ => {
                        *self.state = GroupBaseTypeSerializerState::Content__(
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    GroupBaseTypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = GroupBaseTypeSerializerState::End__,
                        }
                    }
                    GroupBaseTypeSerializerState::End__ => {
                        *self.state = GroupBaseTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    GroupBaseTypeSerializerState::Done__ => return Ok(None),
                    GroupBaseTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for GroupBaseTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = GroupBaseTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct GroupBaseTypeContentSerializer<'ser> {
        pub(super) value: &'ser super::GroupBaseTypeContent,
        pub(super) state: Box<GroupBaseTypeContentSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum GroupBaseTypeContentSerializerState<'ser> {
        Init__,
        A(<String as WithSerializer>::Serializer<'ser>),
        B(<String as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> GroupBaseTypeContentSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    GroupBaseTypeContentSerializerState::Init__ => match self.value {
                        super::GroupBaseTypeContent::A(x) => {
                            *self.state = GroupBaseTypeContentSerializerState::A(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:A"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                        super::GroupBaseTypeContent::B(x) => {
                            *self.state = GroupBaseTypeContentSerializerState::B(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:B"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    GroupBaseTypeContentSerializerState::A(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = GroupBaseTypeContentSerializerState::Done__,
                        }
                    }
                    GroupBaseTypeContentSerializerState::B(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = GroupBaseTypeContentSerializerState::Done__,
                        }
                    }
                    GroupBaseTypeContentSerializerState::Done__ => return Ok(None),
                    GroupBaseTypeContentSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for GroupBaseTypeContentSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = GroupBaseTypeContentSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct GroupExtendedTypeSerializer<'ser> {
        pub(super) value: &'ser super::GroupExtendedType,
        pub(super) state: Box<GroupExtendedTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum GroupExtendedTypeSerializerState<'ser> {
        Init__,
        Content26(<super::GroupExtendedContent25Type as WithSerializer>::Serializer<'ser>),
        SequenceGroup(
            IterSerializer<
                'ser,
                Option<&'ser super::GroupExtendedSequenceGroupType>,
                super::GroupExtendedSequenceGroupType,
            >,
        ),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> GroupExtendedTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    GroupExtendedTypeSerializerState::Init__ => {
                        *self.state = GroupExtendedTypeSerializerState::Content26(
                            WithSerializer::serializer_with_namespace(
                                &self.value.content26,
                                Some("Content26"),
                                ElementNamespace::None,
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    GroupExtendedTypeSerializerState::Content26(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = GroupExtendedTypeSerializerState::SequenceGroup(
                                    IterSerializer::new(
                                        self.value.sequence_group.as_ref(),
                                        Some("SequenceGroup"),
                                        false,
                                    )
                                    .with_namespace(ElementNamespace::None),
                                )
                            }
                        }
                    }
                    GroupExtendedTypeSerializerState::SequenceGroup(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = GroupExtendedTypeSerializerState::End__,
                        }
                    }
                    GroupExtendedTypeSerializerState::End__ => {
                        *self.state = GroupExtendedTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    GroupExtendedTypeSerializerState::Done__ => return Ok(None),
                    GroupExtendedTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for GroupExtendedTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = GroupExtendedTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct RepeatBaseTypeSerializer<'ser> {
        pub(super) value: &'ser super::RepeatBaseType,
        pub(super) state: Box<RepeatBaseTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum RepeatBaseTypeSerializerState<'ser> {
        Init__,
        Content__(
            IterSerializer<
                'ser,
                &'ser [super::RepeatBaseTypeContent],
                super::RepeatBaseTypeContent,
            >,
        ),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> RepeatBaseTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    RepeatBaseTypeSerializerState::Init__ => {
                        *self.state = RepeatBaseTypeSerializerState::Content__(
                            IterSerializer::new(&self.value.content[..], None, false),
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    RepeatBaseTypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = RepeatBaseTypeSerializerState::End__,
                        }
                    }
                    RepeatBaseTypeSerializerState::End__ => {
                        *self.state = RepeatBaseTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    RepeatBaseTypeSerializerState::Done__ => return Ok(None),
                    RepeatBaseTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for RepeatBaseTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = RepeatBaseTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct RepeatBaseTypeContentSerializer<'ser> {
        pub(super) value: &'ser super::RepeatBaseTypeContent,
        pub(super) state: Box<RepeatBaseTypeContentSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum RepeatBaseTypeContentSerializerState<'ser> {
        Init__,
        A(<i32 as WithSerializer>::Serializer<'ser>),
        B(<i32 as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> RepeatBaseTypeContentSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    RepeatBaseTypeContentSerializerState::Init__ => {
                        *self.state = RepeatBaseTypeContentSerializerState::A(
                            WithSerializer::serializer_with_namespace(
                                &self.value.a,
                                Some("tns:a"),
                                ElementNamespace::Namespace(super::NS_TNS),
                                false,
                            )?,
                        );
                    }
                    RepeatBaseTypeContentSerializerState::A(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = RepeatBaseTypeContentSerializerState::B(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.b,
                                        Some("tns:b"),
                                        ElementNamespace::Namespace(super::NS_TNS),
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    RepeatBaseTypeContentSerializerState::B(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = RepeatBaseTypeContentSerializerState::Done__,
                        }
                    }
                    RepeatBaseTypeContentSerializerState::Done__ => return Ok(None),
                    RepeatBaseTypeContentSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for RepeatBaseTypeContentSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = RepeatBaseTypeContentSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct RepeatExtendedTypeSerializer<'ser> {
        pub(super) value: &'ser super::RepeatExtendedType,
        pub(super) state: Box<RepeatExtendedTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum RepeatExtendedTypeSerializerState<'ser> {
        Init__,
        Content23(
            IterSerializer<
                'ser,
                &'ser [super::RepeatExtendedContent21Type],
                super::RepeatExtendedContent21Type,
            >,
        ),
        C(<i32 as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> RepeatExtendedTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    RepeatExtendedTypeSerializerState::Init__ => {
                        *self.state = RepeatExtendedTypeSerializerState::Content23(
                            IterSerializer::new(
                                &self.value.content23[..],
                                Some("Content23"),
                                false,
                            )
                            .with_namespace(ElementNamespace::None),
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    RepeatExtendedTypeSerializerState::Content23(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = RepeatExtendedTypeSerializerState::C(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.c,
                                        Some("tns:c"),
                                        ElementNamespace::Namespace(super::NS_TNS),
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    RepeatExtendedTypeSerializerState::C(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = RepeatExtendedTypeSerializerState::End__,
                    },
                    RepeatExtendedTypeSerializerState::End__ => {
                        *self.state = RepeatExtendedTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    RepeatExtendedTypeSerializerState::Done__ => return Ok(None),
                    RepeatExtendedTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for RepeatExtendedTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = RepeatExtendedTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct SequenceBaseTypeSerializer<'ser> {
        pub(super) value: &'ser super::SequenceBaseType,
        pub(super) state: Box<SequenceBaseTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum SequenceBaseTypeSerializerState<'ser> {
        Init__,
        X(<i32 as WithSerializer>::Serializer<'ser>),
        Y(IterSerializer<'ser, Option<&'ser i32>, i32>),
        Z(IterSerializer<'ser, &'ser [i32], i32>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> SequenceBaseTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    SequenceBaseTypeSerializerState::Init__ => {
                        *self.state = SequenceBaseTypeSerializerState::X(
                            WithSerializer::serializer_with_namespace(
                                &self.value.x,
                                Some("tns:x"),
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
                        helper.write_attrib_opt(&mut bytes, "id", &self.value.id)?;
                        return Ok(Some(Event::Start(bytes)));
                    }
                    SequenceBaseTypeSerializerState::X(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = SequenceBaseTypeSerializerState::Y(
                                IterSerializer::new(self.value.y.as_ref(), Some("tns:y"), false)
                                    .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
                            )
                        }
                    },
                    SequenceBaseTypeSerializerState::Y(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = SequenceBaseTypeSerializerState::Z(
                                IterSerializer::new(&self.value.z[..], Some("tns:z"), false)
                                    .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
                            )
                        }
                    },
                    SequenceBaseTypeSerializerState::Z(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = SequenceBaseTypeSerializerState::End__,
                    },
                    SequenceBaseTypeSerializerState::End__ => {
                        *self.state = SequenceBaseTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    SequenceBaseTypeSerializerState::Done__ => return Ok(None),
                    SequenceBaseTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for SequenceBaseTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = SequenceBaseTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct SequenceExtendedTypeSerializer<'ser> {
        pub(super) value: &'ser super::SequenceExtendedType,
        pub(super) state: Box<SequenceExtendedTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum SequenceExtendedTypeSerializerState<'ser> {
        Init__,
        X(<i32 as WithSerializer>::Serializer<'ser>),
        Y(IterSerializer<'ser, Option<&'ser i32>, i32>),
        Z(IterSerializer<'ser, &'ser [i32], i32>),
        Content17(
            IterSerializer<
                'ser,
                &'ser [super::SequenceExtendedContent17Type],
                super::SequenceExtendedContent17Type,
            >,
        ),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> SequenceExtendedTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    SequenceExtendedTypeSerializerState::Init__ => {
                        *self.state = SequenceExtendedTypeSerializerState::X(
                            WithSerializer::serializer_with_namespace(
                                &self.value.x,
                                Some("tns:x"),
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
                        helper.write_attrib_opt(&mut bytes, "id", &self.value.id)?;
                        return Ok(Some(Event::Start(bytes)));
                    }
                    SequenceExtendedTypeSerializerState::X(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = SequenceExtendedTypeSerializerState::Y(
                                    IterSerializer::new(
                                        self.value.y.as_ref(),
                                        Some("tns:y"),
                                        false,
                                    )
                                    .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
                                )
                            }
                        }
                    }
                    SequenceExtendedTypeSerializerState::Y(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = SequenceExtendedTypeSerializerState::Z(
                                    IterSerializer::new(&self.value.z[..], Some("tns:z"), false)
                                        .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
                                )
                            }
                        }
                    }
                    SequenceExtendedTypeSerializerState::Z(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = SequenceExtendedTypeSerializerState::Content17(
                                    IterSerializer::new(
                                        &self.value.content17[..],
                                        Some("Content17"),
                                        false,
                                    )
                                    .with_namespace(ElementNamespace::None),
                                )
                            }
                        }
                    }
                    SequenceExtendedTypeSerializerState::Content17(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = SequenceExtendedTypeSerializerState::End__,
                        }
                    }
                    SequenceExtendedTypeSerializerState::End__ => {
                        *self.state = SequenceExtendedTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    SequenceExtendedTypeSerializerState::Done__ => return Ok(None),
                    SequenceExtendedTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for SequenceExtendedTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = SequenceExtendedTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct SequenceRestrictedEmptyTypeSerializer<'ser> {
        pub(super) value: &'ser super::SequenceRestrictedEmptyType,
        pub(super) state: Box<SequenceRestrictedEmptyTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum SequenceRestrictedEmptyTypeSerializerState<'ser> {
        Init__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> SequenceRestrictedEmptyTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    SequenceRestrictedEmptyTypeSerializerState::Init__ => {
                        *self.state = SequenceRestrictedEmptyTypeSerializerState::Done__;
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
                        helper.write_attrib_opt(&mut bytes, "id", &self.value.id)?;
                        helper.end_ns_scope();
                        return Ok(Some(Event::Empty(bytes)));
                    }
                    SequenceRestrictedEmptyTypeSerializerState::Done__ => return Ok(None),
                    SequenceRestrictedEmptyTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for SequenceRestrictedEmptyTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = SequenceRestrictedEmptyTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct SequenceRestrictedTypeSerializer<'ser> {
        pub(super) value: &'ser super::SequenceRestrictedType,
        pub(super) state: Box<SequenceRestrictedTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum SequenceRestrictedTypeSerializerState<'ser> {
        Init__,
        X(<i32 as WithSerializer>::Serializer<'ser>),
        Content19(<super::SequenceRestrictedContent19Type as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> SequenceRestrictedTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    SequenceRestrictedTypeSerializerState::Init__ => {
                        *self.state = SequenceRestrictedTypeSerializerState::X(
                            WithSerializer::serializer_with_namespace(
                                &self.value.x,
                                Some("tns:x"),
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
                        helper.write_attrib_opt(&mut bytes, "id", &self.value.id)?;
                        return Ok(Some(Event::Start(bytes)));
                    }
                    SequenceRestrictedTypeSerializerState::X(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = SequenceRestrictedTypeSerializerState::Content19(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.content19,
                                        Some("Content19"),
                                        ElementNamespace::None,
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    SequenceRestrictedTypeSerializerState::Content19(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = SequenceRestrictedTypeSerializerState::End__,
                        }
                    }
                    SequenceRestrictedTypeSerializerState::End__ => {
                        *self.state = SequenceRestrictedTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    SequenceRestrictedTypeSerializerState::Done__ => return Ok(None),
                    SequenceRestrictedTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for SequenceRestrictedTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = SequenceRestrictedTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceChoiceContent8TypeSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceChoiceContent8Type,
        pub(super) state: Box<ChoiceChoiceContent8TypeSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceChoiceContent8TypeSerializerState<'ser> {
        Init__,
        Content__(<super::ChoiceChoiceContent8TypeContent as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceChoiceContent8TypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceChoiceContent8TypeSerializerState::Init__ => {
                        *self.state = ChoiceChoiceContent8TypeSerializerState::Content__(
                            WithSerializer::serializer(&self.value.content, None, false)?,
                        );
                    }
                    ChoiceChoiceContent8TypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceChoiceContent8TypeSerializerState::Done__,
                        }
                    }
                    ChoiceChoiceContent8TypeSerializerState::Done__ => return Ok(None),
                    ChoiceChoiceContent8TypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceChoiceContent8TypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceChoiceContent8TypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceChoiceContent8TypeContentSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceChoiceContent8TypeContent,
        pub(super) state: Box<ChoiceChoiceContent8TypeContentSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceChoiceContent8TypeContentSerializerState<'ser> {
        Init__,
        A(<String as WithSerializer>::Serializer<'ser>),
        B(<String as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceChoiceContent8TypeContentSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceChoiceContent8TypeContentSerializerState::Init__ => match self.value {
                        super::ChoiceChoiceContent8TypeContent::A(x) => {
                            *self.state = ChoiceChoiceContent8TypeContentSerializerState::A(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:A"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                        super::ChoiceChoiceContent8TypeContent::B(x) => {
                            *self.state = ChoiceChoiceContent8TypeContentSerializerState::B(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:B"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    ChoiceChoiceContent8TypeContentSerializerState::A(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ChoiceChoiceContent8TypeContentSerializerState::Done__
                            }
                        }
                    }
                    ChoiceChoiceContent8TypeContentSerializerState::B(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ChoiceChoiceContent8TypeContentSerializerState::Done__
                            }
                        }
                    }
                    ChoiceChoiceContent8TypeContentSerializerState::Done__ => return Ok(None),
                    ChoiceChoiceContent8TypeContentSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceChoiceContent8TypeContentSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceChoiceContent8TypeContentSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceChoiceContent9TypeSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceChoiceContent9Type,
        pub(super) state: Box<ChoiceChoiceContent9TypeSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceChoiceContent9TypeSerializerState<'ser> {
        Init__,
        Content__(<super::ChoiceChoiceContent9TypeContent as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceChoiceContent9TypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceChoiceContent9TypeSerializerState::Init__ => {
                        *self.state = ChoiceChoiceContent9TypeSerializerState::Content__(
                            WithSerializer::serializer(&self.value.content, None, false)?,
                        );
                    }
                    ChoiceChoiceContent9TypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceChoiceContent9TypeSerializerState::Done__,
                        }
                    }
                    ChoiceChoiceContent9TypeSerializerState::Done__ => return Ok(None),
                    ChoiceChoiceContent9TypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceChoiceContent9TypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceChoiceContent9TypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceChoiceContent9TypeContentSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceChoiceContent9TypeContent,
        pub(super) state: Box<ChoiceChoiceContent9TypeContentSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceChoiceContent9TypeContentSerializerState<'ser> {
        Init__,
        C(<String as WithSerializer>::Serializer<'ser>),
        D(<String as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceChoiceContent9TypeContentSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceChoiceContent9TypeContentSerializerState::Init__ => match self.value {
                        super::ChoiceChoiceContent9TypeContent::C(x) => {
                            *self.state = ChoiceChoiceContent9TypeContentSerializerState::C(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:C"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                        super::ChoiceChoiceContent9TypeContent::D(x) => {
                            *self.state = ChoiceChoiceContent9TypeContentSerializerState::D(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:D"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    ChoiceChoiceContent9TypeContentSerializerState::C(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ChoiceChoiceContent9TypeContentSerializerState::Done__
                            }
                        }
                    }
                    ChoiceChoiceContent9TypeContentSerializerState::D(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ChoiceChoiceContent9TypeContentSerializerState::Done__
                            }
                        }
                    }
                    ChoiceChoiceContent9TypeContentSerializerState::Done__ => return Ok(None),
                    ChoiceChoiceContent9TypeContentSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceChoiceContent9TypeContentSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceChoiceContent9TypeContentSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceExtendedContent2TypeSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceExtendedContent2Type,
        pub(super) state: Box<ChoiceExtendedContent2TypeSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceExtendedContent2TypeSerializerState<'ser> {
        Init__,
        Content__(<super::ChoiceExtendedContent2TypeContent as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceExtendedContent2TypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceExtendedContent2TypeSerializerState::Init__ => {
                        *self.state = ChoiceExtendedContent2TypeSerializerState::Content__(
                            WithSerializer::serializer(&self.value.content, None, false)?,
                        );
                    }
                    ChoiceExtendedContent2TypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ChoiceExtendedContent2TypeSerializerState::Done__,
                        }
                    }
                    ChoiceExtendedContent2TypeSerializerState::Done__ => return Ok(None),
                    ChoiceExtendedContent2TypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceExtendedContent2TypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceExtendedContent2TypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceExtendedContent2TypeContentSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceExtendedContent2TypeContent,
        pub(super) state: Box<ChoiceExtendedContent2TypeContentSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceExtendedContent2TypeContentSerializerState<'ser> {
        Init__,
        A(<String as WithSerializer>::Serializer<'ser>),
        B(<String as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceExtendedContent2TypeContentSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceExtendedContent2TypeContentSerializerState::Init__ => match self.value {
                        super::ChoiceExtendedContent2TypeContent::A(x) => {
                            *self.state = ChoiceExtendedContent2TypeContentSerializerState::A(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:A"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                        super::ChoiceExtendedContent2TypeContent::B(x) => {
                            *self.state = ChoiceExtendedContent2TypeContentSerializerState::B(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:B"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    ChoiceExtendedContent2TypeContentSerializerState::A(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state =
                                    ChoiceExtendedContent2TypeContentSerializerState::Done__
                            }
                        }
                    }
                    ChoiceExtendedContent2TypeContentSerializerState::B(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state =
                                    ChoiceExtendedContent2TypeContentSerializerState::Done__
                            }
                        }
                    }
                    ChoiceExtendedContent2TypeContentSerializerState::Done__ => return Ok(None),
                    ChoiceExtendedContent2TypeContentSerializerState::Phantom__(_) => {
                        unreachable!()
                    }
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceExtendedContent2TypeContentSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceExtendedContent2TypeContentSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct GroupExtendedContent25TypeSerializer<'ser> {
        pub(super) value: &'ser super::GroupExtendedContent25Type,
        pub(super) state: Box<GroupExtendedContent25TypeSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum GroupExtendedContent25TypeSerializerState<'ser> {
        Init__,
        Content__(<super::GroupExtendedContent25TypeContent as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> GroupExtendedContent25TypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    GroupExtendedContent25TypeSerializerState::Init__ => {
                        *self.state = GroupExtendedContent25TypeSerializerState::Content__(
                            WithSerializer::serializer(&self.value.content, None, false)?,
                        );
                    }
                    GroupExtendedContent25TypeSerializerState::Content__(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = GroupExtendedContent25TypeSerializerState::Done__,
                        }
                    }
                    GroupExtendedContent25TypeSerializerState::Done__ => return Ok(None),
                    GroupExtendedContent25TypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for GroupExtendedContent25TypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = GroupExtendedContent25TypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct GroupExtendedContent25TypeContentSerializer<'ser> {
        pub(super) value: &'ser super::GroupExtendedContent25TypeContent,
        pub(super) state: Box<GroupExtendedContent25TypeContentSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum GroupExtendedContent25TypeContentSerializerState<'ser> {
        Init__,
        A(<String as WithSerializer>::Serializer<'ser>),
        B(<String as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> GroupExtendedContent25TypeContentSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    GroupExtendedContent25TypeContentSerializerState::Init__ => match self.value {
                        super::GroupExtendedContent25TypeContent::A(x) => {
                            *self.state = GroupExtendedContent25TypeContentSerializerState::A(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:A"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                        super::GroupExtendedContent25TypeContent::B(x) => {
                            *self.state = GroupExtendedContent25TypeContentSerializerState::B(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:B"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    GroupExtendedContent25TypeContentSerializerState::A(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state =
                                    GroupExtendedContent25TypeContentSerializerState::Done__
                            }
                        }
                    }
                    GroupExtendedContent25TypeContentSerializerState::B(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state =
                                    GroupExtendedContent25TypeContentSerializerState::Done__
                            }
                        }
                    }
                    GroupExtendedContent25TypeContentSerializerState::Done__ => return Ok(None),
                    GroupExtendedContent25TypeContentSerializerState::Phantom__(_) => {
                        unreachable!()
                    }
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for GroupExtendedContent25TypeContentSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = GroupExtendedContent25TypeContentSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct GroupExtendedSequenceGroupTypeSerializer<'ser> {
        pub(super) value: &'ser super::GroupExtendedSequenceGroupType,
        pub(super) state: Box<GroupExtendedSequenceGroupTypeSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum GroupExtendedSequenceGroupTypeSerializerState<'ser> {
        Init__,
        C(<String as WithSerializer>::Serializer<'ser>),
        D(<String as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> GroupExtendedSequenceGroupTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    GroupExtendedSequenceGroupTypeSerializerState::Init__ => {
                        *self.state = GroupExtendedSequenceGroupTypeSerializerState::C(
                            WithSerializer::serializer_with_namespace(
                                &self.value.c,
                                Some("tns:C"),
                                ElementNamespace::Namespace(super::NS_TNS),
                                false,
                            )?,
                        );
                    }
                    GroupExtendedSequenceGroupTypeSerializerState::C(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = GroupExtendedSequenceGroupTypeSerializerState::D(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.d,
                                        Some("tns:D"),
                                        ElementNamespace::Namespace(super::NS_TNS),
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    GroupExtendedSequenceGroupTypeSerializerState::D(x) => match x
                        .next(helper)
                        .transpose()?
                    {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = GroupExtendedSequenceGroupTypeSerializerState::Done__,
                    },
                    GroupExtendedSequenceGroupTypeSerializerState::Done__ => return Ok(None),
                    GroupExtendedSequenceGroupTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for GroupExtendedSequenceGroupTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = GroupExtendedSequenceGroupTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct RepeatExtendedContent21TypeSerializer<'ser> {
        pub(super) value: &'ser super::RepeatExtendedContent21Type,
        pub(super) state: Box<RepeatExtendedContent21TypeSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum RepeatExtendedContent21TypeSerializerState<'ser> {
        Init__,
        A(<i32 as WithSerializer>::Serializer<'ser>),
        B(<i32 as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> RepeatExtendedContent21TypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    RepeatExtendedContent21TypeSerializerState::Init__ => {
                        *self.state = RepeatExtendedContent21TypeSerializerState::A(
                            WithSerializer::serializer_with_namespace(
                                &self.value.a,
                                Some("tns:a"),
                                ElementNamespace::Namespace(super::NS_TNS),
                                false,
                            )?,
                        );
                    }
                    RepeatExtendedContent21TypeSerializerState::A(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = RepeatExtendedContent21TypeSerializerState::B(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.b,
                                        Some("tns:b"),
                                        ElementNamespace::Namespace(super::NS_TNS),
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    RepeatExtendedContent21TypeSerializerState::B(x) => match x
                        .next(helper)
                        .transpose()?
                    {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = RepeatExtendedContent21TypeSerializerState::Done__,
                    },
                    RepeatExtendedContent21TypeSerializerState::Done__ => return Ok(None),
                    RepeatExtendedContent21TypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for RepeatExtendedContent21TypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = RepeatExtendedContent21TypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct SequenceExtendedContent17TypeSerializer<'ser> {
        pub(super) value: &'ser super::SequenceExtendedContent17Type,
        pub(super) state: Box<SequenceExtendedContent17TypeSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum SequenceExtendedContent17TypeSerializerState<'ser> {
        Init__,
        E(<i32 as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> SequenceExtendedContent17TypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    SequenceExtendedContent17TypeSerializerState::Init__ => {
                        *self.state = SequenceExtendedContent17TypeSerializerState::E(
                            WithSerializer::serializer_with_namespace(
                                &self.value.e,
                                Some("tns:e"),
                                ElementNamespace::Namespace(super::NS_TNS),
                                false,
                            )?,
                        );
                    }
                    SequenceExtendedContent17TypeSerializerState::E(x) => match x
                        .next(helper)
                        .transpose()?
                    {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = SequenceExtendedContent17TypeSerializerState::Done__,
                    },
                    SequenceExtendedContent17TypeSerializerState::Done__ => return Ok(None),
                    SequenceExtendedContent17TypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for SequenceExtendedContent17TypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = SequenceExtendedContent17TypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct SequenceRestrictedContent19TypeSerializer<'ser> {
        pub(super) value: &'ser super::SequenceRestrictedContent19Type,
        pub(super) state: Box<SequenceRestrictedContent19TypeSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum SequenceRestrictedContent19TypeSerializerState<'ser> {
        Init__,
        Z(<i32 as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> SequenceRestrictedContent19TypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    SequenceRestrictedContent19TypeSerializerState::Init__ => {
                        *self.state = SequenceRestrictedContent19TypeSerializerState::Z(
                            WithSerializer::serializer_with_namespace(
                                &self.value.z,
                                Some("tns:z"),
                                ElementNamespace::Namespace(super::NS_TNS),
                                false,
                            )?,
                        );
                    }
                    SequenceRestrictedContent19TypeSerializerState::Z(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = SequenceRestrictedContent19TypeSerializerState::Done__
                            }
                        }
                    }
                    SequenceRestrictedContent19TypeSerializerState::Done__ => return Ok(None),
                    SequenceRestrictedContent19TypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for SequenceRestrictedContent19TypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = SequenceRestrictedContent19TypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
}
