//! The elements of a Schematron file an `include` or `extends` can point to, and the walk over
//! them.

use std::ptr::from_ref;

use crate::models::schema::SchematronRoot;

use super::{
    Active, Assert, Diagnostic, Diagnostics, DiagnosticsContent, Extends, Include, Let, Ns, Param,
    Pattern, PatternContent, Phase, PhaseContent, Properties, Property, Report, Rule, RuleContent,
    Schema, SchemaContent, Title, P,
};

macro_rules! targets {
    ($($variant:ident => $name:literal),* $(,)?) => {
        /// An element an `include` or `extends` can point to.
        #[derive(Clone, Copy)]
        pub(crate) enum Target<'a> {
            $($variant(&'a $variant)),*
        }

        impl<'a> Target<'a> {
            pub(crate) fn from_root(root: &'a SchematronRoot) -> Self {
                match root {
                    $(SchematronRoot::$variant(x) => Self::$variant(x)),*
                }
            }

            pub(crate) fn name(self) -> &'static str {
                match self {
                    $(Self::$variant(_) => $name),*
                }
            }

            pub(crate) fn addr(self) -> usize {
                match self {
                    $(Self::$variant(x) => from_ref(x).addr()),*
                }
            }
        }
    };
}

targets! {
    Schema => "schema", Pattern => "pattern", Rule => "rule", Phase => "phase",
    Diagnostics => "diagnostics", Diagnostic => "diagnostic", Properties => "properties",
    Property => "property", Let => "let", Ns => "ns", Title => "title", P => "p",
    Param => "param", Active => "active", Assert => "assert", Report => "report",
    Extends => "extends",
}

/// What [`Target::visit`] reports.
enum Item<'a> {
    /// An element an `include` can point to.
    Element(Target<'a>),

    /// An `include`.
    Include(&'a Include),
}

impl<'a> Target<'a> {
    /// The element with the id `id` in the tree below `root`, `root` included.
    pub(crate) fn find(root: &'a SchematronRoot, id: &str) -> Option<Self> {
        let mut found = None;

        Self::from_root(root).visit(&mut |item| {
            if let Item::Element(target) = item {
                if found.is_none() && target.id() == Some(id) {
                    found = Some(target);
                }
            }
        });

        found
    }

    /// Passes the `href` of every `include` and `extends` in the tree below `root`, `root`
    /// included, to `f`.
    pub(crate) fn hrefs<TCallback>(root: &'a SchematronRoot, mut f: TCallback)
    where
        TCallback: FnMut(&'a str),
    {
        Self::from_root(root).visit(&mut |item| match item {
            Item::Include(x) => f(x.href.as_str()),
            Item::Element(Self::Extends(x)) => {
                if let Some(href) = &x.href {
                    f(href);
                }
            }
            Item::Element(_) => (),
        });
    }

    fn id(self) -> Option<&'a str> {
        match self {
            Self::Schema(x) => x.id.as_deref(),
            Self::Pattern(x) => x.id.as_deref(),
            Self::Rule(x) => x.id.as_deref(),
            Self::P(x) => x.id.as_deref(),
            Self::Assert(x) => x.id.as_deref(),
            Self::Report(x) => x.id.as_deref(),
            Self::Phase(x) => Some(&x.id),
            Self::Diagnostic(x) => Some(&x.id),
            Self::Property(x) => Some(&x.id),
            Self::Diagnostics(_)
            | Self::Properties(_)
            | Self::Let(_)
            | Self::Ns(_)
            | Self::Title(_)
            | Self::Param(_)
            | Self::Active(_)
            | Self::Extends(_) => None,
        }
    }

    /// Reports `self`, then everything below it in document order.
    fn visit<TCallback>(self, f: &mut TCallback)
    where
        TCallback: FnMut(Item<'a>),
    {
        f(Item::Element(self));

        match self {
            Self::Schema(x) => {
                for content in &x.content {
                    match content {
                        SchemaContent::Include(x) => f(Item::Include(x)),
                        SchemaContent::Title(x) => Self::Title(x).visit(f),
                        SchemaContent::Ns(x) => Self::Ns(x).visit(f),
                        SchemaContent::P(x) => Self::P(x).visit(f),
                        SchemaContent::Let(x) => Self::Let(x).visit(f),
                        SchemaContent::Phase(x) => Self::Phase(x).visit(f),
                        SchemaContent::Pattern(x) => Self::Pattern(x).visit(f),
                        SchemaContent::Diagnostics(x) => Self::Diagnostics(x).visit(f),
                        SchemaContent::Properties(x) => Self::Properties(x).visit(f),
                        SchemaContent::Any0(_) => (),
                    }
                }
            }
            Self::Phase(x) => {
                for content in &x.content {
                    match content {
                        PhaseContent::Include(x) => f(Item::Include(x)),
                        PhaseContent::P(x) => Self::P(x).visit(f),
                        PhaseContent::Let(x) => Self::Let(x).visit(f),
                        PhaseContent::Active(x) => Self::Active(x).visit(f),
                        PhaseContent::Any0(_) => (),
                    }
                }
            }
            Self::Pattern(x) => {
                for content in &x.content {
                    match content {
                        PatternContent::Include(x) => f(Item::Include(x)),
                        PatternContent::Title(x) => Self::Title(x).visit(f),
                        PatternContent::P(x) => Self::P(x).visit(f),
                        PatternContent::Param(x) => Self::Param(x).visit(f),
                        PatternContent::Let(x) => Self::Let(x).visit(f),
                        PatternContent::Rule(x) => Self::Rule(x).visit(f),
                        PatternContent::Any0(_) => (),
                    }
                }
            }
            Self::Rule(x) => {
                for content in &x.content {
                    match content {
                        RuleContent::Include(x) => f(Item::Include(x)),
                        RuleContent::Let(x) => Self::Let(x).visit(f),
                        RuleContent::Assert(x) => Self::Assert(x).visit(f),
                        RuleContent::Report(x) => Self::Report(x).visit(f),
                        RuleContent::Extends(x) => Self::Extends(x).visit(f),
                        RuleContent::Any0(_) => (),
                    }
                }
            }
            Self::Diagnostics(x) => {
                for content in &x.content {
                    match content {
                        DiagnosticsContent::Include(x) => f(Item::Include(x)),
                        DiagnosticsContent::Diagnostic(x) => Self::Diagnostic(x).visit(f),
                        DiagnosticsContent::Any0(_) => (),
                    }
                }
            }
            Self::Properties(x) => {
                for property in &x.property {
                    Self::Property(property).visit(f);
                }
            }

            Self::Diagnostic(_)
            | Self::Property(_)
            | Self::Let(_)
            | Self::Ns(_)
            | Self::Title(_)
            | Self::P(_)
            | Self::Param(_)
            | Self::Active(_)
            | Self::Assert(_)
            | Self::Report(_)
            | Self::Extends(_) => (),
        }
    }
}
