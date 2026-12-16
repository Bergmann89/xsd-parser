//! The result of the projection analysis.

mod analyse;
mod automaton;

use std::borrow::Borrow;

use crate::node::{NameRef, QName};
use crate::program::NameTest;

pub(super) use self::analyse::Globals;
pub use self::automaton::Hold;
pub(super) use self::automaton::{Automaton, NfaPath, ProjectionSet, ReportId, StateId};

/// The nodes an expression reaches, where they start and when they are complete.
///
/// Built by [`Program::projection`](crate::Program::projection).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Projection {
    /// The needed paths in the order the analysis met them, without duplicates.
    needs: Vec<Need>,
    /// When everything the needs reach is complete.
    anchor: Anchor,
    /// How precisely the needs are known.
    class: ProjectionClass,
    /// Whether the expression reads a document variable that is decided at the document end,
    /// which holds the anchor there even if the needs are complete earlier.
    document_end: bool,
}

impl Projection {
    /// When everything the expression reaches is complete.
    #[must_use]
    pub(crate) fn anchor(&self) -> Anchor {
        self.anchor
    }

    /// Makes the needs stay until `anchor` at least, for an expression that is not evaluated
    /// when its own reach is complete but later, together with others.
    #[must_use]
    pub(crate) fn hold_until(mut self, anchor: Anchor) -> Self {
        self.anchor = self.anchor.max(anchor);

        self
    }

    /// Whether the expression needs nothing of the document, so it does not touch the stream.
    #[must_use]
    pub(crate) fn needs_nothing(&self) -> bool {
        self.needs.is_empty()
    }

    /// How precisely the needs of the expression are known.
    #[must_use]
    pub(crate) fn class(&self) -> ProjectionClass {
        self.class
    }

    /// Creates a projection; the anchor is the deepest reach of the needs.
    pub(super) fn new(needs: Vec<Need>, class: ProjectionClass) -> Self {
        let mut projection = Self {
            needs,
            anchor: Anchor::Context,
            class,
            document_end: false,
        };

        projection.update_anchor();

        projection
    }

    /// Marks the expression as reading a document variable decided at the document end.
    #[must_use]
    pub(super) fn with_document_end(mut self, document_end: bool) -> Self {
        self.document_end |= document_end;
        self.update_anchor();

        self
    }

    /// Adds the needs of `other`, which keeps the anchor, class and variable reads of both.
    pub(super) fn merge(&mut self, other: Projection) {
        for need in other.needs {
            if !self.needs.contains(&need) {
                self.needs.push(need);
            }
        }

        self.class = self.class.max(other.class);
        self.document_end |= other.document_end;
        self.update_anchor();
    }

    /// Moves the context of the needs `levels` parents up: they were relative to a descendant.
    pub(super) fn shift(&mut self, levels: usize) {
        for need in &mut self.needs {
            if let Start::Context { up } = &mut need.start {
                *up = up.saturating_add(levels);
            }
        }

        self.update_anchor();
    }

    /// The needed paths.
    pub(super) fn needs(&self) -> &[Need] {
        &self.needs
    }

    /// The needs for an element that has no child element, the needs of a predicate without
    /// the test that says so. `None` if the needs are not all plain paths of named steps:
    /// then nothing is known about what the leaf makes superfluous.
    ///
    /// A need below the context cannot be met by a leaf and drops out; the string value of the
    /// context (or its attributes) is its own text; needs at an ancestor or the root stay.
    pub(super) fn leaf_only(self) -> Option<Projection> {
        if self.class != ProjectionClass::Bounded {
            return None;
        }

        let mut needs: Vec<Need> = Vec::new();
        for mut need in self.needs {
            if need.start == (Start::Context { up: 0 }) {
                match need.steps.as_slice() {
                    [] => need.content = need.content.min(Content::OwnText),
                    [NeedStep::Child(_), ..] | [NeedStep::Descendants, NeedStep::Child(_), ..] => {
                        continue
                    }
                    _ => return None,
                }
            }

            if !needs.contains(&need) {
                needs.push(need);
            }
        }

        Some(Projection::new(needs, ProjectionClass::Bounded).with_document_end(self.document_end))
    }

    /// The needs as short strings, see [`Need::render`].
    #[cfg(test)]
    pub(super) fn render(&self) -> Vec<String> {
        self.needs.iter().map(Need::render).collect()
    }

    fn update_anchor(&mut self) {
        let needs = self.needs.iter().map(|need| match need.start {
            Start::Root => Anchor::DocumentEnd,
            Start::Context { up: 0 } => Anchor::Context,
            Start::Context { up } => Anchor::Ancestor(up),
        });

        self.anchor = if self.document_end {
            Anchor::DocumentEnd
        } else {
            needs.max().unwrap_or(Anchor::Context)
        };
    }
}

/// When an expression can be evaluated, relative to its context element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Anchor {
    /// Everything the expression reaches lies in the subtree of the context element, so it can
    /// be evaluated when the context element closes.
    Context,
    /// The expression reaches up to this many levels above the context element (`../..`), so it
    /// can be evaluated when that ancestor closes.
    Ancestor(usize),
    /// The expression reaches from the document root (`/...`), so it can be evaluated when the
    /// document ends.
    DocumentEnd,
}

impl Anchor {
    /// The depth of the element whose close completes what the anchor reaches from an element at
    /// `depth`.
    pub(crate) fn depth(self, depth: usize) -> usize {
        match self {
            Self::Context => depth,
            Self::Ancestor(levels) => depth.saturating_sub(levels),
            Self::DocumentEnd => 0,
        }
    }
}

/// How precisely the needs of an expression are known, ordered from cheap to expensive.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProjectionClass {
    /// Every need is a path of named steps.
    #[default]
    Bounded,
    /// Some need is the whole subtree below a path, for example `string(.)` or `node()`.
    Subtree,
    /// Some need cannot be bounded at all, for example `following::x` or `root()`: the whole
    /// document is needed and the anchor is the end of the document.
    Document,
}

/// A path of nodes an expression reaches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Need {
    /// Where the path starts.
    pub(super) start: Start,
    /// The steps from the start.
    pub(super) steps: Vec<NeedStep>,
    /// What is needed of the elements the path reaches.
    pub(super) content: Content,
}

/// What a source keeps of a kept element besides the element and its attributes.
///
/// The variant order drives `max` and `min`: a later variant covers the earlier ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Content {
    /// Nothing more.
    Element,
    /// Its own text while it has no child element. When the first child element starts, the
    /// source deletes the text it kept and keeps no more. The evaluator keeps that child as a
    /// shell, so a context test can still see that the element has a child. The shell lives
    /// until the hold of the own-text paths ends, however long other rules hold the element:
    /// the guard adds no hold beyond its own, the other needs of the child still apply.
    OwnText,
    /// Its text and all its descendants.
    Subtree,
}

/// The start of a [`Need`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Start {
    /// The context element or, with `up > 0`, the ancestor `up` levels above it.
    Context {
        /// Number of parent steps.
        up: usize,
    },
    /// The document node.
    Root,
}

/// A step of a [`Need`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum NeedStep {
    /// The child elements matching the name test.
    Child(NameTest),
    /// Zero or more levels of elements.
    Descendants,
}

impl NeedStep {
    /// Whether `steps` lead exactly through `names`.
    pub(super) fn lead_through<TName>(steps: &[Self], names: &[TName]) -> bool
    where
        TName: Borrow<QName>,
    {
        match steps.split_first() {
            None => names.is_empty(),
            Some((Self::Child(test), rest)) => names.split_first().is_some_and(|(name, tail)| {
                test.matches_name(NameRef::from(name.borrow())) && Self::lead_through(rest, tail)
            }),
            Some((Self::Descendants, rest)) => (0..=names.len())
                .any(|skip| Self::lead_through(rest, names.get(skip..).unwrap_or_default())),
        }
    }
}

#[cfg(test)]
impl Need {
    /// The start (`.`, `..` joined by `/`, nothing for the root), the steps (`/name`, or `/` for a
    /// descendant step) and `" ="` for a needed string value, `" ~"` for a needed own text or `" "`
    /// for a needed existence.
    fn render(&self) -> String {
        let mut text = match self.start {
            Start::Context { up: 0 } => ".".to_owned(),
            Start::Context { up } => vec![".."; up].join("/"),
            Start::Root => String::new(),
        };

        render_steps(&mut text, &self.steps);
        if text.is_empty() {
            text.push('/');
        }

        text.push_str(match self.content {
            Content::Element => " ",
            Content::OwnText => " ~",
            Content::Subtree => " =",
        });

        text
    }
}

/// Appends `steps` to `path`: `/name` for a child step, `/` for a descendants step.
#[cfg(test)]
pub(super) fn render_steps(path: &mut String, steps: &[NeedStep]) {
    for step in steps {
        match step {
            NeedStep::Child(test) => {
                path.push('/');
                path.push_str(test.local.as_deref().unwrap_or("*"));
            }
            NeedStep::Descendants => path.push('/'),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use crate::test_support::{compile, DocumentFunction};
    use crate::{QName, StaticContext};

    use super::{Anchor, Projection, ProjectionClass};

    #[test]
    fn child_attribute_and_value_needs_are_bounded_at_the_context() -> Result<(), Box<dyn Error>> {
        let p = projection("ram:A/ram:B = 1 and @x and count(ram:C) > 0")?;

        assert_eq!(p.render(), ["./A/B =", ". ", "./C "]);
        assert_eq!(p.anchor(), Anchor::Context);
        assert_eq!(p.class(), ProjectionClass::Bounded);

        Ok(())
    }

    #[test]
    fn parent_steps_move_the_anchor_up() -> Result<(), Box<dyn Error>> {
        let p = projection("sum(../../ram:L/ram:T) = ram:S")?;

        assert_eq!(p.render(), ["../../L/T =", "./S ="]);
        assert_eq!(p.anchor(), Anchor::Ancestor(2));

        Ok(())
    }

    #[test]
    fn absolute_paths_anchor_at_the_document_end() -> Result<(), Box<dyn Error>> {
        let p = projection("@c = /rsm:I/ram:C and //ram:X")?;

        assert_eq!(p.render(), [". ", "/I/C =", "//X "]);
        assert_eq!(p.anchor(), Anchor::DocumentEnd);
        assert_eq!(p.class(), ProjectionClass::Bounded);

        Ok(())
    }

    #[test]
    fn context_atomization_is_a_value_need_of_the_context() -> Result<(), Box<dyn Error>> {
        assert_eq!(projection("substring(., 1, 2) = 'DE'")?.render(), [". ="]);

        Ok(())
    }

    #[test]
    fn a_simple_map_needs_what_its_operands_reach() -> Result<(), Box<dyn Error>> {
        for (map, path) in [
            ("ram:A ! ram:B = 1", "ram:A/ram:B = 1"),
            ("ram:A ! @x = 1", "ram:A/@x = 1"),
            ("ram:A ! ram:B ! ram:C = 1", "ram:A/ram:B/ram:C = 1"),
            ("count(ram:A ! ram:B)", "count(ram:A/ram:B)"),
            ("sum(ram:A ! ../ram:B)", "sum(ram:A/../ram:B)"),
            ("ram:A ! position() = 1", "ram:A/position() = 1"),
            ("ram:A ! (ram:B, ram:C) = 1", "ram:A/(ram:B, ram:C) = 1"),
            ("ram:A[ram:B ! @x = 1]", "ram:A[ram:B/@x = 1]"),
        ] {
            let (map, path) = (projection(map)?, projection(path)?);

            assert_eq!(map.render(), path.render(), "{map:?}");
            assert_eq!((map.class(), map.anchor()), (path.class(), path.anchor()));
        }

        assert_eq!(projection("ram:A ! ram:B = 1")?.render(), ["./A/B ="]);
        assert_eq!(projection("ram:A ! @x = 1")?.render(), ["./A "]);
        assert_eq!(
            projection("ram:A ! ../../ram:B = 1")?.anchor(),
            Anchor::Ancestor(1)
        );
        assert!(projection("(1, 2) ! (. + 1) = 3")?.needs_nothing());

        Ok(())
    }

    #[test]
    fn node_valued_lets_feed_the_test() -> Result<(), Box<dyn Error>> {
        let ctx = context().variable(QName::local("v"));
        let let_ = compile("@format", &ctx)?;
        let test = compile("string-length($v) = 0", &ctx)?;
        let p = test.projection_with(&[(QName::local("v"), let_)]);

        assert_eq!(p.render(), [". "]);
        assert_eq!(p.class(), ProjectionClass::Bounded);

        Ok(())
    }

    #[test]
    fn unnamed_steps_keep_the_subtree() -> Result<(), Box<dyn Error>> {
        for expr in [
            "count(*) = 2",
            "node()",
            "ram:A/*[2]",
            "string(ram:A/node())",
        ] {
            let p = projection(expr)?;
            assert_eq!(p.class(), ProjectionClass::Subtree, "{expr}");
        }
        assert_eq!(projection("ram:A/*[2]")?.render(), ["./A ="]);

        Ok(())
    }

    #[test]
    fn unbounded_axes_and_unknown_nodes_fall_back_to_the_document() -> Result<(), Box<dyn Error>> {
        let ctx = context().variable(QName::local("n"));
        for expr in [
            "following::ram:A",
            "preceding-sibling::ram:A",
            "root(.)",
            "$n/ram:A",
            "//ram:A/..",
        ] {
            let p = compile(expr, &ctx)?.projection();
            assert_eq!(
                (p.class(), p.anchor()),
                (ProjectionClass::Document, Anchor::DocumentEnd),
                "{expr}"
            );
            assert_eq!(p.render(), ["/ ="], "{expr}");
        }

        Ok(())
    }

    #[test]
    fn ancestor_existence_stays_bounded() -> Result<(), Box<dyn Error>> {
        let p = projection("not(ancestor::ram:S)")?;
        assert_eq!(
            (p.class(), p.anchor()),
            (ProjectionClass::Bounded, Anchor::Context)
        );
        assert_eq!(
            projection("ancestor::ram:S/ram:X")?.class(),
            ProjectionClass::Document
        );

        Ok(())
    }

    #[test]
    fn needs_nothing_and_host_calls_are_told_apart() -> Result<(), Box<dyn Error>> {
        let ctx = context().resolver(&DocumentFunction);
        let cases = [
            ("1 + 1 = 2", true, false),
            ("ram:A = 1", false, false),
            ("document('x')", true, true),
            ("ram:A[document('x')]", false, true),
        ];

        for (expr, nothing, host) in cases {
            let program = compile(expr, &ctx)?;
            assert_eq!(program.projection().needs_nothing(), nothing, "{expr}");
            assert_eq!(program.calls_host(), host, "{expr}");
        }

        Ok(())
    }

    #[test]
    fn host_results_are_foreign_but_their_predicates_count() -> Result<(), Box<dyn Error>> {
        let ctx = context()
            .variable(QName::local("v"))
            .resolver(&DocumentFunction);
        let let_ = compile(".", &ctx)?;
        let test = compile(
            "document('x')/codedb/cl[@id=4]/enumeration[@value=$v]",
            &ctx,
        )?;
        let p = test.projection_with(&[(QName::local("v"), let_)]);

        assert_eq!(p.render(), [". ="]);
        assert_eq!(p.class(), ProjectionClass::Bounded);

        Ok(())
    }

    fn projection(expr: &str) -> Result<Projection, Box<dyn Error>> {
        Ok(compile(expr, &context())?.projection())
    }

    fn context() -> StaticContext<'static> {
        StaticContext::new()
            .namespace("ram", "urn:ram")
            .namespace("rsm", "urn:rsm")
    }
}
