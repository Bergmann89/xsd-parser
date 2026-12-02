//! What the builders share: the arena document with its nodes and the build error.

mod document;
mod error;
mod node;

pub use self::document::Document;
pub use self::error::BuildError;
pub use self::node::{Node, NodeId};

pub(crate) use self::document::{lookup_namespace, NodeData};
