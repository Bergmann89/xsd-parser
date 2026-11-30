//! In-memory XML document used as the evaluation target.
//!
//! A [`Document`] is an arena of nodes in document order. It is built through the neutral
//! [`DocumentBuilder`] (start, text and end calls) or, with the `quick-xml` feature, from a
//! reader. A [`Node`] borrows its document, so navigation never leaves the document a node
//! belongs to.
//!
//! `Document::from_reader` reads the whole input into memory.

mod builder;
mod document;
mod name;
mod node;

pub use self::builder::{BuildError, DocumentBuilder};
pub use self::document::Document;
pub use self::name::{QName, FN_NAMESPACE, XML_NAMESPACE, XS_NAMESPACE};
pub use self::node::{Node, NodeId, NodeKind};

use self::document::{lookup_namespace, NodeData};
