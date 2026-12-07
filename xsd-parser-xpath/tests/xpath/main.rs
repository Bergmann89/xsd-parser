//! Integration tests of `xsd-parser-xpath`.

mod compile;
mod eval;
mod factur_x;
mod functions;
mod parse;
mod regex;
mod roxmltree;
mod utils;
mod value;

#[cfg(feature = "stream")]
mod query;

#[cfg(feature = "stream")]
mod stream;
