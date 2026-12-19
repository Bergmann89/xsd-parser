use core::fmt::Debug;
use std::borrow::Cow;
use xsd_parser_runtime::{
    misc::{Namespace, NamespacePrefix},
    quick_xml::{
        BoxedSerializer, DeserializeBytes, DeserializeHelper, ElementNamespace, Error, ErrorKind,
        RawByteStr, RootNames, SerializeBytes, SerializeHelper, WithBoxedSerializer,
        WithDeserializer, WithDeserializerFromBytes, WithSerializeToBytes, WithSerializer,
        XsiTypeSerializer,
    },
    xml::{Base64String, HexString, Nillable, NormalizedString, Token},
    AsAny,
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
#[derive(Debug)]
pub struct EntityType(pub Token);
impl SerializeBytes for EntityType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for EntityType {}
impl DeserializeBytes for EntityType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for EntityType {}
#[derive(Debug)]
pub struct IdType(pub Token);
impl SerializeBytes for IdType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for IdType {}
impl DeserializeBytes for IdType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for IdType {}
#[derive(Debug)]
pub struct IdrefType(pub Token);
impl SerializeBytes for IdrefType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for IdrefType {}
impl DeserializeBytes for IdrefType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for IdrefType {}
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
#[derive(Debug)]
pub struct NcNameType(pub Token);
impl SerializeBytes for NcNameType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for NcNameType {}
impl DeserializeBytes for NcNameType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for NcNameType {}
#[derive(Debug)]
pub struct NmtokenType(pub Token);
impl SerializeBytes for NmtokenType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for NmtokenType {}
impl DeserializeBytes for NmtokenType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for NmtokenType {}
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
#[derive(Debug)]
pub struct NotationType(pub Token);
impl SerializeBytes for NotationType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for NotationType {}
impl DeserializeBytes for NotationType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for NotationType {}
#[derive(Debug)]
pub struct NameType(pub Token);
impl SerializeBytes for NameType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for NameType {}
impl DeserializeBytes for NameType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for NameType {}
#[derive(Debug)]
pub struct QNameType(pub Token);
impl SerializeBytes for QNameType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for QNameType {}
impl DeserializeBytes for QNameType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for QNameType {}
#[derive(Debug)]
pub struct AnySimpleType(pub String);
impl SerializeBytes for AnySimpleType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for AnySimpleType {}
impl DeserializeBytes for AnySimpleType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(String::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for AnySimpleType {}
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
#[derive(Debug)]
pub struct AnyUriType(pub Token);
impl SerializeBytes for AnyUriType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for AnyUriType {}
impl DeserializeBytes for AnyUriType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for AnyUriType {}
#[derive(Debug)]
pub struct Base64BinaryType(pub Base64String);
impl SerializeBytes for Base64BinaryType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for Base64BinaryType {}
impl DeserializeBytes for Base64BinaryType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Base64String::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for Base64BinaryType {}
#[derive(Debug)]
pub struct BooleanType(pub bool);
impl SerializeBytes for BooleanType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for BooleanType {}
impl DeserializeBytes for BooleanType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(bool::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for BooleanType {}
#[derive(Debug)]
pub struct ByteType(pub i8);
impl SerializeBytes for ByteType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for ByteType {}
impl DeserializeBytes for ByteType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(i8::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for ByteType {}
#[derive(Debug)]
pub struct DateType(pub Token);
impl SerializeBytes for DateType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for DateType {}
impl DeserializeBytes for DateType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for DateType {}
#[derive(Debug)]
pub struct DateTimeType(pub Token);
impl SerializeBytes for DateTimeType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for DateTimeType {}
impl DeserializeBytes for DateTimeType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for DateTimeType {}
#[derive(Debug)]
pub struct DecimalType(pub f64);
impl SerializeBytes for DecimalType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for DecimalType {}
impl DeserializeBytes for DecimalType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(f64::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for DecimalType {}
#[derive(Debug)]
pub struct DoubleType(pub f64);
impl SerializeBytes for DoubleType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for DoubleType {}
impl DeserializeBytes for DoubleType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(f64::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for DoubleType {}
#[derive(Debug)]
pub struct DurationType(pub Token);
impl SerializeBytes for DurationType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for DurationType {}
impl DeserializeBytes for DurationType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for DurationType {}
#[derive(Debug)]
pub struct FloatType(pub f32);
impl SerializeBytes for FloatType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for FloatType {}
impl DeserializeBytes for FloatType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(f32::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for FloatType {}
#[derive(Debug)]
pub struct GDayType(pub Token);
impl SerializeBytes for GDayType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for GDayType {}
impl DeserializeBytes for GDayType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for GDayType {}
#[derive(Debug)]
pub struct GMonthType(pub Token);
impl SerializeBytes for GMonthType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for GMonthType {}
impl DeserializeBytes for GMonthType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for GMonthType {}
#[derive(Debug)]
pub struct GMonthDayType(pub Token);
impl SerializeBytes for GMonthDayType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for GMonthDayType {}
impl DeserializeBytes for GMonthDayType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for GMonthDayType {}
#[derive(Debug)]
pub struct GYearType(pub Token);
impl SerializeBytes for GYearType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for GYearType {}
impl DeserializeBytes for GYearType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for GYearType {}
#[derive(Debug)]
pub struct GYearMonthType(pub Token);
impl SerializeBytes for GYearMonthType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for GYearMonthType {}
impl DeserializeBytes for GYearMonthType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for GYearMonthType {}
#[derive(Debug)]
pub struct HexBinaryType(pub HexString);
impl SerializeBytes for HexBinaryType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for HexBinaryType {}
impl DeserializeBytes for HexBinaryType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(HexString::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for HexBinaryType {}
#[derive(Debug)]
pub struct IntType(pub i32);
impl SerializeBytes for IntType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for IntType {}
impl DeserializeBytes for IntType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(i32::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for IntType {}
#[derive(Debug)]
pub struct IntegerType(pub i32);
impl SerializeBytes for IntegerType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for IntegerType {}
impl DeserializeBytes for IntegerType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(i32::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for IntegerType {}
#[derive(Debug)]
pub struct LanguageType(pub Token);
impl SerializeBytes for LanguageType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for LanguageType {}
impl DeserializeBytes for LanguageType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for LanguageType {}
#[derive(Debug)]
pub struct LongType(pub i64);
impl SerializeBytes for LongType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for LongType {}
impl DeserializeBytes for LongType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(i64::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for LongType {}
#[derive(Debug)]
pub struct NegativeIntegerType(pub isize);
impl SerializeBytes for NegativeIntegerType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for NegativeIntegerType {}
impl DeserializeBytes for NegativeIntegerType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(isize::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for NegativeIntegerType {}
#[derive(Debug)]
pub struct NonNegativeIntegerType(pub usize);
impl SerializeBytes for NonNegativeIntegerType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for NonNegativeIntegerType {}
impl DeserializeBytes for NonNegativeIntegerType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(usize::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for NonNegativeIntegerType {}
#[derive(Debug)]
pub struct NonPositiveIntegerType(pub isize);
impl SerializeBytes for NonPositiveIntegerType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for NonPositiveIntegerType {}
impl DeserializeBytes for NonPositiveIntegerType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(isize::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for NonPositiveIntegerType {}
#[derive(Debug)]
pub struct NormalizedStringType(pub NormalizedString);
impl SerializeBytes for NormalizedStringType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for NormalizedStringType {}
impl DeserializeBytes for NormalizedStringType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(NormalizedString::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for NormalizedStringType {}
#[derive(Debug)]
pub struct PositiveIntegerType(pub usize);
impl SerializeBytes for PositiveIntegerType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for PositiveIntegerType {}
impl DeserializeBytes for PositiveIntegerType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(usize::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for PositiveIntegerType {}
#[derive(Debug)]
pub struct ShortType(pub i16);
impl SerializeBytes for ShortType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for ShortType {}
impl DeserializeBytes for ShortType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(i16::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for ShortType {}
#[derive(Debug)]
pub struct StringType(pub String);
impl SerializeBytes for StringType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for StringType {}
impl DeserializeBytes for StringType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(String::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for StringType {}
#[derive(Debug)]
pub struct TimeType(pub Token);
impl SerializeBytes for TimeType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for TimeType {}
impl DeserializeBytes for TimeType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for TimeType {}
#[derive(Debug)]
pub struct TokenType(pub Token);
impl SerializeBytes for TokenType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for TokenType {}
impl DeserializeBytes for TokenType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(Token::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for TokenType {}
#[derive(Debug)]
pub struct UnsignedByteType(pub u8);
impl SerializeBytes for UnsignedByteType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for UnsignedByteType {}
impl DeserializeBytes for UnsignedByteType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(u8::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for UnsignedByteType {}
#[derive(Debug)]
pub struct UnsignedIntType(pub u32);
impl SerializeBytes for UnsignedIntType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for UnsignedIntType {}
impl DeserializeBytes for UnsignedIntType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(u32::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for UnsignedIntType {}
#[derive(Debug)]
pub struct UnsignedLongType(pub u64);
impl SerializeBytes for UnsignedLongType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for UnsignedLongType {}
impl DeserializeBytes for UnsignedLongType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(u64::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for UnsignedLongType {}
#[derive(Debug)]
pub struct UnsignedShortType(pub u16);
impl SerializeBytes for UnsignedShortType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for UnsignedShortType {}
impl DeserializeBytes for UnsignedShortType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(u16::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for UnsignedShortType {}
#[derive(Debug)]
pub struct Abstract(pub AbstractType);
impl WithSerializer for Abstract {
    type Serializer<'x> = <AbstractType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:Abstract")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for Abstract {
    type Deserializer = quick_xml_deserialize::AbstractDeserializer;
}
#[derive(Debug)]
pub struct AbstractType(pub Box<dyn AbstractTypeTrait>);
pub trait AbstractTypeTrait: Debug + AsAny + WithBoxedSerializer {}
impl AbstractType {
    pub fn new<T: AbstractTypeTrait + 'static>(value: T) -> Self {
        Self(Box::new(value))
    }
}
impl WithSerializer for AbstractType {
    type Serializer<'x> = BoxedSerializer<'x>;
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
        if (*self.0).as_any().is::<ConcreteType>() {
            return Ok(Box::new(
                XsiTypeSerializer::new(
                    self.0.serializer(Some("tns:ConcreteType"), is_root)?,
                    name.unwrap_or("tns:AbstractType"),
                    is_root,
                )
                .with_namespace(namespace)
                .with_type_namespace(NS_TNS),
            ));
        }
        self.0.serializer_with_namespace(name, namespace, is_root)
    }
}
impl WithDeserializer for AbstractType {
    type Deserializer = quick_xml_deserialize::AbstractTypeDeserializer;
}
#[derive(Debug)]
pub struct AbstractTypeDyn;
impl WithSerializer for AbstractTypeDyn {
    type Serializer<'x> = quick_xml_serialize::AbstractTypeDynSerializer<'x>;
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
        Ok(quick_xml_serialize::AbstractTypeDynSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::AbstractTypeDynSerializerState::Init__),
            name: name.unwrap_or("tns:AbstractType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for AbstractTypeDyn {
    type Deserializer = quick_xml_deserialize::AbstractTypeDynDeserializer;
}
#[derive(Debug)]
pub struct Choice(pub ChoiceType);
impl WithSerializer for Choice {
    type Serializer<'x> = <ChoiceType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:Choice")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for Choice {
    type Deserializer = quick_xml_deserialize::ChoiceDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Choice")];
}
#[derive(Debug)]
pub struct ChoiceType {
    pub content: Vec<ChoiceTypeContent>,
}
#[derive(Debug)]
pub enum ChoiceTypeContent {
    X(String),
    Y(String),
}
impl WithSerializer for ChoiceType {
    type Serializer<'x> = quick_xml_serialize::ChoiceTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ChoiceTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceTypeSerializerState::Init__),
            name: name.unwrap_or("tns:Choice"),
            namespace,
            is_root,
        })
    }
}
impl WithSerializer for ChoiceTypeContent {
    type Serializer<'x> = quick_xml_serialize::ChoiceTypeContentSerializer<'x>;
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
        Ok(quick_xml_serialize::ChoiceTypeContentSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ChoiceTypeContentSerializerState::Init__),
        })
    }
}
impl WithDeserializer for ChoiceType {
    type Deserializer = quick_xml_deserialize::ChoiceTypeDeserializer;
}
impl WithDeserializer for ChoiceTypeContent {
    type Deserializer = quick_xml_deserialize::ChoiceTypeContentDeserializer;
}
#[derive(Debug)]
pub struct Color(pub ColorType);
impl SerializeBytes for Color {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for Color {}
impl DeserializeBytes for Color {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(ColorType::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for Color {
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Color")];
}
#[derive(Debug)]
pub enum ColorType {
    Red,
    Green,
}
impl SerializeBytes for ColorType {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        match self {
            Self::Red => Ok(Some(Cow::Borrowed("red"))),
            Self::Green => Ok(Some(Cow::Borrowed("green"))),
        }
    }
}
impl WithSerializeToBytes for ColorType {}
impl DeserializeBytes for ColorType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        match bytes {
            b"red" => Ok(Self::Red),
            b"green" => Ok(Self::Green),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for ColorType {}
#[derive(Debug)]
pub struct Concrete(pub ConcreteType);
impl WithSerializer for Concrete {
    type Serializer<'x> = <ConcreteType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:Concrete")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for Concrete {
    type Deserializer = quick_xml_deserialize::ConcreteDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Concrete")];
}
#[derive(Debug)]
pub struct ConcreteType;
impl AbstractTypeTrait for ConcreteType {}
impl WithSerializer for ConcreteType {
    type Serializer<'x> = quick_xml_serialize::ConcreteTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ConcreteTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ConcreteTypeSerializerState::Init__),
            name: name.unwrap_or("tns:ConcreteType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for ConcreteType {
    type Deserializer = quick_xml_deserialize::ConcreteTypeDeserializer;
}
#[derive(Debug)]
pub struct Head(pub Box<dyn HeadTrait>);
pub trait HeadTrait: Debug + AsAny + WithBoxedSerializer {}
impl Head {
    pub fn new<T: HeadTrait + 'static>(value: T) -> Self {
        Self(Box::new(value))
    }
}
impl WithSerializer for Head {
    type Serializer<'x> = BoxedSerializer<'x>;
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
        if (*self.0).as_any().is::<MemberType>() {
            return self.0.serializer_with_namespace(
                Some("tns:Member"),
                ElementNamespace::Namespace(NS_TNS),
                is_root,
            );
        }
        self.0.serializer_with_namespace(name, namespace, is_root)
    }
}
impl WithDeserializer for Head {
    type Deserializer = quick_xml_deserialize::HeadDeserializer;
}
#[derive(Debug)]
pub struct HeadType {
    pub id: Option<String>,
}
impl WithSerializer for HeadType {
    type Serializer<'x> = quick_xml_serialize::HeadTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::HeadTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::HeadTypeSerializerState::Init__),
            name: name.unwrap_or("tns:HeadType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for HeadType {
    type Deserializer = quick_xml_deserialize::HeadTypeDeserializer;
}
#[derive(Debug)]
pub struct Member(pub MemberType);
impl WithSerializer for Member {
    type Serializer<'x> = <MemberType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:Member")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for Member {
    type Deserializer = quick_xml_deserialize::MemberDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Member")];
}
#[derive(Debug)]
pub struct MemberDyn(pub MemberType);
impl WithSerializer for MemberDyn {
    type Serializer<'x> = <MemberType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(&self.0, name, namespace, is_root)
    }
}
impl WithDeserializer for MemberDyn {
    type Deserializer = quick_xml_deserialize::MemberDynDeserializer;
}
#[derive(Debug)]
pub struct MemberType {
    pub id: Option<String>,
    pub extra: Option<String>,
}
impl HeadTrait for MemberType {}
impl WithSerializer for MemberType {
    type Serializer<'x> = quick_xml_serialize::MemberTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::MemberTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::MemberTypeSerializerState::Init__),
            name: name.unwrap_or("tns:MemberType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for MemberType {
    type Deserializer = quick_xml_deserialize::MemberTypeDeserializer;
}
#[derive(Debug)]
pub struct NamedType {
    pub item: Option<String>,
}
impl WithSerializer for NamedType {
    type Serializer<'x> = quick_xml_serialize::NamedTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::NamedTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::NamedTypeSerializerState::Init__),
            name: name.unwrap_or("tns:NamedType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for NamedType {
    type Deserializer = quick_xml_deserialize::NamedTypeDeserializer;
}
#[derive(Debug)]
pub struct Nil(pub Nillable<NilType>);
impl WithSerializer for Nil {
    type Serializer<'x> = <Nillable<NilType> as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:Nil")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for Nil {
    type Deserializer = quick_xml_deserialize::NilDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Nil")];
}
#[derive(Debug)]
pub struct NilNotNil(pub NilType);
impl WithSerializer for NilNotNil {
    type Serializer<'x> = <NilType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(&self.0, name, namespace, is_root)
    }
}
impl WithDeserializer for NilNotNil {
    type Deserializer = quick_xml_deserialize::NilNotNilDeserializer;
}
#[derive(Debug)]
pub struct NilType {
    pub id: Option<String>,
}
impl WithSerializer for NilType {
    type Serializer<'x> = quick_xml_serialize::NilTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::NilTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::NilTypeSerializerState::Init__),
            name: name.unwrap_or("tns:NilType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for NilType {
    type Deserializer = quick_xml_deserialize::NilTypeDeserializer;
}
#[derive(Debug)]
pub struct Order(pub OrderType);
impl WithSerializer for Order {
    type Serializer<'x> = <OrderType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:Order")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for Order {
    type Deserializer = quick_xml_deserialize::OrderDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Order")];
}
#[derive(Debug)]
pub struct OrderType;
impl WithSerializer for OrderType {
    type Serializer<'x> = quick_xml_serialize::OrderTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::OrderTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::OrderTypeSerializerState::Init__),
            name: name.unwrap_or("tns:Order"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for OrderType {
    type Deserializer = quick_xml_deserialize::OrderTypeDeserializer;
}
#[derive(Debug)]
pub struct Parent(pub ParentType);
impl WithSerializer for Parent {
    type Serializer<'x> = <ParentType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:Parent")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for Parent {
    type Deserializer = quick_xml_deserialize::ParentDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Parent")];
}
#[derive(Debug)]
pub struct ParentType {
    pub named: NamedType,
    pub shared: SharedType,
}
impl WithSerializer for ParentType {
    type Serializer<'x> = quick_xml_serialize::ParentTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ParentTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ParentTypeSerializerState::Init__),
            name: name.unwrap_or("tns:Parent"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for ParentType {
    type Deserializer = quick_xml_deserialize::ParentTypeDeserializer;
}
#[derive(Debug)]
pub struct Plain(pub PlainType);
impl WithSerializer for Plain {
    type Serializer<'x> = <PlainType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:Plain")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for Plain {
    type Deserializer = quick_xml_deserialize::PlainDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Plain")];
}
#[derive(Debug)]
pub struct PlainType {
    pub item: Option<String>,
}
impl WithSerializer for PlainType {
    type Serializer<'x> = quick_xml_serialize::PlainTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::PlainTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::PlainTypeSerializerState::Init__),
            name: name.unwrap_or("tns:Plain"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for PlainType {
    type Deserializer = quick_xml_deserialize::PlainTypeDeserializer;
}
#[derive(Debug)]
pub struct SameHead(pub Box<dyn SameHeadTrait>);
pub trait SameHeadTrait: Debug + AsAny + WithBoxedSerializer {}
impl SameHead {
    pub fn new<T: SameHeadTrait + 'static>(value: T) -> Self {
        Self(Box::new(value))
    }
}
impl WithSerializer for SameHead {
    type Serializer<'x> = BoxedSerializer<'x>;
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
        if (*self.0).as_any().is::<SameType>() {
            return self.0.serializer_with_namespace(
                Some("tns:SameHead"),
                ElementNamespace::Namespace(NS_TNS),
                is_root,
            );
        }
        if (*self.0).as_any().is::<SameType>() {
            return self.0.serializer_with_namespace(
                Some("tns:SameMember"),
                ElementNamespace::Namespace(NS_TNS),
                is_root,
            );
        }
        self.0.serializer_with_namespace(name, namespace, is_root)
    }
}
impl WithDeserializer for SameHead {
    type Deserializer = quick_xml_deserialize::SameHeadDeserializer;
}
#[derive(Debug)]
pub struct SameMember(pub SameType);
impl WithSerializer for SameMember {
    type Serializer<'x> = <SameType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:SameMember")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for SameMember {
    type Deserializer = quick_xml_deserialize::SameMemberDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"SameMember")];
}
#[derive(Debug)]
pub struct SameMemberDyn(pub SameType);
impl WithSerializer for SameMemberDyn {
    type Serializer<'x> = <SameType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(&self.0, name, namespace, is_root)
    }
}
impl WithDeserializer for SameMemberDyn {
    type Deserializer = quick_xml_deserialize::SameMemberDynDeserializer;
}
#[derive(Debug)]
pub struct SameType {
    pub id: Option<String>,
}
impl SameHeadTrait for SameType {}
impl WithSerializer for SameType {
    type Serializer<'x> = quick_xml_serialize::SameTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::SameTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::SameTypeSerializerState::Init__),
            name: name.unwrap_or("tns:SameType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for SameType {
    type Deserializer = quick_xml_deserialize::SameTypeDeserializer;
}
#[derive(Debug)]
pub struct SharedType {
    pub item: Option<String>,
}
impl WithSerializer for SharedType {
    type Serializer<'x> = quick_xml_serialize::SharedTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::SharedTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::SharedTypeSerializerState::Init__),
            name: name.unwrap_or("tns:SharedType"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for SharedType {
    type Deserializer = quick_xml_deserialize::SharedTypeDeserializer;
}
#[derive(Debug)]
pub struct Title(pub String);
impl SerializeBytes for Title {
    fn serialize_bytes(&self, helper: &mut SerializeHelper) -> Result<Option<Cow<'_, str>>, Error> {
        self.0.serialize_bytes(helper)
    }
}
impl WithSerializeToBytes for Title {}
impl DeserializeBytes for Title {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(String::deserialize_bytes(helper, bytes)?))
    }
}
impl WithDeserializerFromBytes for Title {
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Title")];
}
#[derive(Debug)]
pub struct A(pub SharedType);
impl WithSerializer for A {
    type Serializer<'x> = <SharedType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:a")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for A {
    type Deserializer = quick_xml_deserialize::ADeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"a")];
}
#[derive(Debug)]
pub struct B(pub SharedType);
impl WithSerializer for B {
    type Serializer<'x> = <SharedType as WithSerializer>::Serializer<'x>;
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
        WithSerializer::serializer_with_namespace(
            &self.0,
            Some(name.unwrap_or("tns:b")),
            namespace,
            is_root,
        )
    }
}
impl WithDeserializer for B {
    type Deserializer = quick_xml_deserialize::BDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"b")];
}
pub mod quick_xml_deserialize {
    use core::mem::replace;
    use xsd_parser_runtime::{
        quick_xml::{
            BytesStart, DeserializeHelper, Deserializer, DeserializerArtifact, DeserializerEvent,
            DeserializerOutput, DeserializerResult, ElementHandlerOutput, Error, ErrorKind, Event,
            QName, RawByteStr, Wildcard, WildcardNamespaces, WithDeserializer,
        },
        xml::Nillable,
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
    pub struct AbstractDeserializer(<super::AbstractType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::Abstract> for AbstractDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Abstract> {
            let output =
                <super::AbstractType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn init_with_name(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
            ns: Option<&[u8]>,
            name: &[u8],
        ) -> DeserializerResult<'de, super::Abstract> {
            let output = <super::AbstractType as WithDeserializer>::Deserializer::init_with_name(
                helper, event, ns, name,
            )?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Abstract> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::Abstract, Error> {
            Ok(super::Abstract(self.0.finish(helper)?))
        }
    }
    impl AbstractDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::AbstractType>,
        ) -> DeserializerOutput<'de, super::Abstract> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::Abstract, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub enum AbstractTypeDeserializer {
        ConcreteType(<super::ConcreteType as WithDeserializer>::Deserializer),
    }
    impl<'de> Deserializer<'de, super::AbstractType> for AbstractTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AbstractType> {
            Self::init_with_name(helper, event, Some(&super::NS_TNS), b"AbstractType")
        }
        fn init_with_name(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
            ns: Option<&[u8]>,
            name: &[u8],
        ) -> DeserializerResult<'de, super::AbstractType> {
            let Some(type_name) = helper.get_dynamic_type_from_tag(&event) else {
                return Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::None,
                    event: DeserializerEvent::None,
                    allow_any: false,
                });
            };
            let type_name = type_name.into_owned();
            if helper.check_start_tag_name(&event, ns, name) {
                if let Some(type_name) = helper.get_dynamic_type_from_attrib(&event)? {
                    let type_name = type_name.into_owned();
                    if matches!(
                        helper.resolve_element_local_name(QName(&type_name), &super::NS_TNS),
                        Some(b"ConcreteType")
                    ) {
                        let DeserializerOutput {
                            artifact,
                            event,
                            allow_any,
                        } = <super::ConcreteType as WithDeserializer>::init(helper, event)?;
                        return Ok(DeserializerOutput {
                            artifact: artifact.map(
                                |x| super::AbstractType(Box::new(x)),
                                |x| Self::ConcreteType(x),
                            ),
                            event,
                            allow_any,
                        });
                    }
                }
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::None,
                event: DeserializerEvent::Continue(event),
                allow_any: false,
            })
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AbstractType> {
            match self {
                Self::ConcreteType(x) => {
                    let DeserializerOutput {
                        artifact,
                        event,
                        allow_any,
                    } = x.next(helper, event)?;
                    Ok(DeserializerOutput {
                        artifact: artifact.map(
                            |x| super::AbstractType(Box::new(x)),
                            |x| Self::ConcreteType(x),
                        ),
                        event,
                        allow_any,
                    })
                }
            }
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::AbstractType, Error> {
            match self {
                Self::ConcreteType(x) => Ok(super::AbstractType(Box::new(x.finish(helper)?))),
            }
        }
    }
    #[derive(Debug)]
    pub struct AbstractTypeDynDeserializer {
        state__: Box<AbstractTypeDynDeserializerState>,
    }
    #[derive(Debug)]
    enum AbstractTypeDynDeserializerState {
        Init__,
        Unknown__,
    }
    impl AbstractTypeDynDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                state__: Box::new(AbstractTypeDynDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AbstractTypeDynDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::AbstractTypeDyn> for AbstractTypeDynDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AbstractTypeDyn> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AbstractTypeDyn> {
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
        ) -> Result<super::AbstractTypeDyn, Error> {
            let state = replace(
                &mut *self.state__,
                AbstractTypeDynDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::AbstractTypeDyn {})
        }
    }
    #[derive(Debug)]
    pub struct ChoiceDeserializer(<super::ChoiceType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::Choice> for ChoiceDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Choice> {
            let output =
                <super::ChoiceType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Choice> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::Choice, Error> {
            Ok(super::Choice(self.0.finish(helper)?))
        }
    }
    impl ChoiceDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::ChoiceType>,
        ) -> DeserializerOutput<'de, super::Choice> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::Choice, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceTypeDeserializer {
        content: Vec<super::ChoiceTypeContent>,
        state__: Box<ChoiceTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ChoiceTypeDeserializerState {
        Init__,
        Next__,
        Content__(<super::ChoiceTypeContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl ChoiceTypeDeserializer {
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
                state__: Box::new(ChoiceTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ChoiceTypeDeserializerState,
        ) -> Result<(), Error> {
            if let ChoiceTypeDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::ChoiceTypeContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ChoiceTypeContent>,
            fallback: &mut Option<ChoiceTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceTypeDeserializerState as S;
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
    impl<'de> Deserializer<'de, super::ChoiceType> for ChoiceTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceType> {
            use ChoiceTypeDeserializerState as S;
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
                            <super::ChoiceTypeContent as WithDeserializer>::init(helper, event)?;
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::ChoiceType, Error> {
            let state = replace(&mut *self.state__, ChoiceTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::ChoiceType {
                content: helper.finish_vec(1usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ChoiceTypeContentDeserializer {
        state__: Box<ChoiceTypeContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ChoiceTypeContentDeserializerState {
        Init__,
        X(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        Y(
            Option<String>,
            Option<<String as WithDeserializer>::Deserializer>,
            Option<<String as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ChoiceTypeContent),
        Unknown__,
    }
    impl ChoiceTypeContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"X")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_x(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_TNS),
                    Some(b"Y")
                ) {
                    let output = <String as WithDeserializer>::init(helper, event)?;
                    return self.handle_y(helper, Default::default(), None, output);
                }
            }
            *self.state__ = ChoiceTypeContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ChoiceTypeContentDeserializerState,
        ) -> Result<super::ChoiceTypeContent, Error> {
            use ChoiceTypeContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::X(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_x(&mut values, value)?;
                    }
                    Ok(super::ChoiceTypeContent::X(
                        helper.finish_element("X", values)?,
                    ))
                }
                S::Y(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        Self::store_y(&mut values, value)?;
                    }
                    Ok(super::ChoiceTypeContent::Y(
                        helper.finish_element("Y", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_x(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"X")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_y(values: &mut Option<String>, value: String) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"Y")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_x<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceTypeContentDeserializerState as S;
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
                Self::store_x(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_x(&mut values, data)?;
                    let data = Self::finish_state(helper, S::X(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::X(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_y<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<String>,
            fallback: Option<<String as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, String>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ChoiceTypeContentDeserializerState as S;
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
                Self::store_y(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    Self::store_y(&mut values, data)?;
                    let data = Self::finish_state(helper, S::Y(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Y(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ChoiceTypeContent> for ChoiceTypeContentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ChoiceTypeContent> {
            let deserializer = Self {
                state__: Box::new(ChoiceTypeContentDeserializerState::Init__),
            };
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, ChoiceTypeContentDeserializerState::Init__) =>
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
        ) -> DeserializerResult<'de, super::ChoiceTypeContent> {
            use ChoiceTypeContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::X(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_x(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Y(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_y(helper, values, fallback, output)? {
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
                    (S::X(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"X",
                            false,
                        )?;
                        match self.handle_x(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Y(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Y",
                            false,
                        )?;
                        match self.handle_y(helper, values, fallback, output)? {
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
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::ChoiceTypeContent, Error> {
            Self::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ConcreteDeserializer(<super::ConcreteType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::Concrete> for ConcreteDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Concrete> {
            let output =
                <super::ConcreteType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Concrete> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::Concrete, Error> {
            Ok(super::Concrete(self.0.finish(helper)?))
        }
    }
    impl ConcreteDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::ConcreteType>,
        ) -> DeserializerOutput<'de, super::Concrete> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::Concrete, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct ConcreteTypeDeserializer {
        state__: Box<ConcreteTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ConcreteTypeDeserializerState {
        Init__,
        Unknown__,
    }
    impl ConcreteTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                state__: Box::new(ConcreteTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ConcreteTypeDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::ConcreteType> for ConcreteTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ConcreteType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ConcreteType> {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::ConcreteType, Error> {
            let state = replace(&mut *self.state__, ConcreteTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::ConcreteType {})
        }
    }
    #[derive(Debug)]
    pub enum HeadDeserializer {
        Member(<super::MemberType as WithDeserializer>::Deserializer),
    }
    impl<'de> Deserializer<'de, super::Head> for HeadDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Head> {
            let Some(type_name) = helper.get_dynamic_type_from_tag(&event) else {
                return Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::None,
                    event: DeserializerEvent::None,
                    allow_any: false,
                });
            };
            let type_name = type_name.into_owned();
            if matches!(
                helper.resolve_element_local_name(QName(&type_name), &super::NS_TNS),
                Some(b"Member")
            ) {
                let DeserializerOutput {
                    artifact,
                    event,
                    allow_any,
                } = <super::MemberType as WithDeserializer>::init(helper, event)?;
                return Ok(DeserializerOutput {
                    artifact: artifact.map(|x| super::Head(Box::new(x)), |x| Self::Member(x)),
                    event,
                    allow_any,
                });
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::None,
                event: DeserializerEvent::Continue(event),
                allow_any: false,
            })
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Head> {
            match self {
                Self::Member(x) => {
                    let DeserializerOutput {
                        artifact,
                        event,
                        allow_any,
                    } = x.next(helper, event)?;
                    Ok(DeserializerOutput {
                        artifact: artifact.map(|x| super::Head(Box::new(x)), |x| Self::Member(x)),
                        event,
                        allow_any,
                    })
                }
            }
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::Head, Error> {
            match self {
                Self::Member(x) => Ok(super::Head(Box::new(x.finish(helper)?))),
            }
        }
    }
    #[derive(Debug)]
    pub struct HeadTypeDeserializer {
        id: Option<String>,
        state__: Box<HeadTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum HeadTypeDeserializerState {
        Init__,
        Unknown__,
    }
    impl HeadTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut id: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"Id")
                ) {
                    helper.read_attrib(&mut id, b"Id", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                id: id,
                state__: Box::new(HeadTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: HeadTypeDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::HeadType> for HeadTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::HeadType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::HeadType> {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::HeadType, Error> {
            let state = replace(&mut *self.state__, HeadTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::HeadType { id: self.id })
        }
    }
    #[derive(Debug)]
    pub struct MemberDeserializer(<super::MemberType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::Member> for MemberDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Member> {
            let output =
                <super::MemberType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Member> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::Member, Error> {
            Ok(super::Member(self.0.finish(helper)?))
        }
    }
    impl MemberDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::MemberType>,
        ) -> DeserializerOutput<'de, super::Member> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::Member, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct MemberDynDeserializer(<super::MemberType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::MemberDyn> for MemberDynDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::MemberDyn> {
            let output =
                <super::MemberType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::MemberDyn> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::MemberDyn, Error> {
            Ok(super::MemberDyn(self.0.finish(helper)?))
        }
    }
    impl MemberDynDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::MemberType>,
        ) -> DeserializerOutput<'de, super::MemberDyn> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::MemberDyn, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct MemberTypeDeserializer {
        id: Option<String>,
        extra: Option<String>,
        state__: Box<MemberTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum MemberTypeDeserializerState {
        Init__,
        Unknown__,
    }
    impl MemberTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut id: Option<String> = None;
            let mut extra: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"Id")
                ) {
                    helper.read_attrib(&mut id, b"Id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"Extra")
                ) {
                    helper.read_attrib(&mut extra, b"Extra", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                id: id,
                extra: extra,
                state__: Box::new(MemberTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: MemberTypeDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::MemberType> for MemberTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::MemberType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::MemberType> {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::MemberType, Error> {
            let state = replace(&mut *self.state__, MemberTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::MemberType {
                id: self.id,
                extra: self.extra,
            })
        }
    }
    #[derive(Debug)]
    pub struct NamedTypeDeserializer {
        item: Option<String>,
        state__: Box<NamedTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum NamedTypeDeserializerState {
        Init__,
        Item(Option<<String as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl NamedTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                item: None,
                state__: Box::new(NamedTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: NamedTypeDeserializerState,
        ) -> Result<(), Error> {
            use NamedTypeDeserializerState as S;
            match state {
                S::Item(Some(deserializer)) => self.store_item(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_item(&mut self, value: String) -> Result<(), Error> {
            if self.item.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"Item")))?;
            }
            self.item = Some(value);
            Ok(())
        }
        fn handle_item<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<NamedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use NamedTypeDeserializerState as S;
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
                    self.store_item(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Item(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::NamedType> for NamedTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::NamedType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::NamedType> {
            use NamedTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Item(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_item(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Item(None);
                        event
                    }
                    (S::Item(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Item",
                            false,
                        )?;
                        match self.handle_item(helper, output, &mut fallback)? {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::NamedType, Error> {
            let state = replace(&mut *self.state__, NamedTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::NamedType { item: self.item })
        }
    }
    #[derive(Debug)]
    pub struct NilDeserializer(<Nillable<super::NilType> as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::Nil> for NilDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Nil> {
            let output =
                <Nillable<super::NilType> as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Nil> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::Nil, Error> {
            Ok(super::Nil(self.0.finish(helper)?))
        }
    }
    impl NilDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, Nillable<super::NilType>>,
        ) -> DeserializerOutput<'de, super::Nil> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::Nil, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct NilNotNilDeserializer(<super::NilType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::NilNotNil> for NilNotNilDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::NilNotNil> {
            let output = <super::NilType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::NilNotNil> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::NilNotNil, Error> {
            Ok(super::NilNotNil(self.0.finish(helper)?))
        }
    }
    impl NilNotNilDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::NilType>,
        ) -> DeserializerOutput<'de, super::NilNotNil> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::NilNotNil, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct NilTypeDeserializer {
        id: Option<String>,
        state__: Box<NilTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum NilTypeDeserializerState {
        Init__,
        Unknown__,
    }
    impl NilTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut id: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"Id")
                ) {
                    helper.read_attrib(&mut id, b"Id", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                id: id,
                state__: Box::new(NilTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: NilTypeDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::NilType> for NilTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::NilType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::NilType> {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::NilType, Error> {
            let state = replace(&mut *self.state__, NilTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::NilType { id: self.id })
        }
    }
    #[derive(Debug)]
    pub struct OrderDeserializer(<super::OrderType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::Order> for OrderDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Order> {
            let output = <super::OrderType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Order> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::Order, Error> {
            Ok(super::Order(self.0.finish(helper)?))
        }
    }
    impl OrderDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::OrderType>,
        ) -> DeserializerOutput<'de, super::Order> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::Order, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct OrderTypeDeserializer {
        state__: Box<OrderTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum OrderTypeDeserializerState {
        Init__,
        Unknown__,
    }
    impl OrderTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                state__: Box::new(OrderTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: OrderTypeDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::OrderType> for OrderTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::OrderType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::OrderType> {
            let skip_any = helper.is_any_allowed(
                &event,
                &[Wildcard {
                    namespaces: WildcardNamespaces::Not(&[None, Some(b"http://example.com")]),
                    not_names: &[],
                }],
            );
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
                    allow_any: skip_any,
                })
            }
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::OrderType, Error> {
            let state = replace(&mut *self.state__, OrderTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::OrderType {})
        }
    }
    #[derive(Debug)]
    pub struct ParentDeserializer(<super::ParentType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::Parent> for ParentDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Parent> {
            let output =
                <super::ParentType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Parent> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::Parent, Error> {
            Ok(super::Parent(self.0.finish(helper)?))
        }
    }
    impl ParentDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::ParentType>,
        ) -> DeserializerOutput<'de, super::Parent> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::Parent, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct ParentTypeDeserializer {
        named: Option<super::NamedType>,
        shared: Option<super::SharedType>,
        state__: Box<ParentTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ParentTypeDeserializerState {
        Init__,
        Named(Option<<super::NamedType as WithDeserializer>::Deserializer>),
        Shared(Option<<super::SharedType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ParentTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                named: None,
                shared: None,
                state__: Box::new(ParentTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ParentTypeDeserializerState,
        ) -> Result<(), Error> {
            use ParentTypeDeserializerState as S;
            match state {
                S::Named(Some(deserializer)) => self.store_named(deserializer.finish(helper)?)?,
                S::Shared(Some(deserializer)) => self.store_shared(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_named(&mut self, value: super::NamedType) -> Result<(), Error> {
            if self.named.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Named",
                )))?;
            }
            self.named = Some(value);
            Ok(())
        }
        fn store_shared(&mut self, value: super::SharedType) -> Result<(), Error> {
            if self.shared.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"Shared",
                )))?;
            }
            self.shared = Some(value);
            Ok(())
        }
        fn handle_named<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::NamedType>,
            fallback: &mut Option<ParentTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ParentTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Named(None));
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
                    self.store_named(data)?;
                    *self.state__ = S::Shared(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Named(Some(deserializer)));
                    *self.state__ = S::Shared(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_shared<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SharedType>,
            fallback: &mut Option<ParentTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ParentTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Shared(None));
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
                    self.store_shared(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Shared(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ParentType> for ParentTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ParentType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ParentType> {
            use ParentTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Named(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_named(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Shared(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_shared(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Named(None);
                        event
                    }
                    (S::Named(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Named",
                            false,
                        )?;
                        match self.handle_named(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Shared(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Shared",
                            false,
                        )?;
                        match self.handle_shared(helper, output, &mut fallback)? {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::ParentType, Error> {
            let state = replace(&mut *self.state__, ParentTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::ParentType {
                named: helper.finish_element("Named", self.named)?,
                shared: helper.finish_element("Shared", self.shared)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct PlainDeserializer(<super::PlainType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::Plain> for PlainDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Plain> {
            let output = <super::PlainType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Plain> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::Plain, Error> {
            Ok(super::Plain(self.0.finish(helper)?))
        }
    }
    impl PlainDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::PlainType>,
        ) -> DeserializerOutput<'de, super::Plain> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::Plain, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct PlainTypeDeserializer {
        item: Option<String>,
        state__: Box<PlainTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum PlainTypeDeserializerState {
        Init__,
        Item(Option<<String as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl PlainTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                item: None,
                state__: Box::new(PlainTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: PlainTypeDeserializerState,
        ) -> Result<(), Error> {
            use PlainTypeDeserializerState as S;
            match state {
                S::Item(Some(deserializer)) => self.store_item(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_item(&mut self, value: String) -> Result<(), Error> {
            if self.item.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"Item")))?;
            }
            self.item = Some(value);
            Ok(())
        }
        fn handle_item<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<PlainTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PlainTypeDeserializerState as S;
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
                    self.store_item(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Item(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::PlainType> for PlainTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PlainType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PlainType> {
            use PlainTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Item(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_item(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Item(None);
                        event
                    }
                    (S::Item(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Item",
                            false,
                        )?;
                        match self.handle_item(helper, output, &mut fallback)? {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::PlainType, Error> {
            let state = replace(&mut *self.state__, PlainTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::PlainType { item: self.item })
        }
    }
    #[derive(Debug)]
    pub enum SameHeadDeserializer {
        SameHead(<super::SameType as WithDeserializer>::Deserializer),
        SameMember(<super::SameType as WithDeserializer>::Deserializer),
    }
    impl<'de> Deserializer<'de, super::SameHead> for SameHeadDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SameHead> {
            let Some(type_name) = helper.get_dynamic_type_from_tag(&event) else {
                return Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::None,
                    event: DeserializerEvent::None,
                    allow_any: false,
                });
            };
            let type_name = type_name.into_owned();
            if matches!(
                helper.resolve_element_local_name(QName(&type_name), &super::NS_TNS),
                Some(b"SameHead")
            ) {
                let DeserializerOutput {
                    artifact,
                    event,
                    allow_any,
                } = <super::SameType as WithDeserializer>::init(helper, event)?;
                return Ok(DeserializerOutput {
                    artifact: artifact.map(|x| super::SameHead(Box::new(x)), |x| Self::SameHead(x)),
                    event,
                    allow_any,
                });
            }
            if matches!(
                helper.resolve_element_local_name(QName(&type_name), &super::NS_TNS),
                Some(b"SameMember")
            ) {
                let DeserializerOutput {
                    artifact,
                    event,
                    allow_any,
                } = <super::SameType as WithDeserializer>::init(helper, event)?;
                return Ok(DeserializerOutput {
                    artifact: artifact
                        .map(|x| super::SameHead(Box::new(x)), |x| Self::SameMember(x)),
                    event,
                    allow_any,
                });
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::None,
                event: DeserializerEvent::Continue(event),
                allow_any: false,
            })
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SameHead> {
            match self {
                Self::SameHead(x) => {
                    let DeserializerOutput {
                        artifact,
                        event,
                        allow_any,
                    } = x.next(helper, event)?;
                    Ok(DeserializerOutput {
                        artifact: artifact
                            .map(|x| super::SameHead(Box::new(x)), |x| Self::SameHead(x)),
                        event,
                        allow_any,
                    })
                }
                Self::SameMember(x) => {
                    let DeserializerOutput {
                        artifact,
                        event,
                        allow_any,
                    } = x.next(helper, event)?;
                    Ok(DeserializerOutput {
                        artifact: artifact
                            .map(|x| super::SameHead(Box::new(x)), |x| Self::SameMember(x)),
                        event,
                        allow_any,
                    })
                }
            }
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::SameHead, Error> {
            match self {
                Self::SameHead(x) => Ok(super::SameHead(Box::new(x.finish(helper)?))),
                Self::SameMember(x) => Ok(super::SameHead(Box::new(x.finish(helper)?))),
            }
        }
    }
    #[derive(Debug)]
    pub struct SameMemberDeserializer(<super::SameType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::SameMember> for SameMemberDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SameMember> {
            let output = <super::SameType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SameMember> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::SameMember, Error> {
            Ok(super::SameMember(self.0.finish(helper)?))
        }
    }
    impl SameMemberDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::SameType>,
        ) -> DeserializerOutput<'de, super::SameMember> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::SameMember, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct SameMemberDynDeserializer(<super::SameType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::SameMemberDyn> for SameMemberDynDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SameMemberDyn> {
            let output = <super::SameType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SameMemberDyn> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::SameMemberDyn, Error> {
            Ok(super::SameMemberDyn(self.0.finish(helper)?))
        }
    }
    impl SameMemberDynDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::SameType>,
        ) -> DeserializerOutput<'de, super::SameMemberDyn> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::SameMemberDyn, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct SameTypeDeserializer {
        id: Option<String>,
        state__: Box<SameTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SameTypeDeserializerState {
        Init__,
        Unknown__,
    }
    impl SameTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut id: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_TNS),
                    Some(b"Id")
                ) {
                    helper.read_attrib(&mut id, b"Id", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                id: id,
                state__: Box::new(SameTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SameTypeDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::SameType> for SameTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SameType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SameType> {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::SameType, Error> {
            let state = replace(&mut *self.state__, SameTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::SameType { id: self.id })
        }
    }
    #[derive(Debug)]
    pub struct SharedTypeDeserializer {
        item: Option<String>,
        state__: Box<SharedTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum SharedTypeDeserializerState {
        Init__,
        Item(Option<<String as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl SharedTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                item: None,
                state__: Box::new(SharedTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SharedTypeDeserializerState,
        ) -> Result<(), Error> {
            use SharedTypeDeserializerState as S;
            match state {
                S::Item(Some(deserializer)) => self.store_item(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_item(&mut self, value: String) -> Result<(), Error> {
            if self.item.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"Item")))?;
            }
            self.item = Some(value);
            Ok(())
        }
        fn handle_item<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<SharedTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SharedTypeDeserializerState as S;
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
                    self.store_item(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Item(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SharedType> for SharedTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SharedType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SharedType> {
            use SharedTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Item(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_item(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Item(None);
                        event
                    }
                    (S::Item(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_TNS),
                            b"Item",
                            false,
                        )?;
                        match self.handle_item(helper, output, &mut fallback)? {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::SharedType, Error> {
            let state = replace(&mut *self.state__, SharedTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::SharedType { item: self.item })
        }
    }
    #[derive(Debug)]
    pub struct ADeserializer(<super::SharedType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::A> for ADeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::A> {
            let output =
                <super::SharedType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::A> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::A, Error> {
            Ok(super::A(self.0.finish(helper)?))
        }
    }
    impl ADeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::SharedType>,
        ) -> DeserializerOutput<'de, super::A> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::A, Self),
                event,
                allow_any,
            }
        }
    }
    #[derive(Debug)]
    pub struct BDeserializer(<super::SharedType as WithDeserializer>::Deserializer);
    impl<'de> Deserializer<'de, super::B> for BDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::B> {
            let output =
                <super::SharedType as WithDeserializer>::Deserializer::init(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::B> {
            let output = self.0.next(helper, event)?;
            Ok(Self::map_output(output))
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::B, Error> {
            Ok(super::B(self.0.finish(helper)?))
        }
    }
    impl BDeserializer {
        fn map_output<'de>(
            output: DeserializerOutput<'de, super::SharedType>,
        ) -> DeserializerOutput<'de, super::B> {
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            DeserializerOutput {
                artifact: artifact.map(super::B, Self),
                event,
                allow_any,
            }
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
    pub struct AbstractTypeDynSerializer<'ser> {
        pub(super) value: &'ser super::AbstractTypeDyn,
        pub(super) state: Box<AbstractTypeDynSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum AbstractTypeDynSerializerState<'ser> {
        Init__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> AbstractTypeDynSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    AbstractTypeDynSerializerState::Init__ => {
                        *self.state = AbstractTypeDynSerializerState::Done__;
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
                        helper.end_ns_scope();
                        return Ok(Some(Event::Empty(bytes)));
                    }
                    AbstractTypeDynSerializerState::Done__ => return Ok(None),
                    AbstractTypeDynSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for AbstractTypeDynSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = AbstractTypeDynSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceTypeSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceType,
        pub(super) state: Box<ChoiceTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceTypeSerializerState<'ser> {
        Init__,
        Content__(IterSerializer<'ser, &'ser [super::ChoiceTypeContent], super::ChoiceTypeContent>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceTypeSerializerState::Init__ => {
                        *self.state = ChoiceTypeSerializerState::Content__(IterSerializer::new(
                            &self.value.content[..],
                            None,
                            false,
                        ));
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
                    ChoiceTypeSerializerState::Content__(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = ChoiceTypeSerializerState::End__,
                    },
                    ChoiceTypeSerializerState::End__ => {
                        *self.state = ChoiceTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ChoiceTypeSerializerState::Done__ => return Ok(None),
                    ChoiceTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ChoiceTypeContentSerializer<'ser> {
        pub(super) value: &'ser super::ChoiceTypeContent,
        pub(super) state: Box<ChoiceTypeContentSerializerState<'ser>>,
    }
    #[derive(Debug)]
    pub(super) enum ChoiceTypeContentSerializerState<'ser> {
        Init__,
        X(<String as WithSerializer>::Serializer<'ser>),
        Y(<String as WithSerializer>::Serializer<'ser>),
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ChoiceTypeContentSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ChoiceTypeContentSerializerState::Init__ => match self.value {
                        super::ChoiceTypeContent::X(x) => {
                            *self.state = ChoiceTypeContentSerializerState::X(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:X"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                        super::ChoiceTypeContent::Y(x) => {
                            *self.state = ChoiceTypeContentSerializerState::Y(
                                WithSerializer::serializer_with_namespace(
                                    x,
                                    Some("tns:Y"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    ChoiceTypeContentSerializerState::X(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = ChoiceTypeContentSerializerState::Done__,
                    },
                    ChoiceTypeContentSerializerState::Y(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = ChoiceTypeContentSerializerState::Done__,
                    },
                    ChoiceTypeContentSerializerState::Done__ => return Ok(None),
                    ChoiceTypeContentSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ChoiceTypeContentSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ChoiceTypeContentSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ConcreteTypeSerializer<'ser> {
        pub(super) value: &'ser super::ConcreteType,
        pub(super) state: Box<ConcreteTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ConcreteTypeSerializerState<'ser> {
        Init__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ConcreteTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ConcreteTypeSerializerState::Init__ => {
                        *self.state = ConcreteTypeSerializerState::Done__;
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
                        helper.end_ns_scope();
                        return Ok(Some(Event::Empty(bytes)));
                    }
                    ConcreteTypeSerializerState::Done__ => return Ok(None),
                    ConcreteTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ConcreteTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ConcreteTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct HeadTypeSerializer<'ser> {
        pub(super) value: &'ser super::HeadType,
        pub(super) state: Box<HeadTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum HeadTypeSerializerState<'ser> {
        Init__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> HeadTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    HeadTypeSerializerState::Init__ => {
                        *self.state = HeadTypeSerializerState::Done__;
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
                        helper.write_attrib_opt(&mut bytes, "Id", &self.value.id)?;
                        helper.end_ns_scope();
                        return Ok(Some(Event::Empty(bytes)));
                    }
                    HeadTypeSerializerState::Done__ => return Ok(None),
                    HeadTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for HeadTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = HeadTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct MemberTypeSerializer<'ser> {
        pub(super) value: &'ser super::MemberType,
        pub(super) state: Box<MemberTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum MemberTypeSerializerState<'ser> {
        Init__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> MemberTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    MemberTypeSerializerState::Init__ => {
                        *self.state = MemberTypeSerializerState::Done__;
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
                        helper.write_attrib_opt(&mut bytes, "Id", &self.value.id)?;
                        helper.write_attrib_opt(&mut bytes, "Extra", &self.value.extra)?;
                        helper.end_ns_scope();
                        return Ok(Some(Event::Empty(bytes)));
                    }
                    MemberTypeSerializerState::Done__ => return Ok(None),
                    MemberTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for MemberTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = MemberTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct NamedTypeSerializer<'ser> {
        pub(super) value: &'ser super::NamedType,
        pub(super) state: Box<NamedTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum NamedTypeSerializerState<'ser> {
        Init__,
        Item(IterSerializer<'ser, Option<&'ser String>, String>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> NamedTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    NamedTypeSerializerState::Init__ => {
                        *self.state = NamedTypeSerializerState::Item(
                            IterSerializer::new(self.value.item.as_ref(), Some("tns:Item"), false)
                                .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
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
                    NamedTypeSerializerState::Item(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = NamedTypeSerializerState::End__,
                    },
                    NamedTypeSerializerState::End__ => {
                        *self.state = NamedTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    NamedTypeSerializerState::Done__ => return Ok(None),
                    NamedTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for NamedTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = NamedTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct NilTypeSerializer<'ser> {
        pub(super) value: &'ser super::NilType,
        pub(super) state: Box<NilTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum NilTypeSerializerState<'ser> {
        Init__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> NilTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    NilTypeSerializerState::Init__ => {
                        *self.state = NilTypeSerializerState::Done__;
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
                        helper.write_attrib_opt(&mut bytes, "Id", &self.value.id)?;
                        helper.end_ns_scope();
                        return Ok(Some(Event::Empty(bytes)));
                    }
                    NilTypeSerializerState::Done__ => return Ok(None),
                    NilTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for NilTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = NilTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct OrderTypeSerializer<'ser> {
        pub(super) value: &'ser super::OrderType,
        pub(super) state: Box<OrderTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum OrderTypeSerializerState<'ser> {
        Init__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> OrderTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    OrderTypeSerializerState::Init__ => {
                        *self.state = OrderTypeSerializerState::Done__;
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
                            helper.write_xmlns(
                                &mut bytes,
                                Some(&super::PREFIX_TNS),
                                &super::NS_TNS,
                            );
                        }
                        helper.end_ns_scope();
                        return Ok(Some(Event::Empty(bytes)));
                    }
                    OrderTypeSerializerState::Done__ => return Ok(None),
                    OrderTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for OrderTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = OrderTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ParentTypeSerializer<'ser> {
        pub(super) value: &'ser super::ParentType,
        pub(super) state: Box<ParentTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ParentTypeSerializerState<'ser> {
        Init__,
        Named(<super::NamedType as WithSerializer>::Serializer<'ser>),
        Shared(<super::SharedType as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ParentTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ParentTypeSerializerState::Init__ => {
                        *self.state = ParentTypeSerializerState::Named(
                            WithSerializer::serializer_with_namespace(
                                &self.value.named,
                                Some("tns:Named"),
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
                    ParentTypeSerializerState::Named(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = ParentTypeSerializerState::Shared(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.shared,
                                    Some("tns:Shared"),
                                    ElementNamespace::Namespace(super::NS_TNS),
                                    false,
                                )?,
                            )
                        }
                    },
                    ParentTypeSerializerState::Shared(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = ParentTypeSerializerState::End__,
                    },
                    ParentTypeSerializerState::End__ => {
                        *self.state = ParentTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ParentTypeSerializerState::Done__ => return Ok(None),
                    ParentTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ParentTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ParentTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct PlainTypeSerializer<'ser> {
        pub(super) value: &'ser super::PlainType,
        pub(super) state: Box<PlainTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum PlainTypeSerializerState<'ser> {
        Init__,
        Item(IterSerializer<'ser, Option<&'ser String>, String>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> PlainTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    PlainTypeSerializerState::Init__ => {
                        *self.state = PlainTypeSerializerState::Item(
                            IterSerializer::new(self.value.item.as_ref(), Some("tns:Item"), false)
                                .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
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
                    PlainTypeSerializerState::Item(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = PlainTypeSerializerState::End__,
                    },
                    PlainTypeSerializerState::End__ => {
                        *self.state = PlainTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    PlainTypeSerializerState::Done__ => return Ok(None),
                    PlainTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for PlainTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = PlainTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct SameTypeSerializer<'ser> {
        pub(super) value: &'ser super::SameType,
        pub(super) state: Box<SameTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum SameTypeSerializerState<'ser> {
        Init__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> SameTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    SameTypeSerializerState::Init__ => {
                        *self.state = SameTypeSerializerState::Done__;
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
                        helper.write_attrib_opt(&mut bytes, "Id", &self.value.id)?;
                        helper.end_ns_scope();
                        return Ok(Some(Event::Empty(bytes)));
                    }
                    SameTypeSerializerState::Done__ => return Ok(None),
                    SameTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for SameTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = SameTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct SharedTypeSerializer<'ser> {
        pub(super) value: &'ser super::SharedType,
        pub(super) state: Box<SharedTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum SharedTypeSerializerState<'ser> {
        Init__,
        Item(IterSerializer<'ser, Option<&'ser String>, String>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> SharedTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    SharedTypeSerializerState::Init__ => {
                        *self.state = SharedTypeSerializerState::Item(
                            IterSerializer::new(self.value.item.as_ref(), Some("tns:Item"), false)
                                .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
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
                    SharedTypeSerializerState::Item(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = SharedTypeSerializerState::End__,
                    },
                    SharedTypeSerializerState::End__ => {
                        *self.state = SharedTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    SharedTypeSerializerState::Done__ => return Ok(None),
                    SharedTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for SharedTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = SharedTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
}
