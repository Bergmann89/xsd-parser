//! Integration tests of `xsd-parser-xpath`.

mod compile;
#[cfg(feature = "quick-xml")]
mod eval;
#[cfg(feature = "quick-xml")]
mod factur_x;
#[cfg(feature = "quick-xml")]
mod functions;
mod parse;
mod roxmltree;
mod tree;
mod utils;
mod value;
