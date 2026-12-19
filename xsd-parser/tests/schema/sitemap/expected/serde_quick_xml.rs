use serde::{Deserialize, Serialize};
use xsd_parser_runtime::xml::Token;
pub type Urlset = UrlsetType;
#[derive(Debug, Deserialize, Serialize)]
pub struct UrlsetType {
    #[serde(default, rename = "url")]
    pub url: Vec<TUrlType>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct TUrlType {
    #[serde(rename = "loc")]
    pub loc: Token,
    #[serde(default, rename = "lastmod")]
    pub lastmod: Option<Token>,
    #[serde(default, rename = "changefreq")]
    pub changefreq: Option<TChangeFreqType>,
    #[serde(default, rename = "priority")]
    pub priority: Option<f64>,
}
#[derive(Debug, Deserialize, Serialize)]
pub enum TChangeFreqType {
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "hourly")]
    Hourly,
    #[serde(rename = "daily")]
    Daily,
    #[serde(rename = "weekly")]
    Weekly,
    #[serde(rename = "monthly")]
    Monthly,
    #[serde(rename = "yearly")]
    Yearly,
    #[serde(rename = "never")]
    Never,
}
