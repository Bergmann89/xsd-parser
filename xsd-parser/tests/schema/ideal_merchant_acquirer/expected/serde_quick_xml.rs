use serde::{Deserialize, Serialize};
use xsd_parser_runtime::xml::{Base64String, Token};
pub type DirectoryReq = DirectoryReqType;
#[derive(Debug, Deserialize, Serialize)]
pub struct DirectoryReqType {
    #[serde(rename = "@version")]
    pub version: String,
    #[serde(rename = "createDateTimestamp")]
    pub create_date_timestamp: Token,
    #[serde(rename = "Merchant")]
    pub merchant: DirectoryReqMerchantType,
    #[serde(rename = "Signature")]
    pub signature: SignatureType,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct DirectoryReqMerchantType {
    #[serde(rename = "merchantID")]
    pub merchant_id: Token,
    #[serde(rename = "subID")]
    pub sub_id: usize,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct SignatureType {
    #[serde(default, rename = "@Id")]
    pub id: Option<Token>,
    #[serde(rename = "SignedInfo")]
    pub signed_info: SignedInfoType,
    #[serde(rename = "SignatureValue")]
    pub signature_value: SignatureValueType,
    #[serde(default, rename = "KeyInfo")]
    pub key_info: Option<KeyInfoType>,
    #[serde(default, rename = "Object")]
    pub object: Vec<ObjectType>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct SignedInfoType {
    #[serde(default, rename = "@Id")]
    pub id: Option<Token>,
    #[serde(rename = "CanonicalizationMethod")]
    pub canonicalization_method: CanonicalizationMethodType,
    #[serde(rename = "SignatureMethod")]
    pub signature_method: SignatureMethodType,
    #[serde(default, rename = "Reference")]
    pub reference: Vec<ReferenceType>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct SignatureValueType {
    #[serde(default, rename = "@Id")]
    pub id: Option<Token>,
    #[serde(default, rename = "$text")]
    pub content: Base64String,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct KeyInfoType {
    #[serde(default, rename = "@Id")]
    pub id: Option<Token>,
    #[serde(rename = "$value")]
    pub content: Vec<KeyInfoTypeContent>,
}
#[derive(Debug, Deserialize, Serialize)]
pub enum KeyInfoTypeContent {
    #[serde(rename = "KeyName")]
    KeyName(String),
    #[serde(rename = "KeyValue")]
    KeyValue(KeyValueType),
    #[serde(rename = "RetrievalMethod")]
    RetrievalMethod(RetrievalMethodType),
    #[serde(rename = "X509Data")]
    X509Data(X509DataType),
    #[serde(rename = "PGPData")]
    PgpData(PgpDataType),
    #[serde(rename = "SPKIData")]
    SpkiData(SpkiDataType),
    #[serde(rename = "MgmtData")]
    MgmtData(String),
}
#[derive(Debug, Deserialize, Serialize)]
pub struct ObjectType {
    #[serde(default, rename = "@Id")]
    pub id: Option<Token>,
    #[serde(default, rename = "@MimeType")]
    pub mime_type: Option<String>,
    #[serde(default, rename = "@Encoding")]
    pub encoding: Option<Token>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct CanonicalizationMethodType {
    #[serde(rename = "@Algorithm")]
    pub algorithm: Token,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct SignatureMethodType {
    #[serde(rename = "@Algorithm")]
    pub algorithm: Token,
    #[serde(default, rename = "HMACOutputLength")]
    pub hmac_output_length: Option<i32>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct ReferenceType {
    #[serde(default, rename = "@Id")]
    pub id: Option<Token>,
    #[serde(default, rename = "@URI")]
    pub uri: Option<Token>,
    #[serde(default, rename = "@Type")]
    pub type_: Option<Token>,
    #[serde(default, rename = "Transforms")]
    pub transforms: Option<TransformsType>,
    #[serde(rename = "DigestMethod")]
    pub digest_method: DigestMethodType,
    #[serde(rename = "DigestValue")]
    pub digest_value: Base64String,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct KeyValueType {
    #[serde(rename = "$value")]
    pub content: KeyValueTypeContent,
}
#[derive(Debug, Deserialize, Serialize)]
pub enum KeyValueTypeContent {
    #[serde(rename = "DSAKeyValue")]
    DsaKeyValue(DsaKeyValueType),
    #[serde(rename = "RSAKeyValue")]
    RsaKeyValue(RsaKeyValueType),
}
#[derive(Debug, Deserialize, Serialize)]
pub struct RetrievalMethodType {
    #[serde(default, rename = "@URI")]
    pub uri: Option<Token>,
    #[serde(default, rename = "@Type")]
    pub type_: Option<Token>,
    #[serde(default, rename = "Transforms")]
    pub transforms: Option<TransformsType>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct X509DataType {
    #[serde(rename = "$value")]
    pub content: Vec<X509DataTypeContent>,
}
#[derive(Debug, Deserialize, Serialize)]
pub enum X509DataTypeContent {
    #[serde(rename = "X509IssuerSerial")]
    X509IssuerSerial(X509IssuerSerialType),
    #[serde(rename = "X509SKI")]
    X509Ski(Base64String),
    #[serde(rename = "X509SubjectName")]
    X509SubjectName(String),
    #[serde(rename = "X509Certificate")]
    X509Certificate(Base64String),
    #[serde(rename = "X509CRL")]
    X509Crl(Base64String),
}
#[derive(Debug, Deserialize, Serialize)]
pub struct PgpDataType {
    #[serde(rename = "$value")]
    pub content: Vec<PgpDataTypeContent>,
}
#[derive(Debug, Deserialize, Serialize)]
pub enum PgpDataTypeContent {
    #[serde(rename = "PGPKeyID")]
    PgpKeyId(Base64String),
    #[serde(rename = "PGPKeyPacket")]
    PgpKeyPacket(Base64String),
}
#[derive(Debug, Deserialize, Serialize)]
pub struct SpkiDataType {
    #[serde(rename = "$value")]
    pub content: Vec<SpkiDataTypeContent>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct SpkiDataTypeContent {
    #[serde(rename = "SPKISexp")]
    pub spki_sexp: Base64String,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct TransformsType {
    #[serde(default, rename = "Transform")]
    pub transform: Vec<TransformType>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct DigestMethodType {
    #[serde(rename = "@Algorithm")]
    pub algorithm: Token,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct DsaKeyValueType {
    #[serde(default, rename = "P")]
    pub p: Option<Base64String>,
    #[serde(default, rename = "Q")]
    pub q: Option<Base64String>,
    #[serde(default, rename = "G")]
    pub g: Option<Base64String>,
    #[serde(rename = "Y")]
    pub y: Base64String,
    #[serde(default, rename = "J")]
    pub j: Option<Base64String>,
    #[serde(default, rename = "Seed")]
    pub seed: Option<Base64String>,
    #[serde(default, rename = "PgenCounter")]
    pub pgen_counter: Option<Base64String>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct RsaKeyValueType {
    #[serde(rename = "Modulus")]
    pub modulus: Base64String,
    #[serde(rename = "Exponent")]
    pub exponent: Base64String,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct X509IssuerSerialType {
    #[serde(rename = "X509IssuerName")]
    pub x509_issuer_name: String,
    #[serde(rename = "X509SerialNumber")]
    pub x509_serial_number: i32,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct TransformType {
    #[serde(rename = "@Algorithm")]
    pub algorithm: Token,
    #[serde(default, rename = "$value")]
    pub content: Vec<TransformTypeContent>,
}
#[derive(Debug, Deserialize, Serialize)]
pub enum TransformTypeContent {
    #[serde(rename = "XPath")]
    XPath(String),
}
