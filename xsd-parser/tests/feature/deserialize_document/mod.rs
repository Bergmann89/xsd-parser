use xsd_parser::{Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/deserialize_document/schema.xsd",
        "tests/feature/deserialize_document/expected/quick_xml.rs",
        Config::test_default()
            .with_quick_xml_deserialize()
            .with_generate([(IdentType::Element, "tns:Root")]),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read {
    use xsd_parser_runtime::quick_xml::{
        DeserializeAsync, DeserializeDocumentAsync, DeserializeDocumentSync, DeserializeSync,
        ErrorKind, SliceReader,
    };

    use super::quick_xml::Root;

    #[test]
    fn accepts_trailing_misc_sync() {
        for xml in [
            r#"<tns:Root xmlns:tns="http://example.com"/>  <!-- comment -->  <?pi data?>  "#,
            r#"<tns:Root xmlns:tns="http://example.com"><tns:Value>ok</tns:Value></tns:Root>
            <!-- trailing comment -->
            <?target instruction?>
            "#,
        ] {
            Root::deserialize_document(&mut SliceReader::new(xml)).unwrap();
        }
    }

    #[test]
    fn rejects_trailing_content_sync() {
        for xml in [
            r#"<tns:Root xmlns:tns="http://example.com"/><extra/>"#,
            r#"<tns:Root xmlns:tns="http://example.com"><tns:Value>ok</tns:Value></tns:Root><extra/>"#,
            r#"<tns:Root xmlns:tns="http://example.com"/>stray text"#,
            r#"<tns:Root xmlns:tns="http://example.com"/><![CDATA[x]]>"#,
            r#"<tns:Root xmlns:tns="http://example.com"/><?xml version="1.0"?>"#,
        ] {
            let err = Root::deserialize_document(&mut SliceReader::new(xml)).unwrap_err();
            assert!(
                matches!(err.kind, ErrorKind::UnexpectedEvent(_)),
                "input {xml:?}: unexpected error {err:?}"
            );
        }
    }

    #[test]
    fn deserialize_still_allows_streaming_sync() {
        let xml = r#"<tns:Root xmlns:tns="http://example.com"><tns:Value>a</tns:Value></tns:Root><tns:Root xmlns:tns="http://example.com"><tns:Value>b</tns:Value></tns:Root>"#;
        let mut reader = SliceReader::new(xml);

        let first = Root::deserialize(&mut reader).unwrap();
        let second = Root::deserialize(&mut reader).unwrap();
        assert_eq!(first.value.as_deref(), Some("a"));
        assert_eq!(second.value.as_deref(), Some("b"));
    }

    #[tokio::test]
    async fn validates_trailing_content_async() {
        let valid = r#"<tns:Root xmlns:tns="http://example.com"/> <!-- ok --> <?pi x?> "#;
        Root::deserialize_document_async(&mut SliceReader::new(valid))
            .await
            .unwrap();

        for xml in [
            r#"<tns:Root xmlns:tns="http://example.com"/><extra/>"#,
            r#"<tns:Root xmlns:tns="http://example.com"><tns:Value>ok</tns:Value></tns:Root>stray"#,
            r#"<tns:Root xmlns:tns="http://example.com"/><![CDATA[x]]>"#,
        ] {
            let err = Root::deserialize_document_async(&mut SliceReader::new(xml))
                .await
                .unwrap_err();
            assert!(
                matches!(err.kind, ErrorKind::UnexpectedEvent(_)),
                "input {xml:?}: unexpected error {err:?}"
            );
        }
    }

    #[tokio::test]
    async fn deserialize_still_allows_streaming_async() {
        let xml = r#"<tns:Root xmlns:tns="http://example.com"><tns:Value>a</tns:Value></tns:Root><tns:Root xmlns:tns="http://example.com"><tns:Value>b</tns:Value></tns:Root>"#;
        let mut reader = SliceReader::new(xml);

        let first = Root::deserialize_async(&mut reader).await.unwrap();
        let second = Root::deserialize_async(&mut reader).await.unwrap();
        assert_eq!(first.value.as_deref(), Some("a"));
        assert_eq!(second.value.as_deref(), Some("b"));
    }
}
