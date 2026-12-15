use thiserror::Error;

use xsd_parser_types::misc::{Namespace, NamespacePrefix, RawByteStr};

use crate::models::{
    schema::{
        xs::{AttributeType, Facet},
        SchematronId,
    },
    TypeIdent,
};

/// error raised by the [`Interpreter`](super::Interpreter).
#[derive(Debug, Error)]
pub enum Error {
    /// Type has already been defined.
    ///
    /// Is raised if a new type with an already existing identifier is added
    /// to the [`MetaTypes`](crate::models::meta::MetaTypes) structure.
    #[error("Type has already been defined: {0}!")]
    TypeAlreadyDefined(TypeIdent),

    /// Ambiguous type definition
    ///
    /// Is raised by the interpreter if it tries to resolve a certain type
    /// identifier during interpretation of the schema, but multiple matching
    /// types were found.
    #[error("Ambiguous type: {0}!")]
    AmbiguousType(TypeIdent),

    /// Expected simple type.
    ///
    /// Expected the specified type to be simple because it is referenced
    /// in a context that requires a simple type.
    #[error("Expected simple type: {0}!")]
    ExpectedSimpleType(TypeIdent),

    /// Expected complex type.
    ///
    /// Expected the specified type to be complex because it is referenced
    /// in a context that requires a complex type.
    #[error("Expected complex type: {0}!")]
    ExpectedComplexType(TypeIdent),

    /// Expected dynamic element.
    ///
    /// Expected the specified element to be dynamic because it is referenced
    /// as substitution group or within a dynamic type.
    #[error("Expected dynamic element: {0}!")]
    ExpectedDynamicElement(TypeIdent),

    /// Unknown type.
    ///
    /// Is raised if a type identifier could not been resolved to the actual
    /// type information.
    #[error("Unknown type: {0}!")]
    UnknownType(TypeIdent),

    /// Unknown namespace.
    ///
    /// Is raised if the namespace URI could not be resolved.
    #[error("Unknown namespace: {0}!")]
    UnknownNamespace(Namespace),

    /// Unknown namespace prefix.
    ///
    /// Is raised if the namespace prefix could not be resolved.
    #[error("Unknown namespace prefix: {0}!")]
    UnknownNamespacePrefix(NamespacePrefix),

    /// Anonymous namespace is undefined.
    ///
    /// Before resolving any type that is defined in the anonymous namespace
    /// you have to add it to the [`Schemas`](crate::models::schema::Schemas)
    /// by either adding a schema file that uses it (see
    /// [`add_schema_from_str`](crate::pipeline::parser::Parser::add_schema_from_str)
    /// or related add_schema_xxx methods) or by defining is manually (see
    /// [`with_anonymous_namespace`](crate::pipeline::parser::Parser::with_anonymous_namespace)).
    #[error("Anonymous namespace is undefined!")]
    AnonymousNamespaceIsUndefined,

    /// Invalid local name.
    ///
    /// Is raised if conversion from a raw local name to a string has failed.
    #[error("Invalid local name `{0}`!")]
    InvalidLocalName(RawByteStr),

    /// Group is missing the `ref` attribute
    ///
    /// Is raised if a group reference in the XML schema is missing the `ref` attribute.
    #[error("Group is missing the `ref` attribute!")]
    GroupMissingRef,

    /// Attribute group is missing the `ref` attribute
    ///
    /// Is raised if a attribute group reference in the XML schema is missing the `ref` attribute.
    #[error("Attribute group is missing the `ref` attribute!")]
    AttributeGroupMissingRef,

    /// Invalid attribute reference.
    ///
    /// The attribute specified in the schema is missing some information.
    #[error("Invalid attribute reference: {0:#?}!")]
    InvalidAttributeReference(Box<AttributeType>),

    /// Invalid facet.
    ///
    /// Is raised if the content of a facet could not be interpreted correctly.
    #[error("Invalid facet: {0:?}")]
    InvalidFacet(Facet),

    /// Unable to create type information.
    ///
    /// Is raised if the interpreter was not able to generate a `Type` from the
    /// provided schema information for the specified type.
    #[error("Unable to create type information for type: {0}!")]
    NoType(TypeIdent),

    /// The interpreter expected a group type (like `xs:all`, `xs:choice` or `xs:sequence`).
    #[error("Expected group type!")]
    ExpectedGroupType,

    /// Circular dependency.
    ///
    /// Is raised if the interpreter detects a circular strong dependency between
    /// types during type generation.
    #[error("Circular dependency detected for type: {0}!")]
    CircularDependency(TypeIdent),

    /// A Schematron file could not be resolved.
    ///
    /// Is raised if includes, `extends` or the references inside a Schematron
    /// file cannot be resolved, or if the file uses a construct that is not supported.
    #[error("{0}")]
    Schematron(Box<SchematronResolveError>),
}

/// Error raised while a Schematron file is resolved.
#[derive(Debug, Error)]
#[non_exhaustive]
#[error("Schematron {file}: {kind}")]
pub struct SchematronResolveError {
    /// Id of the file that could not be resolved.
    pub schematron: SchematronId,

    /// Location or name of the file, `<str>` if it has neither.
    pub file: String,

    /// What went wrong.
    pub kind: ResolveErrorKind,
}

/// The reason a Schematron file could not be resolved.
#[derive(Debug, Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResolveErrorKind {
    /// The `queryBinding` is not supported.
    #[error("unsupported query binding {binding:?}")]
    UnsupportedQueryBinding {
        /// The binding as written.
        binding: String,
    },

    /// An `include` or `extends` target was not loaded.
    #[error("missing dependency {href:?}")]
    MissingDependency {
        /// The `href` as written.
        href: String,
    },

    /// An included element does not fit the place of the `include`.
    #[error("include {href:?} at a {site} site cannot take a {target}")]
    MisplacedInclude {
        /// The `href` as written.
        href: String,

        /// The element that holds the `include`.
        site: &'static str,

        /// The element the `href` points to.
        target: &'static str,
    },

    /// A fragment identifier names no element.
    #[error("{href:?} names no element with the id {id:?}")]
    UnknownFragment {
        /// The `href` as written.
        href: String,

        /// The identifier after the `#`.
        id: String,
    },

    /// Includes lead back to an element that is being resolved.
    #[error("include cycle: {}", chain.join(" -> "))]
    IncludeCycle {
        /// The `href`s followed, the closing one last.
        chain: Vec<String>,
    },

    /// `extends` names no abstract rule.
    #[error("unknown abstract rule {id:?}")]
    UnknownAbstractRule {
        /// The id of the rule.
        id: String,
    },

    /// `extends href` does not point to a rule.
    #[error("extends {href:?} does not point to a rule")]
    ExtendsNonRule {
        /// The `href` as written.
        href: String,
    },

    /// `extends` or includes lead back to a rule that is being expanded.
    #[error("extends cycle: {}", chain.join(" -> "))]
    ExtendsCycle {
        /// The references followed, the closing one last.
        chain: Vec<String>,
    },

    /// `is-a` names no abstract pattern.
    #[error("unknown abstract pattern {id:?}")]
    UnknownAbstractPattern {
        /// The id of the pattern.
        id: String,
    },

    /// Two elements of one kind share an id.
    #[error("duplicate id {id:?}")]
    DuplicateId {
        /// The id.
        id: String,
    },

    /// A phase is named that does not exist.
    #[error("unknown phase {id:?}")]
    UnknownPhase {
        /// The id of the phase.
        id: String,
    },

    /// `active` names no pattern.
    #[error("phase {phase:?} activates the unknown pattern {pattern:?}")]
    UnknownActivePattern {
        /// The id of the phase.
        phase: String,

        /// The id of the pattern.
        pattern: String,
    },

    /// A test references a diagnostic that does not exist.
    #[error("unknown diagnostic {id:?}")]
    UnknownDiagnostic {
        /// The id of the diagnostic.
        id: String,
    },

    /// A test references a property that does not exist.
    #[error("unknown property {id:?}")]
    UnknownProperty {
        /// The id of the property.
        id: String,
    },

    /// A construct is not supported.
    #[error("unsupported {construct} at {at}")]
    Unsupported {
        /// The construct.
        construct: String,

        /// Where it was found.
        at: String,
    },
}

impl ResolveErrorKind {
    /// Creates a [`Unsupported`](Self::Unsupported) error for `construct` found at `at`.
    pub(crate) fn unsupported<TConstruct, TAt>(construct: TConstruct, at: TAt) -> Self
    where
        TConstruct: Into<String>,
        TAt: Into<String>,
    {
        Self::Unsupported {
            construct: construct.into(),
            at: at.into(),
        }
    }
}
