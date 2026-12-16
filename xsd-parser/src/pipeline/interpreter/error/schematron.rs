//! The errors of the Schematron resolution.

use thiserror::Error;

use crate::models::schema::SchematronId;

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

    /// Includes, `extends` or XSLT bodies are nested deeper than the limit.
    #[error("{at}: nested deeper than {limit}")]
    TooDeep {
        /// The deepest nesting that is resolved.
        limit: usize,

        /// The `href` or the function where the limit was exceeded.
        at: String,
    },

    /// The resolution of one file visits more contents than the limit, which many rules, `is-a`
    /// patterns or an `extends` that reaches the same rule on several paths get to.
    #[error("the file expands to more than {limit} contents")]
    TooManyContents {
        /// The most contents the resolution of one file visits.
        limit: usize,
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
