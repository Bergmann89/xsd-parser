//! The builder of the full document tree.
//!
//! A [`DocumentBuilder`] takes start, text and end calls and builds the [`Document`] of the whole
//! input. With the `quick-xml` feature, `Document::from_reader` reads a whole
//! document into memory.

#[cfg(feature = "quick-xml")]
use std::io::BufRead;

#[cfg(feature = "quick-xml")]
use quick_xml::{events::Event, Reader};

use crate::common::{ArenaBuilder, BuildError, Document};

#[cfg(feature = "quick-xml")]
use crate::common::EventTarget;

/// Builds a [`Document`] from start, text and end calls.
///
/// The builder resolves namespace prefixes itself, so the caller passes raw (prefixed) names and
/// the `xmlns` attributes as they appear in the source.
///
/// Elements are opened with [`start_element`](Self::start_element) and closed in order with
/// [`end_element`](Self::end_element); there is exactly one root element and text outside of it
/// must be whitespace. Adjacent text is merged into one text node. Comments and processing
/// instructions are dropped. A namespace declaration applies to the element that carries it
/// and its descendants, an undeclared prefix is an error.
#[derive(Debug)]
pub struct DocumentBuilder {
    /// The arena filled so far.
    arena: ArenaBuilder,
}

impl DocumentBuilder {
    /// Creates a builder holding only the document node.
    #[must_use]
    pub fn new() -> Self {
        Self {
            arena: ArenaBuilder::new(),
        }
    }

    /// Opens an element. `attributes` may contain `xmlns` and `xmlns:p` declarations.
    ///
    /// # Errors
    ///
    /// Fails if a second root element is started, a prefix is not declared or the document
    /// becomes too large.
    pub fn start_element(
        &mut self,
        name: &str,
        attributes: &[(&str, &str)],
    ) -> Result<(), BuildError> {
        self.arena.start_element(name, attributes)
    }

    /// Adds text to the open element. Adjacent text is merged into one text node.
    ///
    /// # Errors
    ///
    /// Fails if there is no open element and the text is not whitespace only.
    pub fn text(&mut self, text: &str) -> Result<(), BuildError> {
        self.arena.text(text)
    }

    /// Closes the innermost open element.
    ///
    /// # Errors
    ///
    /// Fails if no element is open.
    pub fn end_element(&mut self) -> Result<(), BuildError> {
        self.arena.end_element()
    }

    /// Finishes the document.
    ///
    /// # Errors
    ///
    /// Fails if elements are still open or the document has no root element.
    pub fn finish(self) -> Result<Document, BuildError> {
        self.arena.finish()
    }
}

#[cfg(feature = "quick-xml")]
impl EventTarget for DocumentBuilder {
    fn start_element(&mut self, name: &str, attributes: &[(&str, &str)]) -> Result<(), BuildError> {
        Self::start_element(self, name, attributes)
    }

    fn text(&mut self, text: &str) -> Result<(), BuildError> {
        Self::text(self, text)
    }

    fn end_element(&mut self) -> Result<(), BuildError> {
        Self::end_element(self)
    }
}

impl Default for DocumentBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// Reads a document from an XML reader.
    ///
    /// Reads the whole input into memory. This is the reference path for tests and for small
    /// code lists loaded through `document()`; it is not the streaming path.
    ///
    /// Comments, processing instructions and the DTD are dropped, entity and character
    /// references are resolved.
    ///
    /// # Errors
    ///
    /// Returns a [`BuildError`] if the XML is malformed or uses an undeclared prefix or entity.
    #[cfg(feature = "quick-xml")]
    pub fn from_reader<TReader>(reader: TReader) -> Result<Self, BuildError>
    where
        TReader: BufRead,
    {
        let mut reader = Reader::from_reader(reader);
        let mut builder = DocumentBuilder::new();
        let mut buffer = Vec::new();
        loop {
            match reader.read_event_into(&mut buffer)? {
                Event::Eof => break,
                event => EventTarget::event(&mut builder, &event)?,
            }

            buffer.clear();
        }

        builder.finish()
    }
}
