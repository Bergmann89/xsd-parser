#![doc = include_str!("../README.md")]

mod common;
mod query;
mod stream;
mod tree;

pub use self::common::{BuildError, Document, Node, NodeId};
pub use self::query::{QueryResult, QueryStream};
pub use self::stream::ProjectedBuilder;
pub use self::tree::DocumentBuilder;

#[cfg(feature = "quick-xml")]
pub use self::common::EventTarget;
