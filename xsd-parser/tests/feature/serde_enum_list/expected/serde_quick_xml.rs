use serde::{Deserialize, Serialize};
pub type Palette = PaletteType;
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct PaletteType {
    #[serde(default, rename = "Color")]
    pub color: Vec<ColorType>,
}
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub enum ColorType {
    #[serde(rename = "RED")]
    Red,
    #[serde(rename = "BLUE")]
    Blue,
}
