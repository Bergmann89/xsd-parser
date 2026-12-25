use xsd_parser::{Config, IdentType};

use crate::utils::{generate_test, ConfigEx};

#[test]
fn generate_serde_quick_xml() {
    generate_test(
        "tests/feature/serde_enum_list/schema.xsd",
        "tests/feature/serde_enum_list/expected/serde_quick_xml.rs",
        Config::test_default()
            .with_generate([
                (IdentType::Element, "Palette"),
                (IdentType::Type, "ColorChart"),
            ])
            .with_derive(["Debug", "PartialEq"])
            .with_serde_quick_xml_config(true, false, false),
    );
}

#[cfg(not(feature = "update-expectations"))]
mod serde_quick_xml {
    include!("expected/serde_quick_xml.rs");

    #[test]
    fn repeated_enum_elements_use_their_text() {
        let xml = "<Palette><Color>RED</Color><Color>BLUE</Color></Palette>";
        let palette = quick_xml::de::from_str::<Palette>(xml).unwrap();
        assert_eq!(palette.color, [ColorType::Red, ColorType::Blue]);
        assert_eq!(
            quick_xml::se::to_string_with_root("Palette", &palette).unwrap(),
            xml
        );
    }

    #[test]
    fn single_enum_element_uses_its_text() {
        let xml = "<Palette><Color>BLUE</Color></Palette>";
        let palette = quick_xml::de::from_str::<Palette>(xml).unwrap();
        assert_eq!(palette.color, [ColorType::Blue]);
    }

    #[test]
    fn fixed_arrays_keep_their_length_and_large_array_adapter() {
        let swatches = "<Swatch>BLUE</Swatch>".repeat(33);
        let xml = format!("<Chart><Pair>RED</Pair><Pair>BLUE</Pair>{swatches}</Chart>");
        let chart = quick_xml::de::from_str::<ColorChartType>(&xml).unwrap();
        assert_eq!(chart.pair, [ColorType::Red, ColorType::Blue]);
        assert!(chart.swatch.iter().all(|color| *color == ColorType::Blue));
        assert_eq!(
            quick_xml::se::to_string_with_root("Chart", &chart).unwrap(),
            xml
        );

        let short = xml.replace("<Pair>BLUE</Pair>", "");
        assert!(quick_xml::de::from_str::<ColorChartType>(&short).is_err());
    }

    #[test]
    fn absent_elements_default_to_an_empty_list() {
        let palette = quick_xml::de::from_str::<Palette>("<Palette/>").unwrap();
        assert!(palette.color.is_empty());
    }

    #[test]
    fn unknown_color_is_rejected() {
        let xml = "<Palette><Color>GREEN</Color></Palette>";
        let error = quick_xml::de::from_str::<Palette>(xml).unwrap_err();
        assert!(error.to_string().contains("GREEN"), "{error}");
    }

    #[test]
    fn json_still_uses_strings() {
        let json = r#"{"Color":["BLUE"]}"#;
        let palette = serde_json::from_str::<Palette>(json).unwrap();
        assert_eq!(palette.color, [ColorType::Blue]);
        assert_eq!(serde_json::to_string(&palette).unwrap(), json);
    }
}
