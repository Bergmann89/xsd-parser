//! The input events of the builders.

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
        match event {
            Event::Start(start) => start_element(self, start),
            Event::Empty(start) => {
                start_element(self, start)?;

                self.end_element()
            }
            Event::End(_) => self.end_element(),
            Event::Text(text) => self.text(&text.xml10_content()),
            Event::CData(text) => self.text(&text.xml10_content()),
            Event::GeneralRef(reference) if reference.is_char_ref() => {
                let character = reference
                    .resolve_char_ref()?
                    .ok_or_else(|| BuildError::UnknownEntity(String::new()))?;

                self.text(&character.to_string())
            }
            Event::GeneralRef(reference) => {
                let name = reference.xml10_content();
                let text = resolve_predefined_entity(&name)
                    .ok_or_else(|| BuildError::UnknownEntity(name.to_string()))?;

                self.text(text)
            }
            Event::Decl(_) | Event::DocType(_) | Event::Comment(_) | Event::PI(_) | Event::Eof => {
                Ok(())
            }
        }
    }
}

/// Opens the element of `start` on `target`, with its attributes as written.
fn start_element<T>(target: &mut T, start: &BytesStart<'_>) -> Result<(), BuildError>
where
    T: EventTarget + ?Sized,
{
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

    target.start_element(start.name().as_ref(), &attributes)
}
