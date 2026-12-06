//! Integration tests of `xsd-parser-document`.

mod tree;
mod utils;

#[cfg(feature = "quick-xml")]
mod differential;

#[cfg(feature = "quick-xml")]
mod query;

#[cfg(feature = "quick-xml")]
mod stream;
