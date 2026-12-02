//! The input events of the builders and their decoding.

use quick_xml::{
    escape::resolve_predefined_entity,
    events::{BytesStart, Event},
    Error as XmlError, XmlVersion,
};

use super::BuildError;

/// A builder that consumes XML as start, text and end calls, and with them `quick-xml` events.
pub trait EventTarget {
    /// Opens an element. `attributes` include the `xmlns` declarations as written.
    ///
    /// # Errors
    ///
    /// Fails if a second root element is started, a prefix is not declared or the document
    /// becomes too large.
    fn start_element(&mut self, name: &str, attributes: &[(&str, &str)]) -> Result<(), BuildError>;

    /// Adds text to the open element.
    ///
    /// # Errors
    ///
    /// Fails if there is no open element and the text is not whitespace only.
    fn text(&mut self, text: &str) -> Result<(), BuildError>;

    /// Closes the innermost open element.
    ///
    /// # Errors
    ///
    /// Fails if no element is open.
    fn end_element(&mut self) -> Result<(), BuildError>;

    /// Feeds one `quick-xml` event: decodes it and makes the matching calls. Comments,
    /// processing instructions and the DTD are ignored.
    ///
    /// # Errors
    ///
    /// Fails like the matching call, on malformed attributes and on unknown entities.
    fn event(&mut self, event: &Event<'_>) -> Result<(), BuildError> {
        match decode(event)? {
            Decoded::Start {
                name,
                attributes,
                empty,
            } => {
                let attributes: Vec<_> = attributes
                    .iter()
                    .map(|(key, value)| (key.as_str(), value.as_str()))
                    .collect();
                self.start_element(&name, &attributes)?;

                if empty {
                    self.end_element()
                } else {
                    Ok(())
                }
            }
            Decoded::End => self.end_element(),
            Decoded::Text { text } => self.text(&text),
            Decoded::Ignore => Ok(()),
        }
    }
}

/// A `quick-xml` event reduced to what a document builder needs.
#[cfg(feature = "quick-xml")]
enum Decoded {
    /// An element start: the name as written with its prefix, the attributes as written with the
    /// `xmlns` declarations, and whether the tag is self-closing, which is a start followed by an
    /// end.
    Start {
        /// The element name as written.
        name: String,
        /// The attributes as written.
        attributes: Vec<(String, String)>,
        /// Whether the tag is self-closing.
        empty: bool,
    },
    /// An element end.
    End,
    /// Text, a CDATA section or a resolved reference.
    Text {
        /// The decoded text.
        text: String,
    },
    /// A comment, processing instruction, declaration, DTD or the end of the input.
    Ignore,
}

/// Decodes one `quick-xml` event.
///
/// # Errors
///
/// Fails on malformed attributes and on unknown entities.
#[cfg(feature = "quick-xml")]
fn decode(event: &Event<'_>) -> Result<Decoded, BuildError> {
    Ok(match event {
        Event::Start(start) => decode_start(start, false)?,
        Event::Empty(start) => decode_start(start, true)?,
        Event::End(_) => Decoded::End,
        Event::Text(text) => Decoded::Text {
            text: text.xml10_content().into_owned(),
        },
        Event::CData(text) => Decoded::Text {
            text: text.xml10_content().into_owned(),
        },
        Event::GeneralRef(reference) => {
            if reference.is_char_ref() {
                let character = reference
                    .resolve_char_ref()?
                    .ok_or_else(|| BuildError::UnknownEntity(String::new()))?;

                Decoded::Text {
                    text: character.to_string(),
                }
            } else {
                let name = reference.xml10_content();
                let text = resolve_predefined_entity(&name)
                    .ok_or_else(|| BuildError::UnknownEntity(name.to_string()))?;

                Decoded::Text {
                    text: text.to_owned(),
                }
            }
        }
        Event::Decl(_) | Event::DocType(_) | Event::Comment(_) | Event::PI(_) | Event::Eof => {
            Decoded::Ignore
        }
    })
}

#[cfg(feature = "quick-xml")]
fn decode_start(start: &BytesStart<'_>, empty: bool) -> Result<Decoded, BuildError> {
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

    Ok(Decoded::Start {
        name,
        attributes,
        empty,
    })
}
