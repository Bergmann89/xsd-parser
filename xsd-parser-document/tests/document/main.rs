//! Integration tests of `xsd-parser-document`.

#[cfg(feature = "quick-xml")]
mod differential;
#[cfg(feature = "quick-xml")]
mod stream;
mod tree;
mod utils;
