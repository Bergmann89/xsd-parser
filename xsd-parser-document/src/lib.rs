//! XML documents for the `XPath` evaluator of `xsd-parser`.
//!
//! A [`Document`] is an arena of nodes in document order whose [`Node`]s implement the node
//! trait [`XNode`](xsd_parser_xpath::XNode) of `xsd-parser-xpath`, so compiled programs run on it
//! directly. Documents are built with the neutral [`DocumentBuilder`] (start, text and end calls)
//! or, with the `quick-xml` feature (default), from a reader with `Document::from_reader`.
//!
//! # Streaming
//!
//! A [`ProjectedBuilder`] builds a tree of only the nodes a set of rules needs from an event
//! stream and drops them again when nothing needs them anymore, see the [`ProjectedBuilder`]
//! docs. Both builders take their input through `EventTarget` (feature `quick-xml`).
//!
//! # Example
//!
//! ```
//! use xsd_parser_document::DocumentBuilder;
//! use xsd_parser_xpath::{DynamicContext, Expr, Program, StaticContext};
//!
//! let mut builder = DocumentBuilder::new();
//! builder.start_element("invoice", &[("total", "10.50")])?;
//! builder.end_element()?;
//! let doc = builder.finish()?;
//!
//! let expr = Expr::parse("xs:decimal(/invoice/@total) > 10")?;
//! let program = Program::compile(&expr, &StaticContext::new())?;
//! let result = program.evaluate(&DynamicContext::new(doc.root_node()))?;
//! assert!(result.effective_boolean_value()?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod common;
mod stream;
mod tree;

pub use self::common::{BuildError, Document, Node, NodeId};
pub use self::stream::{PinScope, ProjectedBuilder};
pub use self::tree::DocumentBuilder;

#[cfg(feature = "quick-xml")]
pub use self::common::EventTarget;
