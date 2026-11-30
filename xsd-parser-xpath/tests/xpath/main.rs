//! Integration tests of `xsd-parser-xpath`.

mod compile;
#[cfg(feature = "quick-xml")]
mod eval;
mod parse;
mod tree;
mod utils;
mod value;
