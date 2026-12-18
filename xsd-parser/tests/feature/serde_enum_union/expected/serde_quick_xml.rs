use serde::{Deserialize, Serialize};
pub type Kind = KindType;
#[derive(Debug, Deserialize, Serialize)]
pub enum KindType {
    String(String),
    Kind1(Kind1Type),
}
#[derive(Debug, Deserialize, Serialize)]
pub enum Kind1Type {
    #[serde(rename = "a")]
    A,
}
