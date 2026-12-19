pub mod er {
    use xsd_parser_runtime::xml::Token;
    #[derive(Debug)]
    pub struct CatalogType {
        pub id: Option<Token>,
        pub prefer: Option<SystemOrPublicType>,
        pub content: Vec<CatalogTypeContent>,
    }
    #[derive(Debug)]
    pub enum CatalogTypeContent {
        Public(PublicType),
        System(SystemType),
        Uri(UriType),
        RewriteSystem(RewriteSystemType),
        RewriteUri(RewriteUriType),
        UriSuffix(UriSuffixType),
        SystemSuffix(SystemSuffixType),
        DelegatePublic(DelegatePublicType),
        DelegateSystem(DelegateSystemType),
        DelegateUri(DelegateUriType),
        NextCatalog(NextCatalogType),
        Group(GroupType),
    }
    pub type Catalog = CatalogType;
    #[derive(Debug)]
    pub struct DelegatePublicType {
        pub public_id_start_string: String,
        pub catalog: Token,
        pub id: Option<Token>,
    }
    pub type DelegatePublic = DelegatePublicType;
    #[derive(Debug)]
    pub struct DelegateSystemType {
        pub system_id_start_string: String,
        pub catalog: Token,
        pub id: Option<Token>,
    }
    pub type DelegateSystem = DelegateSystemType;
    #[derive(Debug)]
    pub struct DelegateUriType {
        pub uri_start_string: String,
        pub catalog: Token,
        pub id: Option<Token>,
    }
    pub type DelegateUri = DelegateUriType;
    #[derive(Debug)]
    pub struct GroupType {
        pub prefer: Option<SystemOrPublicType>,
        pub id: Option<Token>,
        pub content: Vec<GroupTypeContent>,
    }
    #[derive(Debug)]
    pub enum GroupTypeContent {
        Public(PublicType),
        System(SystemType),
        Uri(UriType),
        RewriteSystem(RewriteSystemType),
        RewriteUri(RewriteUriType),
        UriSuffix(UriSuffixType),
        SystemSuffix(SystemSuffixType),
        DelegatePublic(DelegatePublicType),
        DelegateSystem(DelegateSystemType),
        DelegateUri(DelegateUriType),
        NextCatalog(NextCatalogType),
    }
    pub type Group = GroupType;
    #[derive(Debug)]
    pub struct NextCatalogType {
        pub catalog: Token,
        pub id: Option<Token>,
    }
    pub type NextCatalog = NextCatalogType;
    pub type PartialPublicIdentifierType = String;
    pub type PubIdCharsType = String;
    #[derive(Debug)]
    pub struct PublicType {
        pub public_id: String,
        pub uri: Token,
        pub id: Option<Token>,
    }
    pub type Public = PublicType;
    pub type PublicIdentifierType = String;
    #[derive(Debug)]
    pub struct RewriteSystemType {
        pub system_id_start_string: String,
        pub rewrite_prefix: String,
        pub id: Option<Token>,
    }
    pub type RewriteSystem = RewriteSystemType;
    #[derive(Debug)]
    pub struct RewriteUriType {
        pub uri_start_string: String,
        pub rewrite_prefix: String,
        pub id: Option<Token>,
    }
    pub type RewriteUri = RewriteUriType;
    #[derive(Debug)]
    pub struct SystemType {
        pub system_id: String,
        pub uri: Token,
        pub id: Option<Token>,
    }
    pub type System = SystemType;
    #[derive(Debug)]
    pub enum SystemOrPublicType {
        System,
        Public,
    }
    #[derive(Debug)]
    pub struct SystemSuffixType {
        pub system_id_suffix: String,
        pub uri: Token,
        pub id: Option<Token>,
    }
    pub type SystemSuffix = SystemSuffixType;
    #[derive(Debug)]
    pub struct UriType {
        pub name: Token,
        pub uri: Token,
        pub id: Option<Token>,
    }
    pub type Uri = UriType;
    #[derive(Debug)]
    pub struct UriSuffixType {
        pub uri_suffix: String,
        pub uri: Token,
        pub id: Option<Token>,
    }
    pub type UriSuffix = UriSuffixType;
}
pub mod xs {
    use xsd_parser_runtime::xml::{Base64String, HexString, NormalizedString, Token};
    #[derive(Debug, Default)]
    pub struct EntitiesType(pub Vec<EntityType>);
    pub type EntityType = Token;
    pub type IdType = Token;
    pub type IdrefType = Token;
    pub type IdrefsType = EntitiesType;
    pub type NcNameType = Token;
    pub type NmtokenType = Token;
    pub type NmtokensType = EntitiesType;
    pub type NotationType = Token;
    pub type NameType = Token;
    pub type QNameType = Token;
    pub type AnySimpleType = String;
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
}
