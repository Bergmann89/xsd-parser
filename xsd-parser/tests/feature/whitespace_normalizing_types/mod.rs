use xsd_parser::{
    config::{GeneratorFlags, Namespace, OptimizerFlags},
    models::meta::ReferenceMeta,
    Config, IdentType, TypeIdent,
};

use crate::utils::{generate_test, ConfigEx};

fn default_config() -> Config {
    Config::test_default()
        .with_generate([(IdentType::Element, "tns:Root")])
        .with_derive(["Debug", "PartialEq"])
}

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/whitespace_normalizing_types/schema.xsd",
        "tests/feature/whitespace_normalizing_types/expected/quick_xml.rs",
        default_config().with_quick_xml(),
    );
}

#[test]
fn generate_quick_xml_facets_advanced_enums() {
    generate_test(
        "tests/feature/whitespace_normalizing_types/schema.xsd",
        "tests/feature/whitespace_normalizing_types/expected/quick_xml_facets.rs",
        default_config()
            .without_optimizer_flags(OptimizerFlags::USE_UNRESTRICTED_BASE_TYPE_SIMPLE)
            .with_advanced_enums()
            .with_quick_xml(),
    );
}

#[test]
fn generate_quick_xml_override_string() {
    generate_test(
        "tests/feature/whitespace_normalizing_types/schema.xsd",
        "tests/feature/whitespace_normalizing_types/expected/quick_xml_override_string.rs",
        default_config()
            .with_type(
                (IdentType::Type, Namespace::XS, "normalizedString"),
                ReferenceMeta::new(TypeIdent::STRING),
            )
            .with_type(
                (IdentType::Type, Namespace::XS, "token"),
                ReferenceMeta::new(TypeIdent::STRING),
            )
            .with_quick_xml(),
    );
}

#[test]
fn generate_quick_xml_nillable_mixed() {
    generate_test(
        "tests/feature/whitespace_normalizing_types/schema_nillable_mixed.xsd",
        "tests/feature/whitespace_normalizing_types/expected/quick_xml_nillable_mixed.rs",
        default_config()
            .with_generator_flags(
                GeneratorFlags::NILLABLE_TYPE_SUPPORT | GeneratorFlags::MIXED_TYPE_SUPPORT,
            )
            .with_quick_xml(),
    );
}

#[test]
fn generate_quick_xml_merge_enum_unions() {
    generate_test(
        "tests/feature/whitespace_normalizing_types/schema_merge_enum_unions.xsd",
        "tests/feature/whitespace_normalizing_types/expected/quick_xml_merge_enum_unions.rs",
        default_config()
            .with_optimizer_flags(OptimizerFlags::MERGE_ENUM_UNIONS)
            .with_quick_xml(),
    );
}

#[test]
fn generate_serde_quick_xml() {
    generate_test(
        "tests/feature/whitespace_normalizing_types/schema.xsd",
        "tests/feature/whitespace_normalizing_types/expected/serde_quick_xml.rs",
        default_config().with_serde_quick_xml(),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_default {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_facets {
    include!("expected/quick_xml_facets.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_override_string {
    include!("expected/quick_xml_override_string.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_nillable_mixed {
    include!("expected/quick_xml_nillable_mixed.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml_merge_enum_unions {
    include!("expected/quick_xml_merge_enum_unions.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod serde_quick_xml {
    include!("expected/serde_quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod runtime {
    use xsd_parser_runtime::facets::ValidateError;
    use xsd_parser_runtime::quick_xml::{
        DeserializeBytes, DeserializeHelper, DeserializeSync, ErrorKind, SerializeSync,
        SliceReader, Writer,
    };
    use xsd_parser_runtime::xml::{NormalizedString, Token};

    const SAMPLE_XML: &str = concat!(
        r#"<tns:Root xmlns:tns="http://example.com""#,
        r#" textAttr="  keep &#9; attr  ""#,
        r#" normalizedAttr="  a&#9;b&#10;  c  ""#,
        r#" tokAttr="  foo&#9;  bar&#10; ""#,
        r#" idAttr="  id_attr  ""#,
        r#" nmtokenAttr="&#9;nm.attr&#10;""#,
        r#" dateAttr="  2020-01-01 &#9;""#,
        r#" uriAttr="&#10; https://example.com/a  ""#,
        r#" qnameAttr="  tns:Local &#10;""#,
        r#" tokEnumAttr="  alpha  ">"#,
        "<tns:Text>  keep \t elem \n </tns:Text>",
        "<tns:Normalized>  a\tb\n  c  </tns:Normalized>",
        "<tns:Tok>\n  foo\t   bar  \r\n</tns:Tok>",
        "<tns:Lang> \ten-US\n </tns:Lang>",
        "<tns:IdElem>  id_elem  </tns:IdElem>",
        "<tns:NmtokenElem>\t nm.elem \n</tns:NmtokenElem>",
        "<tns:NmtokensElem>  one   two\t\nthree  </tns:NmtokensElem>",
        "<tns:IdrefsElem>\n  id1  id2 \t</tns:IdrefsElem>",
        "<tns:DateElem> \t2020-01-01\n </tns:DateElem>",
        "<tns:UriElem>\n  https://example.com/path  \t</tns:UriElem>",
        "<tns:QNameElem>  tns:Name \n</tns:QNameElem>",
        "<tns:Replaced>  x\ty\nz  </tns:Replaced>",
        "<tns:Collapsed>  p\tq   r  </tns:Collapsed>",
        "<tns:Code> \tABC\n </tns:Code>",
        "<tns:IsoDateElem> \t2024-12-31\n </tns:IsoDateElem>",
        "<tns:TokEnum>\n  beta   gamma \t</tns:TokEnum>",
        "<tns:NormEnum>one\ttwo</tns:NormEnum>",
        "<tns:StrEnum>exact</tns:StrEnum>",
        "<tns:DateEnumElem> \t2020-01-01\n </tns:DateEnumElem>",
        "<tns:IntEnumElem> \t42\n </tns:IntEnumElem>",
        "<tns:StrOrDateElem>  2023-05-06  </tns:StrOrDateElem>",
        "<tns:LangOrStrElem> \tde-DE\n </tns:LangOrStrElem>",
        "<tns:IntOrTokElem>  42  </tns:IntOrTokElem>",
        r#"<tns:SimpleTok code="  c1  ">  tok  body  </tns:SimpleTok>"#,
        r#"<tns:SimpleNorm label="  l&#9;1  ">  norm&#9;body  </tns:SimpleNorm>"#,
        "</tns:Root>",
    );

    #[test]
    fn quick_xml_roundtrip_and_whitespace_rules() {
        use super::quick_xml_default::{
            DateEnumType, IntEnumType, IntOrTokenUnionType, LangOrStringUnionType,
            NormalizedEnumType, Root, StringEnumType, StringOrDateUnionType, TokenEnumType,
        };

        let root = Root::deserialize(&mut SliceReader::new(SAMPLE_XML)).unwrap();

        // Field types: xs:string -> String, xs:normalizedString -> NormalizedString,
        // xs:token and collapse built-ins -> Token.
        let text: &String = &root.text;
        let normalized: &NormalizedString = &root.normalized;
        let tok: &Token = &root.tok;
        let lang: &Token = &root.lang;
        let id_elem: &Token = &root.id_elem;
        let nmtoken_elem: &Token = &root.nmtoken_elem;
        let nmtokens: &Vec<Token> = &root.nmtokens_elem.0;
        let idrefs: &Vec<Token> = &root.idrefs_elem.0;
        let date_elem: &Token = &root.date_elem;
        let uri_elem: &Token = &root.uri_elem;
        let q_name_elem: &Token = &root.q_name_elem;

        // xs:string preserves all whitespace in elements and attributes.
        assert_eq!(text, "  keep \t elem \n ");
        assert_eq!(root.text_attr, "  keep \t attr  ");

        // xs:normalizedString replaces #x9/#xA/#xD with #x20 without collapsing or trimming.
        assert_eq!(normalized, "  a b   c  ");
        assert_eq!(root.normalized_attr, "  a b   c  ");
        assert_eq!(root.norm_default, " a b ");

        // xs:token and its derived types collapse whitespace.
        assert_eq!(tok, "foo bar");
        assert_eq!(root.tok_attr, "foo bar");
        assert_eq!(root.tok_default, "default tok");
        assert_eq!(lang, "en-US");
        assert_eq!(id_elem, "id_elem");
        assert_eq!(root.id_attr, "id_attr");
        assert_eq!(nmtoken_elem, "nm.elem");
        assert_eq!(root.nmtoken_attr, "nm.attr");
        assert_eq!(nmtokens, &["one", "two", "three"]);
        assert_eq!(idrefs, &["id1", "id2"]);

        // Other built-in collapse types (xs:date, xs:anyURI, xs:QName) map to Token.
        assert_eq!(date_elem, "2020-01-01");
        assert_eq!(root.date_attr, "2020-01-01");
        assert_eq!(uri_elem, "https://example.com/path");
        assert_eq!(root.uri_attr, "https://example.com/a");
        assert_eq!(q_name_elem, "tns:Name");
        assert_eq!(root.qname_attr, "tns:Local");

        // Restricted token/date types normalize through Token.
        assert_eq!(root.code, "ABC");
        assert_eq!(root.iso_date_elem, "2024-12-31");

        // Enums apply their base type's whitespace rule.
        assert!(matches!(root.tok_enum, TokenEnumType::BetaGamma));
        assert!(matches!(root.tok_enum_attr, TokenEnumType::Alpha));
        assert!(matches!(root.tok_enum_default, TokenEnumType::Alpha));
        assert!(matches!(root.norm_enum, NormalizedEnumType::OneTwo));
        assert!(matches!(root.str_enum, StringEnumType::Exact));
        assert!(matches!(root.date_enum_elem, DateEnumType::_2020_01_01));
        assert!(matches!(root.int_enum_elem, IntEnumType::_42));

        // Unions keep distinct String and Token variants.
        assert!(matches!(
            &root.str_or_date_elem,
            Some(StringOrDateUnionType::String(s)) if s == "  2023-05-06  "
        ));
        assert!(matches!(
            &root.lang_or_str_elem,
            Some(LangOrStringUnionType::Token(t)) if t == "de-DE"
        ));
        assert!(matches!(
            root.int_or_tok_elem,
            Some(IntOrTokenUnionType::I32(42))
        ));

        // SimpleContent extensions of xs:token / xs:normalizedString normalize content and attrs.
        assert_eq!(root.simple_tok.code, "c1");
        assert_eq!(root.simple_tok.content, "tok body");
        assert_eq!(root.simple_norm.label, "  l 1  ");
        assert_eq!(root.simple_norm.content, "  norm body  ");

        // Serialize and re-deserialize roundtrip.
        let mut buf = Vec::new();
        let mut writer = Writer::new(&mut buf);
        root.serialize("tns:Root", &mut writer).unwrap();
        let xml_out = String::from_utf8(buf).unwrap();
        let roundtripped = Root::deserialize(&mut SliceReader::new(&xml_out)).unwrap();
        assert_eq!(roundtripped, root);
    }

    #[test]
    fn quick_xml_string_enum_rejects_whitespace_padding() {
        use super::quick_xml_default::Root;

        let bad_xml = SAMPLE_XML.replace(
            "<tns:StrEnum>exact</tns:StrEnum>",
            "<tns:StrEnum> exact </tns:StrEnum>",
        );
        let err = Root::deserialize(&mut SliceReader::new(&bad_xml)).unwrap_err();

        assert!(
            matches!(err.kind, ErrorKind::UnknownOrInvalidValue(_)),
            "{err:?}"
        );
    }

    #[test]
    fn quick_xml_token_pattern_rejects_invalid_value() {
        use super::quick_xml_facets::Root;

        let bad_xml = SAMPLE_XML.replace(
            "<tns:Code> \tABC\n </tns:Code>",
            "<tns:Code> \t123\n </tns:Code>",
        );
        let err = Root::deserialize(&mut SliceReader::new(&bad_xml)).unwrap_err();

        assert!(
            matches!(
                err.kind,
                ErrorKind::InvalidValue(_, ValidateError::Pattern(_))
            ),
            "{err:?}"
        );
    }

    #[test]
    fn quick_xml_facets_and_advanced_enums() {
        use super::quick_xml_facets::{
            DateEnumType, IntEnumType, NormalizedEnumType, Root, StringEnumType, TokenEnumType,
        };

        let root = Root::deserialize(&mut SliceReader::new(SAMPLE_XML)).unwrap();

        // Explicit <xs:whiteSpace> facets on xs:string restrictions apply, because
        // `USE_UNRESTRICTED_BASE_TYPE_SIMPLE` is disabled and the restricted
        // types are generated.
        assert_eq!(root.replaced.0, "  x y z  ");
        assert_eq!(root.collapsed.0, "p q r");

        // Pattern restrictions on xs:token / xs:date validate against the normalized value.
        assert_eq!(root.code.0, "ABC");
        assert_eq!(root.iso_date_elem.0, "2024-12-31");

        // Advanced enums expose const values and match after base-type normalization.
        assert_eq!(TokenEnumType::VALUE_ALPHA, "alpha");
        assert_eq!(TokenEnumType::VALUE_BETA_GAMMA, "beta gamma");
        assert_eq!(NormalizedEnumType::VALUE_ONE_TWO, "one two");
        assert_eq!(DateEnumType::VALUE_2020_01_01, "2020-01-01");
        assert_eq!(IntEnumType::VALUE_42, &42);
        assert!(matches!(root.tok_enum, TokenEnumType::BetaGamma));
        assert!(matches!(root.tok_enum_attr, TokenEnumType::Alpha));
        assert!(matches!(root.tok_enum_default, TokenEnumType::Alpha));
        assert!(matches!(root.norm_enum, NormalizedEnumType::OneTwo));
        assert!(matches!(root.str_enum, StringEnumType::Exact));
        assert!(matches!(root.date_enum_elem, DateEnumType::_2020_01_01));
        assert!(matches!(root.int_enum_elem, IntEnumType::_42));
    }

    #[test]
    fn quick_xml_override_maps_types_back_to_string() {
        use super::quick_xml_override_string::Root;

        // With xs:normalizedString and xs:token overridden back to String,
        // generated fields are plain String and preserve whitespace (no Token/NormalizedString).
        let xml = concat!(
            r#"<tns:Root xmlns:tns="http://example.com""#,
            r#" textAttr="  keep &#9; attr  ""#,
            r#" normalizedAttr="  a&#9;b&#10;  c  ""#,
            r#" tokAttr="  foo&#9;  bar&#10; ""#,
            r#" idAttr="  id_attr  ""#,
            r#" nmtokenAttr="&#9;nm.attr&#10;""#,
            r#" dateAttr="2020-01-01""#,
            r#" uriAttr="https://example.com/a""#,
            r#" qnameAttr="tns:Local""#,
            r#" tokEnumAttr="alpha">"#,
            "<tns:Text>  keep \t elem \n </tns:Text>",
            "<tns:Normalized>  a\tb\n  c  </tns:Normalized>",
            "<tns:Tok>  foo   bar  </tns:Tok>",
            "<tns:Lang>en-US</tns:Lang>",
            "<tns:IdElem>  id_elem  </tns:IdElem>",
            "<tns:NmtokenElem>nm.elem</tns:NmtokenElem>",
            "<tns:NmtokensElem>  one   two\t\nthree  </tns:NmtokensElem>",
            "<tns:IdrefsElem>\n  id1  id2 \t</tns:IdrefsElem>",
            "<tns:DateElem>2020-01-01</tns:DateElem>",
            "<tns:UriElem>https://example.com/path</tns:UriElem>",
            "<tns:QNameElem>tns:Name</tns:QNameElem>",
            "<tns:Replaced>r</tns:Replaced>",
            "<tns:Collapsed>c</tns:Collapsed>",
            "<tns:Code>ABC</tns:Code>",
            "<tns:IsoDateElem>2024-12-31</tns:IsoDateElem>",
            "<tns:TokEnum>beta   gamma</tns:TokEnum>",
            "<tns:NormEnum>one two</tns:NormEnum>",
            "<tns:StrEnum>exact</tns:StrEnum>",
            "<tns:DateEnumElem>2020-01-01</tns:DateEnumElem>",
            "<tns:IntEnumElem> 42 </tns:IntEnumElem>",
            "<tns:StrOrDateElem>2023-05-06</tns:StrOrDateElem>",
            "<tns:LangOrStrElem>de-DE</tns:LangOrStrElem>",
            r#"<tns:SimpleTok code="c1">body</tns:SimpleTok>"#,
            r#"<tns:SimpleNorm label="l1">body</tns:SimpleNorm>"#,
            "</tns:Root>",
        );

        let root = Root::deserialize(&mut SliceReader::new(xml)).unwrap();

        let normalized: &String = &root.normalized;
        let tok: &String = &root.tok;
        let lang: &String = &root.lang;
        let id_elem: &String = &root.id_elem;
        let nmtoken_elem: &String = &root.nmtoken_elem;
        let nmtokens: &Vec<String> = &root.nmtokens_elem.0;
        let idrefs: &Vec<String> = &root.idrefs_elem.0;
        let date_elem: &String = &root.date_elem;

        assert_eq!(normalized, "  a\tb\n  c  ");
        assert_eq!(tok, "  foo   bar  ");
        assert_eq!(lang, "en-US");
        assert_eq!(id_elem, "  id_elem  ");
        assert_eq!(nmtoken_elem, "nm.elem");
        assert_eq!(nmtokens, &["one", "two", "three"]);
        assert_eq!(idrefs, &["id1", "id2"]);
        assert_eq!(date_elem, "2020-01-01");
    }

    #[test]
    fn quick_xml_override_string_keeps_schema_whitespace_of_enums() {
        use super::quick_xml_override_string::TokenEnumType;

        // `xs:token` is mapped to `String`, so the type does not normalize the
        // value. The enumeration still collapses it, because the schema says so.
        let mut helper = DeserializeHelper::default();
        let value = TokenEnumType::deserialize_bytes(&mut helper, b"\n  beta   gamma \t");

        assert!(matches!(value, Ok(TokenEnumType::BetaGamma)));
    }

    #[test]
    fn quick_xml_merged_token_enums_collapse_whitespace() {
        use super::quick_xml_merge_enum_unions::{ColorOrSizeType, Root};

        let xml = concat!(
            r#"<tns:Root xmlns:tns="http://example.com">"#,
            "<tns:Value>  light \t red </tns:Value>",
            "<tns:Value>\nextra   large\n</tns:Value>",
            "</tns:Root>",
        );

        let root = Root::deserialize(&mut SliceReader::new(xml)).unwrap();

        assert!(matches!(
            root.value.as_slice(),
            [ColorOrSizeType::LightRed, ColorOrSizeType::ExtraLarge]
        ));
    }

    #[test]
    fn nillable_and_mixed_token_fields_normalize() {
        use super::quick_xml_nillable_mixed::Root;

        let xml = concat!(
            r#"<tns:Root xmlns:tns="http://example.com" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">"#,
            "<tns:NilDate> \t2020-01-01\n </tns:NilDate>",
            r#"<tns:NilDateNil xsi:nil="true"/>"#,
            "<tns:MixedBox>hi<tns:Date>\n  2021-06-15 \t</tns:Date>end</tns:MixedBox>",
            "</tns:Root>",
        );

        let root = Root::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert_eq!(root.nil_date.0.as_deref(), Some("2020-01-01"));
        assert!(root.nil_date_nil.is_nil());
        assert_eq!(root.mixed_box.date.value, "2021-06-15");
    }

    #[test]
    fn serde_quick_xml_normalizes_and_handles_empty_simple_content() {
        use super::serde_quick_xml::Root;

        let xml = concat!(
            r#"<Root xmlns="http://example.com""#,
            r#" textAttr="  keep &#9; attr  ""#,
            r#" normalizedAttr="  a&#9;b&#10;  c  ""#,
            r#" tokAttr="  foo&#9;  bar&#10; ""#,
            r#" idAttr="  id_attr  ""#,
            r#" nmtokenAttr="&#9;nm.attr&#10;""#,
            r#" dateAttr="  2020-01-01  ""#,
            r#" uriAttr="  https://example.com/a  ""#,
            r#" qnameAttr="  tns:Local  ""#,
            r#" tokEnumAttr="alpha">"#,
            "<Text>  keep \t elem \n </Text>",
            "<Normalized>  a\tb\n  c  </Normalized>",
            "<Tok>\n  foo\t   bar  \r\n</Tok>",
            "<Lang> \ten-US\n </Lang>",
            "<IdElem>  id_elem  </IdElem>",
            "<NmtokenElem>\t nm.elem \n</NmtokenElem>",
            "<NmtokensElem>one</NmtokensElem>",
            "<IdrefsElem>id1</IdrefsElem>",
            "<DateElem>  2020-01-01  </DateElem>",
            "<UriElem>  https://example.com/path  </UriElem>",
            "<QNameElem>  tns:Name  </QNameElem>",
            "<Replaced>r</Replaced>",
            "<Collapsed>c</Collapsed>",
            "<Code> \tABC\n </Code>",
            "<IsoDateElem>  2024-12-31  </IsoDateElem>",
            "<TokEnum>beta gamma</TokEnum>",
            "<NormEnum>one two</NormEnum>",
            "<StrEnum>exact</StrEnum>",
            "<DateEnumElem>2020-01-01</DateEnumElem>",
            "<IntEnumElem>42</IntEnumElem>",
            r#"<SimpleTok code="  c1  "/>"#,
            r#"<SimpleNorm label="  l&#9;1  "/>"#,
            "</Root>",
        );

        let root: Root = quick_xml::de::from_str(xml).unwrap();
        assert_eq!(root.text, "  keep \t elem \n ");
        assert_eq!(root.normalized, "  a b   c  ");
        assert_eq!(root.normalized_attr, "  a b   c  ");
        assert_eq!(root.tok, "foo bar");
        assert_eq!(root.tok_attr, "foo bar");
        assert_eq!(root.lang, "en-US");
        assert_eq!(root.id_elem, "id_elem");
        assert_eq!(root.id_attr, "id_attr");
        assert_eq!(root.nmtoken_elem, "nm.elem");
        assert_eq!(root.date_elem, "2020-01-01");
        assert_eq!(root.date_attr, "2020-01-01");
        assert_eq!(root.uri_elem, "https://example.com/path");
        assert_eq!(root.q_name_elem, "tns:Name");
        assert_eq!(root.code, "ABC");
        assert_eq!(root.iso_date_elem, "2024-12-31");
        assert_eq!(root.simple_tok.code, "c1");
        assert_eq!(root.simple_tok.content, "");
        assert_eq!(root.simple_norm.label, "  l 1  ");
        assert_eq!(root.simple_norm.content, "");
    }
}
