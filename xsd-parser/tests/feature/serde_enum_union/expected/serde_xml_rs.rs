use core::ops::{Deref, DerefMut};
use serde::{Deserialize, Serialize};
pub type Root = RootType;
#[derive(Debug, Deserialize, Serialize)]
pub struct RootType {
    #[serde(rename = "Kind")]
    pub kind: RootKindType,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RootKindType {
    #[serde(rename = "#text")]
    pub value: RootKindValue,
}
impl From<RootKindValue> for RootKindType {
    fn from(value: RootKindValue) -> Self {
        Self { value }
    }
}
impl From<RootKindType> for RootKindValue {
    fn from(value: RootKindType) -> Self {
        value.value
    }
}
impl Deref for RootKindType {
    type Target = RootKindValue;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}
impl DerefMut for RootKindType {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(from = "String", into = "String")]
pub enum RootKindValue {
    #[serde(rename = "String")]
    String(String),
    #[serde(rename = "a")]
    A,
}
impl From<String> for RootKindValue {
    fn from(value: String) -> Self {
        match value.as_str() {
            "a" => Self::A,
            _ => Self::String(value),
        }
    }
}
impl From<RootKindValue> for String {
    fn from(value: RootKindValue) -> Self {
        match value {
            RootKindValue::String(value) => value,
            RootKindValue::A => String::from("a"),
        }
    }
}
