use serde::{Deserialize, Serialize};
pub type Palette = PaletteType;
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct PaletteType {
    #[serde(
        deserialize_with = "PaletteType::__deserialize_color",
        default,
        rename = "Color"
    )]
    pub color: Vec<ColorType>,
}
impl PaletteType {
    fn __deserialize_color<'de, __D: ::serde::Deserializer<'de>>(
        deserializer: __D,
    ) -> ::core::result::Result<Vec<ColorType>, __D::Error> {
        if !deserializer.is_human_readable() {
            return ::serde::Deserialize::deserialize(deserializer);
        }
        let values = <::std::vec::Vec<::std::string::String> as ::serde::Deserialize>::deserialize(
            deserializer,
        )?;
        ::serde::Deserialize::deserialize(::serde::de::IntoDeserializer::into_deserializer(values))
    }
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub enum ColorType {
    #[serde(rename = "RED")]
    Red,
    #[serde(rename = "BLUE")]
    Blue,
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct ColorChartType {
    #[serde(
        deserialize_with = "ColorChartType::__deserialize_pair",
        rename = "Pair"
    )]
    pub pair: [ColorType; 2usize],
    #[serde(
        serialize_with = "::serde_with::As::<[::serde_with::Same; 33]>::serialize",
        deserialize_with = "ColorChartType::__deserialize_swatch",
        rename = "Swatch"
    )]
    pub swatch: [ColorType; 33usize],
}
impl ColorChartType {
    fn __deserialize_pair<'de, __D: ::serde::Deserializer<'de>>(
        deserializer: __D,
    ) -> ::core::result::Result<[ColorType; 2usize], __D::Error> {
        if !deserializer.is_human_readable() {
            return ::serde::Deserialize::deserialize(deserializer);
        }
        let values = <::std::vec::Vec<::std::string::String> as ::serde::Deserialize>::deserialize(
            deserializer,
        )?;
        ::serde::Deserialize::deserialize(::serde::de::IntoDeserializer::into_deserializer(values))
    }
    fn __deserialize_swatch<'de, __D: ::serde::Deserializer<'de>>(
        deserializer: __D,
    ) -> ::core::result::Result<[ColorType; 33usize], __D::Error> {
        if !deserializer.is_human_readable() {
            return ::serde_with::As::<[::serde_with::Same; 33usize]>::deserialize(deserializer);
        }
        let values = <::std::vec::Vec<::std::string::String> as ::serde::Deserialize>::deserialize(
            deserializer,
        )?;
        ::serde_with::As::<[::serde_with::Same; 33usize]>::deserialize(
            ::serde::de::IntoDeserializer::into_deserializer(values),
        )
    }
}
