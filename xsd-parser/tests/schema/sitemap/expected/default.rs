use xsd_parser_runtime::xml::Token;
pub type Urlset = UrlsetType;
#[derive(Debug)]
pub struct UrlsetType {
    pub url: Vec<TUrlType>,
}
#[derive(Debug)]
pub struct TUrlType {
    pub loc: Token,
    pub lastmod: Option<Token>,
    pub changefreq: Option<TChangeFreqType>,
    pub priority: Option<f64>,
}
#[derive(Debug)]
pub enum TChangeFreqType {
    Always,
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Yearly,
    Never,
}
