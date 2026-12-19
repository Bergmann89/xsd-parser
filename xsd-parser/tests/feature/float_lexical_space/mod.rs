use xsd_parser::{Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_quick_xml() {
    generate_test(
        "tests/feature/float_lexical_space/schema.xsd",
        "tests/feature/float_lexical_space/expected/quick_xml.rs",
        Config::test_default()
            .with_quick_xml()
            .with_generate([(IdentType::Element, "tns:Root")]),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod quick_xml {
    include!("expected/quick_xml.rs");
}

#[cfg(not(feature = "update-expectations"))]
mod read_write {
    use xsd_parser_runtime::quick_xml::{DeserializeSync, SerializeSync, SliceReader, Writer};

    use super::quick_xml::Root;

    #[test]
    fn accepts_xsd_special_and_finite_floats() {
        let xml = r#"<tns:Root xmlns:tns="http://example.com"><tns:Single>INF</tns:Single><tns:Double>-INF</tns:Double></tns:Root>"#;
        let root = Root::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert!(root.single.is_infinite() && root.single.is_sign_positive());
        assert!(root.double.is_infinite() && root.double.is_sign_negative());

        let xml = r#"<tns:Root xmlns:tns="http://example.com"><tns:Single>+INF</tns:Single><tns:Double>+INF</tns:Double></tns:Root>"#;
        let root = Root::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert!(root.single.is_infinite() && root.single.is_sign_positive());
        assert!(root.double.is_infinite() && root.double.is_sign_positive());

        let xml = r#"<tns:Root xmlns:tns="http://example.com"><tns:Single>NaN</tns:Single><tns:Double> -1.5e2 </tns:Double></tns:Root>"#;
        let root = Root::deserialize(&mut SliceReader::new(xml)).unwrap();
        assert!(root.single.is_nan());
        assert!((root.double - (-150.0)).abs() < f64::EPSILON);
    }

    #[test]
    fn rejects_non_xsd_float_literals() {
        for bad in [
            "inf",
            "-inf",
            "+inf",
            "infinity",
            "Infinity",
            "-Infinity",
            "nan",
            "NAN",
            "+NaN",
            "-NaN",
        ] {
            let xml = format!(
                r#"<tns:Root xmlns:tns="http://example.com"><tns:Single>{bad}</tns:Single><tns:Double>0</tns:Double></tns:Root>"#
            );
            assert!(
                Root::deserialize(&mut SliceReader::new(&xml)).is_err(),
                "xs:float accepted invalid literal {bad:?}"
            );

            let xml = format!(
                r#"<tns:Root xmlns:tns="http://example.com"><tns:Single>0</tns:Single><tns:Double>{bad}</tns:Double></tns:Root>"#
            );
            assert!(
                Root::deserialize(&mut SliceReader::new(&xml)).is_err(),
                "xs:double accepted invalid literal {bad:?}"
            );
        }
    }

    #[test]
    fn serializes_xsd_special_floats() {
        let root = Root {
            single: f32::INFINITY,
            double: f64::NEG_INFINITY,
        };
        let mut writer = Writer::new(Vec::new());
        root.serialize("tns:Root", &mut writer).unwrap();
        let xml = String::from_utf8(writer.into_inner()).unwrap();
        assert!(xml.contains("<tns:Single>INF</tns:Single>"), "xml: {xml}");
        assert!(xml.contains("<tns:Double>-INF</tns:Double>"), "xml: {xml}");

        let roundtrip = Root::deserialize(&mut SliceReader::new(&xml)).unwrap();
        assert!(roundtrip.single.is_infinite() && roundtrip.single.is_sign_positive());
        assert!(roundtrip.double.is_infinite() && roundtrip.double.is_sign_negative());

        let root_nan = Root {
            single: f32::NAN,
            double: f64::NAN,
        };
        let mut writer = Writer::new(Vec::new());
        root_nan.serialize("tns:Root", &mut writer).unwrap();
        let xml = String::from_utf8(writer.into_inner()).unwrap();
        assert!(xml.contains("<tns:Single>NaN</tns:Single>"), "xml: {xml}");
        assert!(xml.contains("<tns:Double>NaN</tns:Double>"), "xml: {xml}");
    }
}
