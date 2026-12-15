//! Schematron schemas: the generated model.
//!
//! A Schematron file loaded with
//! [`Parser::add_schematron_from_file`](crate::Parser::add_schematron_from_file) and its siblings
//! is a [`Schema`]. The [`Interpreter`](crate::Interpreter) resolves it into
//! [`SchematronMeta`](crate::models::meta::SchematronMeta).

mod generated;
mod target;

pub use self::generated::*;
pub(crate) use self::target::Target;
