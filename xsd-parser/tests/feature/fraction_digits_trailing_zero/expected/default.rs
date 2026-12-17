use core::ops::Deref;
use xsd_parser_runtime::facets::{fraction_digits, ValidateError};
pub type Price = PriceType;
#[derive(Debug)]
pub struct PriceType(pub f64);
impl PriceType {
    pub fn new(inner: f64) -> Result<Self, ValidateError> {
        Ok(Self(inner))
    }
    #[must_use]
    pub fn into_inner(self) -> f64 {
        self.0
    }
    pub fn validate_str(s: &str) -> Result<(), ValidateError> {
        fraction_digits(s, 1usize)?;
        Ok(())
    }
}
impl From<PriceType> for f64 {
    fn from(value: PriceType) -> f64 {
        value.0
    }
}
impl TryFrom<f64> for PriceType {
    type Error = ValidateError;
    fn try_from(value: f64) -> Result<Self, ValidateError> {
        Self::new(value)
    }
}
impl Deref for PriceType {
    type Target = f64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
