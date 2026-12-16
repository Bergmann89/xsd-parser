#![allow(
    missing_docs,
    unused_mut,
    unused_variables,
    clippy::large_enum_variant,
    clippy::len_zero,
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    clippy::ptr_arg,
    clippy::redundant_else,
    clippy::redundant_field_names,
    clippy::semicolon_if_nothing_returned,
    clippy::single_match,
    clippy::too_many_lines,
    clippy::unnecessary_wraps,
    clippy::unused_self
)]

use std::{
    hash::{Hash, Hasher},
    str::from_utf8,
};

use quick_xml::{events::Event, Writer};
use unindent::unindent;

use xsd_parser_runtime::quick_xml::{Serializer, WithSerializer};

pub type Use = AttributeUseType;

include!("./xs_generated.rs");

impl Copy for FormChoiceType {}

impl Hash for FormChoiceType {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Self::Qualified => state.write_u8(0),
            Self::Unqualified => state.write_u8(1),
        }
    }
}

impl Copy for AttributeUseType {}

impl Hash for AttributeUseType {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Self::Prohibited => state.write_u8(0),
            Self::Optional => state.write_u8(1),
            Self::Required => state.write_u8(2),
        }
    }
}

impl Annotation {
    /// Extract the `xs:documentation` nodes from this `xs:annotation` node.
    ///
    /// This will extract each `xs:documentation` node from the `xs:annotation`,
    /// serialize the content of the `xs:documentation` node into a string and
    /// return it as vector.
    ///
    /// # Errors
    ///
    /// Will raise an error if the serialization of the `xs:documentation` node
    /// has failed.
    pub fn extract_documentation(&self) -> Result<Vec<String>, Error> {
        let mut docs = Vec::new();

        self.extract_documentation_into(&mut docs)?;

        Ok(docs)
    }

    /// Extract the `xs:documentation` nodes from this `xs:annotation` node and
    /// store it in the passed `docs` vector.
    ///
    /// # Errors
    ///
    /// Will raise an error if the serialization of the `xs:documentation` node
    /// has failed.
    pub fn extract_documentation_into(&self, docs: &mut Vec<String>) -> Result<(), Error> {
        for content in &self.content {
            let AnnotationContent::Documentation(doc) = content else {
                continue;
            };

            let mut level = 0usize;
            let mut buffer = Vec::new();
            let mut writer = Writer::new(&mut buffer);

            for event in doc
                .serializer(None, true)
                .into_iter()
                .flat_map(Serializer::into_iter)
            {
                let event = event?;
                let write = match &event {
                    Event::Start(_) | Event::Empty(_) => {
                        let write = level > 0;

                        level += 1;

                        write
                    }
                    Event::End(_) => {
                        level = level.saturating_sub(1);

                        level > 0
                    }
                    _ => level > 0,
                };

                if write {
                    writer.write_event(event)?;
                }
            }

            // Normalize line endings like an XML processor does (XML 1.0, 2.11),
            // otherwise `unindent` does not recognize `\r` lines as empty.
            let docu = from_utf8(&buffer)?
                .replace("\r\n", "\n")
                .replace('\r', "\n");
            let docu = unindent(&docu);
            let docu = docu.trim_end().trim_start_matches('\n');

            if !docu.is_empty() {
                docs.push(docu.to_owned());
            }
        }

        Ok(())
    }
}
