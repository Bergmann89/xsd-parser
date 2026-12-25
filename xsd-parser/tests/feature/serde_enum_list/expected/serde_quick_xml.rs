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
