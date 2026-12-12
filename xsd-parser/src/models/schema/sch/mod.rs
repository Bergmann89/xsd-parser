//! Schematron schemas: the generated model and, with feature `validator`, their conversion into
//! validator rules.
//!
//! A Schematron file loaded with [`Parser::add_schematron_from_file`](crate::Parser::add_schematron_from_file) and its
//! siblings is a [`Schema`]. With the feature `validator`, `Schema::rule_set` turns the patterns,
//! rules and tests into a `RuleSet` of `xsd_parser_types::quick_xml::validator`, which a
//! `RuleStream` runs on the events of an XML document. A result names the pattern, the rule and
//! the test by their indices in the schema. Constructs the rule set cannot express fail with a
//! `SchematronError` that names their place.
//!
//! Rules that call `document()` need a host function for it: a `FileResolver` of
//! `xsd_parser_types::quick_xml::validator` loads the code lists from a base directory, is passed
//! as `functions` to `rule_set` and as the resolver to the stream.
//!
//! # Example
//!
//! ```
//! use quick_xml::events::Event;
//! use quick_xml::Reader;
//! use xsd_parser::Parser;
//! use xsd_parser_types::quick_xml::validator::{RuleResult, RuleStream};
//! use xsd_parser_types::xpath::{FunctionSignatures, QName};
//!
//! struct NoFunctions;
//!
//! impl FunctionSignatures for NoFunctions {
//!     fn has_function(&self, _name: &QName, _arity: usize) -> bool {
//!         false
//!     }
//! }
//!
//! let schemas = Parser::new().add_schematron_from_str(
//!     r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron">
//!         <pattern><rule context="line"><assert test="@price > 0"/></rule></pattern>
//!     </schema>"#,
//! )?.finish();
//! let (_, info) = schemas.schematrons().next().ok_or("no schema")?;
//! let schema = info.root.as_schema().ok_or("no schema")?;
//! let rules = schema.rule_set(&NoFunctions, false)?;
//!
//! let mut reader = Reader::from_str(r#"<doc><line price="1"/><line price="0"/></doc>"#);
//! let mut stream = RuleStream::new(&rules, None, Vec::<RuleResult>::new());
//! loop {
//!     match reader.read_event()? {
//!         Event::Eof => break,
//!         event => stream.event(&event)?,
//!     }
//! }
//!
//! let outcomes: Vec<_> = stream.finish()?.into_iter().map(|result| result.3).collect();
//! assert_eq!(outcomes, [Ok(true), Ok(false)]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod generated;

#[cfg(feature = "validator")]
mod rule_set;

pub use self::generated::*;

#[cfg(feature = "validator")]
pub use self::rule_set::{SchematronError, SchematronItem};
