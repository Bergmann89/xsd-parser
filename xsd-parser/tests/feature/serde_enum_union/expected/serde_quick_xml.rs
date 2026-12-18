use serde::{Deserialize, Serialize};
pub type Root = RootType;
#[derive(Debug, Deserialize, Serialize)]
pub struct RootType {
    #[serde(rename = "Kind")]
    pub kind: RootKindType,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(from = "String", into = "String")]
pub enum RootKindType {
    String(String),
    #[serde(rename = "a")]
    A,
}
impl From<String> for RootKindType {
    fn from(value: String) -> Self {
        match value.as_str() {
            "a" => Self::A,
            _ => Self::String(value),
        }
    }
}
impl From<RootKindType> for String {
    fn from(value: RootKindType) -> Self {
        match value {
            RootKindType::String(value) => value,
            RootKindType::A => String::from("a"),
        }
    }
}
