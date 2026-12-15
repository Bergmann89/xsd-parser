//! The loaded Schematron files of the [`Schemas`].

use std::collections::btree_map::{BTreeMap, Iter, IterMut};

use url::Url;

use super::sch::{
    Active, Assert, Diagnostic, Diagnostics, Extends, Let, Ns, Param, Pattern, Phase, Properties,
    Property, Report, Rule, Schema, Title, P,
};
use super::Schemas;

/// Contains information for a specific Schematron schema.
#[derive(Debug)]
pub struct SchematronInfo {
    /// Name of the Schematron schema or `None` if it was not loaded by name.
    pub name: Option<String>,

    /// Location the Schematron schema was load from.
    pub location: Option<Url>,

    /// The root element of the loaded file.
    pub root: SchematronRoot,

    /// Files this file includes or extends, mapping each `href` as written
    /// (with its fragment) to the ID of the loaded file.
    pub dependencies: BTreeMap<String, SchematronId>,
}

/// The root element of a loaded Schematron file.
///
/// A file is a whole `schema` or a fragment that another file includes, so
/// every element that can be the target of an `include` is a possible root.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum SchematronRoot {
    /// A `schema` element.
    Schema(Schema),

    /// A `pattern` element.
    Pattern(Pattern),

    /// A `rule` element.
    Rule(Rule),

    /// A `phase` element.
    Phase(Phase),

    /// A `diagnostics` element.
    Diagnostics(Diagnostics),

    /// A `diagnostic` element.
    Diagnostic(Diagnostic),

    /// A `properties` element.
    Properties(Properties),

    /// A `property` element.
    Property(Property),

    /// A `let` element.
    Let(Let),

    /// A `ns` element.
    Ns(Ns),

    /// A `title` element.
    Title(Title),

    /// A `p` element.
    P(P),

    /// A `param` element.
    Param(Param),

    /// An `active` element.
    Active(Active),

    /// An `assert` element.
    Assert(Assert),

    /// A `report` element.
    Report(Report),

    /// An `extends` element.
    Extends(Extends),
}

impl SchematronRoot {
    /// The `schema` of the file, or `None` if the file holds a fragment.
    #[must_use]
    pub fn as_schema(&self) -> Option<&Schema> {
        if let Self::Schema(schema) = self {
            Some(schema)
        } else {
            None
        }
    }
}

/// Represents an unique id for a loaded Schematron schema.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SchematronId(pub usize);

/// Map of [`SchematronId`] to [`SchematronInfo`]
pub type SchematronFiles = BTreeMap<SchematronId, SchematronInfo>;

impl Schemas {
    /// Returns an iterator over all Schematron schemas stored in this structure.
    pub fn schematrons(&self) -> Iter<'_, SchematronId, SchematronInfo> {
        self.schematrons.iter()
    }

    /// Returns a mutable iterator over all Schematron schemas stored in this structure.
    pub fn schematrons_mut(&mut self) -> IterMut<'_, SchematronId, SchematronInfo> {
        self.schematrons.iter_mut()
    }

    /// Returns a reference to a specific Schematron schema by using the id,
    /// or `None` if the Schematron schema is not known.
    #[must_use]
    pub fn get_schematron(&self, id: &SchematronId) -> Option<&SchematronInfo> {
        self.schematrons.get(id)
    }

    /// Returns a mutable reference to a specific Schematron schema by using the id,
    /// or `None` if the Schematron schema is not known.
    #[must_use]
    pub fn get_schematron_mut(&mut self, id: &SchematronId) -> Option<&mut SchematronInfo> {
        self.schematrons.get_mut(id)
    }
}
