//! What the builders of the [`tree`](crate::tree) and the [`stream`](crate::stream) module share:
//! the arena document with its nodes and the core that fills it, the build error and the input
//! events with their decoding.

mod arena;
mod document;
mod error;
mod node;

#[cfg(feature = "quick-xml")]
mod event;

pub use self::document::Document;
pub use self::error::BuildError;
pub use self::node::{Node, NodeId};

pub(crate) use self::arena::ArenaBuilder;

#[cfg(feature = "quick-xml")]
pub use self::event::EventTarget;
