//! The builder of the full document tree.
//!
//! A [`DocumentBuilder`] takes start, text and end calls and builds the [`Document`](crate::Document)
//! of the whole input. With the `quick-xml` feature, `Document::from_reader` reads a whole
//! document into memory.

use xsd_parser_xpath::{NodeKind, QName};

use crate::common::{lookup_namespace, BuildError, Document, NodeData, NodeId};

#[cfg(feature = "quick-xml")]
use std::io::BufRead;

#[cfg(feature = "quick-xml")]
use quick_xml::{
    escape::resolve_predefined_entity,
    events::{BytesStart, Event},
    Error as XmlError, Reader, XmlVersion,
};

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
    /// The arena filled so far, in document order.
    nodes: Vec<NodeData>,
    /// The elements that are started but not yet ended, innermost last.
    open: Vec<NodeId>,
    /// Whether the root element has been started.
    root_seen: bool,
}

impl DocumentBuilder {
    /// Creates a builder holding only the document node.
    #[must_use]
    pub fn new() -> Self {
        let document = NodeData::new(NodeKind::Document, None, None, None);

        Self {
            nodes: vec![document],
            open: Vec::new(),
            root_seen: false,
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
        if self.open.is_empty() && self.root_seen {
            return Err(BuildError::MultipleRoots);
        }
        self.root_seen = true;

        let mut namespaces = Vec::new();
        let mut plain = Vec::new();
        for &(key, value) in attributes {
            if key == "xmlns" {
                namespaces.push((None, value.to_owned()));
            } else if let Some(prefix) = key.strip_prefix("xmlns:") {
                namespaces.push((Some(prefix.to_owned()), value.to_owned()));
            } else {
                plain.push((key, value));
            }
        }

        let (prefix, local) = split_name(name);
        let namespace = match prefix {
            Some(prefix) => Some(self.resolve(&namespaces, Some(prefix))?),
            None => self.lookup(&namespaces, None),
        };
        let mut attribute_nodes = Vec::new();
        for (key, value) in plain {
            let (prefix, local) = split_name(key);
            let namespace = prefix
                .map(|prefix| self.resolve(&namespaces, Some(prefix)))
                .transpose()?;
            let name = QName {
                namespace,
                local: local.to_owned(),
            };
            attribute_nodes.push((prefix, name, value));
        }

        let parent = self.open.last().copied().unwrap_or(NodeId(0));
        let name = QName {
            namespace,
            local: local.to_owned(),
        };
        let mut element = NodeData::new(NodeKind::Element, Some(name), prefix, Some(parent));
        element.namespaces = namespaces;
        let element = self.push(element)?;
        self.data_mut(parent).children.push(element);

        for (prefix, name, value) in attribute_nodes {
            let mut attribute =
                NodeData::new(NodeKind::Attribute, Some(name), prefix, Some(element));
            value.clone_into(&mut attribute.value);
            let attribute = self.push(attribute)?;
            self.data_mut(element).attributes.push(attribute);
        }
        self.open.push(element);

        Ok(())
    }

    /// Adds text to the open element. Adjacent text is merged into one text node.
    ///
    /// # Errors
    ///
    /// Fails if there is no open element and the text is not whitespace only.
    pub fn text(&mut self, text: &str) -> Result<(), BuildError> {
        let Some(&current) = self.open.last() else {
            return if text.trim_ascii().is_empty() {
                Ok(())
            } else {
                Err(BuildError::TextOutsideRoot)
            };
        };
        if text.is_empty() {
            return Ok(());
        }

        let last = self.data_mut(current).children.last().copied();
        match last {
            Some(last) if self.data_mut(last).kind == NodeKind::Text => {
                self.data_mut(last).value.push_str(text);
            }
            _ => {
                let mut node = NodeData::new(NodeKind::Text, None, None, Some(current));
                text.clone_into(&mut node.value);
                let node = self.push(node)?;
                self.data_mut(current).children.push(node);
            }
        }

        Ok(())
    }

    /// Closes the innermost open element.
    ///
    /// # Errors
    ///
    /// Fails if no element is open.
    pub fn end_element(&mut self) -> Result<(), BuildError> {
        let element = self.open.pop().ok_or(BuildError::UnexpectedEnd)?;
        let end = self.nodes.len();
        self.data_mut(element).end = end;

        Ok(())
    }

    /// Finishes the document.
    ///
    /// # Errors
    ///
    /// Fails if elements are still open or the document has no root element.
    pub fn finish(mut self) -> Result<Document, BuildError> {
        if !self.open.is_empty() {
            return Err(BuildError::UnclosedElements(self.open.len()));
        }
        if !self.root_seen {
            return Err(BuildError::MissingRoot);
        }
        let end = self.nodes.len();
        self.data_mut(NodeId(0)).end = end;

        Ok(Document { nodes: self.nodes })
    }

    /// Feeds one `quick-xml` event. Comments, processing instructions and the DTD are ignored.
    ///
    /// # Errors
    ///
    /// Fails like the matching builder call, on malformed attributes and on unknown entities.
    #[cfg(feature = "quick-xml")]
    pub fn event(&mut self, event: &Event<'_>) -> Result<(), BuildError> {
        match event {
            Event::Start(start) => self.start_event(start),
            Event::Empty(start) => {
                self.start_event(start)?;

                self.end_element()
            }
            Event::End(_) => self.end_element(),
            Event::Text(text) => self.text(&text.xml10_content()),
            Event::CData(text) => self.text(&text.xml10_content()),
            Event::GeneralRef(reference) => {
                if reference.is_char_ref() {
                    let character = reference
                        .resolve_char_ref()?
                        .ok_or_else(|| BuildError::UnknownEntity(String::new()))?;

                    self.text(character.encode_utf8(&mut [0; 4]))
                } else {
                    let name = reference.xml10_content();
                    let text = resolve_predefined_entity(&name)
                        .ok_or_else(|| BuildError::UnknownEntity(name.to_string()))?;

                    self.text(text)
                }
            }
            Event::Decl(_) | Event::DocType(_) | Event::Comment(_) | Event::PI(_) | Event::Eof => {
                Ok(())
            }
        }
    }

    #[cfg(feature = "quick-xml")]
    fn start_event(&mut self, start: &BytesStart<'_>) -> Result<(), BuildError> {
        let name = start.name().as_ref().to_owned();
        let mut attributes = Vec::new();
        for attribute in start.attributes() {
            let attribute = attribute.map_err(XmlError::from)?;
            let key = attribute.key.as_ref().to_owned();
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)?
                .into_owned();
            attributes.push((key, value));
        }
        let attributes: Vec<_> = attributes
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect();

        self.start_element(&name, &attributes)
    }

    fn push(&mut self, mut node: NodeData) -> Result<NodeId, BuildError> {
        let index = self.nodes.len();
        let id = NodeId(u32::try_from(index).map_err(|_| BuildError::TooManyNodes)?);
        node.end = index + 1;
        self.nodes.push(node);

        Ok(id)
    }

    fn data_mut(&mut self, id: NodeId) -> &mut NodeData {
        // Ids handed out by `push` always index into `nodes`.
        &mut self.nodes[id.index()]
    }

    /// Namespace bound to `prefix`: the declarations of the element being opened first, then the
    /// open elements. An empty URI undeclares the binding.
    fn lookup(
        &self,
        declared: &[(Option<String>, String)],
        prefix: Option<&str>,
    ) -> Option<String> {
        let found = declared
            .iter()
            .find(|(declared, _)| declared.as_deref() == prefix)
            .map(|(_, uri)| uri.as_str())
            .or_else(|| lookup_namespace(&self.nodes, self.open.last().copied(), prefix));

        found.filter(|uri| !uri.is_empty()).map(str::to_owned)
    }

    fn resolve(
        &self,
        declared: &[(Option<String>, String)],
        prefix: Option<&str>,
    ) -> Result<String, BuildError> {
        self.lookup(declared, prefix)
            .ok_or_else(|| BuildError::UnknownPrefix(prefix.unwrap_or_default().to_owned()))
    }
}

impl Default for DocumentBuilder {
    fn default() -> Self {
        Self::new()
    }
}

fn split_name(name: &str) -> (Option<&str>, &str) {
    match name.split_once(':') {
        Some((prefix, local)) => (Some(prefix), local),
        None => (None, name),
    }
}

#[cfg(feature = "quick-xml")]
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
    pub fn from_reader<R: BufRead>(reader: R) -> Result<Self, BuildError> {
        let mut reader = Reader::from_reader(reader);
        let mut builder = DocumentBuilder::new();
        let mut buffer = Vec::new();
        loop {
            match reader.read_event_into(&mut buffer)? {
                Event::Eof => break,
                event => builder.event(&event)?,
            }
            buffer.clear();
        }

        builder.finish()
    }
}
