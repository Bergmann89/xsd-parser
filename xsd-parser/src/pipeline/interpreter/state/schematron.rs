//! Resolves the Schematron files of the [`Schemas`] into [`SchematronMeta`].
//!
//! A walk over the `schema` collects namespaces, lets, functions, phases, patterns, diagnostics
//! and properties and resolves every `include` on a stack of frames. The emit step expands the
//! rules (rule-site includes and `extends`) on the same stack, substitutes the `is-a` parameters
//! and builds the plain data.

mod function;

use std::cell::Cell;
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::ptr::from_ref;

use xsd_parser_runtime::xml::{AnyElement, Text};

use crate::models::{
    meta::{
        DiagnosticMeta, FunctionMeta, LetMeta, MessagePart, PatternMeta, PhaseMeta, PropertyMeta,
        RuleMeta, SchematronMeta, TestKind, TestMeta,
    },
    schema::{
        sch::{
            Assert, AssertContent, Diagnostic, DiagnosticContent, Diagnostics, DiagnosticsContent,
            Dir, DirContent, Extends, Let, Ns, Param, Pattern, PatternAbstractType, PatternContent,
            Phase, PhaseContent, Property, PropertyContent, Report, ReportContent, Rule,
            RuleContent, Schema, SchemaContent, Span, SpanContent, Target,
        },
        Schemas, SchematronId, SchematronInfo,
    },
};

use super::super::{Error, ResolveErrorKind as Kind, SchematronResolveError};
use super::State;

macro_rules! message {
    ($text:expr, $content:expr, $enum:ident $(, $name:ident)?) => {{
        let mut message = Message::default();
        message.text($text.as_ref());
        for content in $content {
            match content {
                $enum::Any0(x) => message.text(x.text_after.as_ref()),
                $enum::ValueOf(x) => {
                    message.0.push(MessagePart::ValueOf { select: x.value.select.clone() });
                    message.text(x.text_after.as_ref());
                }
                $($enum::$name(x) => {
                    message.0.push(MessagePart::Name { path: x.value.path.clone() });
                    message.text(x.text_after.as_ref());
                })?
                $enum::Emph(x) => {
                    message.text(x.value.text.as_ref());
                    message.text(x.text_after.as_ref());
                }
                $enum::Dir(x) => {
                    message.dir(&x.value);
                    message.text(x.text_after.as_ref());
                }
                $enum::Span(x) => {
                    message.span(&x.value);
                    message.text(x.text_after.as_ref());
                }
            }
        }

        message.0
    }};
}

macro_rules! test_meta {
    ($kind:expr, $test:expr, $content:ident) => {
        TestMeta {
            kind: $kind,
            test: $test.test.clone(),
            id: $test.id.clone(),
            flag: $test.flag.clone(),
            role: $test.role.clone(),
            see: $test.see.clone(),
            icon: $test.icon.clone(),
            fpi: $test.fpi.clone(),
            message: message!($test.text_before, &$test.content, $content, Name),
            diagnostics: $test.diagnostics.iter().flat_map(|x| x.0.clone()).collect(),
            properties: $test.properties.iter().flat_map(|x| x.0.clone()).collect(),
        }
    };
}

impl<'a> State<'a> {
    /// Resolves every loaded Schematron file that is a `schema` into its meta model and stores
    /// it under the id of the file. Files that only serve as include targets are skipped, they
    /// are resolved where they are included.
    pub(super) fn interpret_schematrons(&mut self) -> Result<(), Error> {
        let schemas: &'a Schemas = self.schemas;

        for (id, info) in schemas.schematrons() {
            let Some(schema) = info.root.as_schema() else {
                continue;
            };

            let meta = Resolver::new(schemas, *id)
                .resolve(info, schema)
                .map_err(|kind| {
                    let file = info
                        .location
                        .as_ref()
                        .map(ToString::to_string)
                        .or_else(|| info.name.clone())
                        .unwrap_or_else(|| "<str>".into());

                    Error::Schematron(Box::new(SchematronResolveError {
                        schematron: *id,
                        file,
                        kind,
                    }))
                })?;

            self.types.schematrons.insert(*id, meta);
        }

        Ok(())
    }
}

/// Resolves one Schematron file with everything it includes.
struct Resolver<'a> {
    /// All loaded files, where includes are looked up.
    schemas: &'a Schemas,
    /// The file being resolved.
    entry: SchematronId,
    /// The abstract rules by id, with the file they are written in, for `extends`.
    abstract_rules: BTreeMap<&'a str, (SchematronId, &'a Rule)>,
    /// The contents visited so far while the whole file resolves, counted against
    /// [`MAX_CONTENTS`].
    visited: Cell<usize>,
}

impl<'a> Resolver<'a> {
    /// Creates a resolver for the file `entry`.
    fn new(schemas: &'a Schemas, entry: SchematronId) -> Self {
        Self {
            schemas,
            entry,
            abstract_rules: BTreeMap::new(),
            visited: Cell::new(0),
        }
    }

    /// Counts `count` more visited contents, an error once the file visited more than
    /// [`MAX_CONTENTS`] in all.
    fn visit(&self, count: usize) -> Result<(), Kind> {
        let visited = self.visited.get().saturating_add(count);
        self.visited.set(visited);
        if visited > MAX_CONTENTS {
            return Err(Kind::TooManyContents {
                limit: MAX_CONTENTS,
            });
        }

        Ok(())
    }

    /// Resolves the `schema` of the file into its meta model: walks it, emits the patterns with
    /// their rules expanded, and checks that every id a phase, test or `is-a` pattern names
    /// exists. A construct that is not supported is an error, never ignored.
    fn resolve(
        mut self,
        info: &SchematronInfo,
        schema: &'a Schema,
    ) -> Result<SchematronMeta, Kind> {
        let query_binding = match schema.query_binding.as_deref() {
            None | Some("") => None,
            Some(binding @ ("xslt" | "xslt2" | "xslt3")) => Some(binding),
            Some(binding) => {
                return Err(Kind::UnsupportedQueryBinding {
                    binding: binding.to_owned(),
                })
            }
        };

        let mut index = Index::default();
        let mut frames = vec![Frame {
            file: self.entry,
            node: from_ref(schema).addr(),
            href: None,
        }];

        self.walk_schema(schema, &mut frames, &mut index)?;
        let functions = index
            .functions
            .iter()
            .filter_map(|x| FunctionMeta::read(x, query_binding, &index.namespaces).transpose())
            .collect::<Result<Vec<_>, _>>()?;

        self.abstract_rules = unique(
            index
                .abstract_rules
                .iter()
                .map(|x| (x.rule.id.as_deref(), (self.top(&x.frames), x.rule))),
        )?;

        let abstract_patterns = unique(
            index
                .abstract_patterns
                .iter()
                .map(|x| (x.pattern.id.as_deref(), x)),
        )?;

        let mut patterns = Vec::new();
        for (position, item) in index.patterns.iter().enumerate() {
            patterns.push(self.emit_pattern(item, position, &abstract_patterns)?);
        }

        for item in index.abstract_patterns.iter().flat_map(|x| &x.rules) {
            self.expand_discarded(item)?;
        }

        for item in &index.abstract_rules {
            self.expand_discarded(item)?;
        }

        let diagnostics: Vec<_> = index
            .diagnostics
            .iter()
            .map(|x| DiagnosticMeta::read(x))
            .collect();
        let properties: Vec<_> = index
            .properties
            .iter()
            .map(|x| PropertyMeta::read(x))
            .collect();
        let diagnostic_ids = unique(diagnostics.iter().map(|x| (Some(x.id.as_str()), x)))?;
        let property_ids = unique(properties.iter().map(|x| (Some(x.id.as_str()), x)))?;
        check_test_refs(&patterns, &diagnostic_ids, &property_ids)?;

        let pattern_ids = unique(patterns.iter().map(|x| (x.id.as_deref(), x)))?;
        unique(index.phases.iter().map(|x| (Some(x.id.as_str()), ())))?;
        for phase in &index.phases {
            if let Some(pattern) = phase
                .active
                .iter()
                .find(|x| !pattern_ids.contains_key(x.as_str()))
            {
                return Err(Kind::UnknownActivePattern {
                    phase: phase.id.clone(),
                    pattern: pattern.clone(),
                });
            }
        }

        if let Some(id) = schema.default_phase.as_deref() {
            if id != "#ALL" && !index.phases.iter().any(|x| x.id == id) {
                return Err(Kind::UnknownPhase { id: id.to_owned() });
            }
        }

        let lets = index
            .lets
            .iter()
            .map(|x| LetMeta::read(x, "schema"))
            .collect::<Result<_, _>>()?;

        Ok(SchematronMeta {
            name: info.name.clone(),
            query_binding: query_binding.map(ToOwned::to_owned),
            default_phase: schema.default_phase.clone(),
            namespaces: index.namespaces,
            lets,
            functions,
            phases: index.phases,
            patterns,
            diagnostics,
            properties,
        })
    }

    /* Walk */

    /// Collects the children of the `schema` into `index`, following the includes. An include
    /// whose target does not belong into a schema is a misplaced include.
    fn walk_schema(
        &self,
        schema: &'a Schema,
        frames: &mut Vec<Frame>,
        index: &mut Index<'a>,
    ) -> Result<(), Kind> {
        for content in &schema.content {
            let depth = frames.len();
            let (node, href) = match content {
                SchemaContent::Include(x) => (
                    self.follow(frames, &x.href, Edge::Include)?,
                    Some(x.href.as_str()),
                ),
                SchemaContent::Pattern(x) => (self.descend(frames, Target::Pattern(x)), None),
                SchemaContent::Ns(x) => (Target::Ns(x), None),
                SchemaContent::Let(x) => (Target::Let(x), None),
                SchemaContent::Phase(x) => (Target::Phase(x), None),
                SchemaContent::Diagnostics(x) => (Target::Diagnostics(x), None),
                SchemaContent::Properties(x) => (Target::Properties(x), None),
                SchemaContent::Any0(x) => {
                    index.functions.push(x);

                    continue;
                }
                SchemaContent::Title(_) | SchemaContent::P(_) => continue,
            };

            match node {
                Target::Ns(x) => index.namespaces.push(x.clone()),
                Target::Let(x) => index.lets.push(x),
                Target::Phase(x) => {
                    let phase = self.walk_phase(x, frames)?;
                    index.phases.push(phase);
                }
                Target::Pattern(x) => self.walk_pattern(x, frames, index)?,
                Target::Diagnostics(x) => {
                    self.walk_diagnostics(x, frames, &mut index.diagnostics)?;
                }
                Target::Properties(x) => index.properties.extend(&x.property),
                Target::Title(_) | Target::P(_) => (),
                other => return Err(Self::misplaced(href, "schema", other)),
            }

            frames.truncate(depth);
        }

        Ok(())
    }

    /// Reads a phase with the `let`s and the active patterns it lists, following the includes.
    /// An include whose target does not belong into a phase is a misplaced include.
    fn walk_phase(&self, phase: &'a Phase, frames: &mut Vec<Frame>) -> Result<PhaseMeta, Kind> {
        let at = format!("phase '{}'", phase.id);
        let mut ret = PhaseMeta {
            id: phase.id.clone(),
            lets: Vec::new(),
            active: Vec::new(),
        };

        for content in &phase.content {
            let depth = frames.len();
            let (node, href) = match content {
                PhaseContent::Include(x) => (
                    self.follow(frames, &x.href, Edge::Include)?,
                    Some(x.href.as_str()),
                ),
                PhaseContent::Let(x) => (Target::Let(x), None),
                PhaseContent::Active(x) => (Target::Active(x), None),
                PhaseContent::P(_) | PhaseContent::Any0(_) => continue,
            };

            match node {
                Target::Let(x) => ret.lets.push(LetMeta::read(x, &at)?),
                Target::Active(x) => ret.active.push(x.pattern.clone()),
                Target::P(_) => (),
                other => return Err(Self::misplaced(href, "phase", other)),
            }

            frames.truncate(depth);
        }

        Ok(ret)
    }

    /// Collects the parameters, `let`s and rules of a pattern, following the includes, and files
    /// the pattern with its rules under the abstract or the concrete ones in `index`. Abstract
    /// rules go to the abstract rules of `index`, wherever they sit.
    fn walk_pattern(
        &self,
        pattern: &'a Pattern,
        frames: &mut Vec<Frame>,
        index: &mut Index<'a>,
    ) -> Result<(), Kind> {
        let mut item = PatternItem {
            pattern,
            params: Vec::new(),
            lets: Vec::new(),
            rules: Vec::new(),
        };

        for content in &pattern.content {
            let depth = frames.len();
            let (node, href) = match content {
                PatternContent::Include(x) => (
                    self.follow(frames, &x.href, Edge::Include)?,
                    Some(x.href.as_str()),
                ),
                PatternContent::Rule(x) => (self.descend(frames, Target::Rule(x)), None),
                PatternContent::Param(x) => (Target::Param(x), None),
                PatternContent::Let(x) => (Target::Let(x), None),
                PatternContent::Title(_) | PatternContent::P(_) | PatternContent::Any0(_) => {
                    continue
                }
            };

            match node {
                Target::Param(x) => item.params.push(x),
                Target::Let(x) => item.lets.push(x),
                Target::Rule(rule) => {
                    let rule = RuleItem {
                        rule,
                        frames: frames.clone(),
                    };

                    if rule.rule.abstract_ == Some(PatternAbstractType::True) {
                        index.abstract_rules.push(rule);
                    } else {
                        item.rules.push(rule);
                    }
                }
                Target::Title(_) | Target::P(_) => (),
                other => return Err(Self::misplaced(href, "pattern", other)),
            }

            frames.truncate(depth);
        }

        if pattern.abstract_ == Some(PatternAbstractType::True) {
            index.abstract_patterns.push(item);
        } else {
            index.patterns.push(item);
        }

        Ok(())
    }

    /// Collects the diagnostics of a `diagnostics` element into `found`, following the includes.
    fn walk_diagnostics(
        &self,
        diagnostics: &'a Diagnostics,
        frames: &mut Vec<Frame>,
        found: &mut Vec<&'a Diagnostic>,
    ) -> Result<(), Kind> {
        for content in &diagnostics.content {
            match content {
                DiagnosticsContent::Include(x) => {
                    let depth = frames.len();
                    match self.follow(frames, &x.href, Edge::Include)? {
                        Target::Diagnostic(x) => found.push(x),
                        other => return Err(Self::misplaced(Some(&x.href), "diagnostics", other)),
                    }

                    frames.truncate(depth);
                }
                DiagnosticsContent::Diagnostic(x) => found.push(x),
                DiagnosticsContent::Any0(_) => (),
            }
        }

        Ok(())
    }

    /* Stack */

    /// Pushes `node`, a child of the file on top of the stack, and gives it back.
    fn descend(&self, frames: &mut Vec<Frame>, node: Target<'a>) -> Target<'a> {
        frames.push(Frame {
            file: self.top(frames),
            node: node.addr(),
            href: None,
        });

        node
    }

    /// The file the innermost frame belongs to, the entry file for an empty stack.
    fn top(&self, frames: &[Frame]) -> SchematronId {
        frames.last().map_or(self.entry, |x| x.file)
    }

    /// Follows `href` and pushes the target on the stack.
    fn follow(&self, frames: &mut Vec<Frame>, href: &str, edge: Edge) -> Result<Target<'a>, Kind> {
        self.visit(1)?;
        let (file, target) = self.lookup(self.top(frames), href)?;
        Self::push(frames, file, target.addr(), href, edge)?;

        Ok(target)
    }

    /// Pushes the node `node` of `file`, reached through `href`, on the stack. A node that is
    /// already on the stack is a cycle.
    fn push(
        frames: &mut Vec<Frame>,
        file: SchematronId,
        node: usize,
        href: &str,
        edge: Edge,
    ) -> Result<(), Kind> {
        if frames.len() >= MAX_DEPTH {
            return Err(Kind::TooDeep {
                limit: MAX_DEPTH,
                at: href.to_owned(),
            });
        }

        if frames.iter().any(|x| x.file == file && x.node == node) {
            let chain = frames
                .iter()
                .filter_map(|x| x.href.clone())
                .chain([href.to_owned()])
                .collect();

            return Err(match edge {
                Edge::Include => Kind::IncludeCycle { chain },
                Edge::Extends => Kind::ExtendsCycle { chain },
            });
        }

        frames.push(Frame {
            file,
            node,
            href: Some(href.to_owned()),
        });

        Ok(())
    }

    /// The error for an `include` with `href` whose target the `site` does not accept. Only an
    /// `include` can be misplaced, the other children of a site are the ones it accepts.
    fn misplaced(href: Option<&str>, site: &'static str, target: Target<'_>) -> Kind {
        let Some(href) = href else {
            crate::unreachable!("{} is no include but misplaced at {site}", target.name());
        };

        Kind::MisplacedInclude {
            href: href.to_owned(),
            site,
            target: target.name(),
        }
    }

    /// Finds the target of `href`, seen from `file`: the root of the file or the element with the
    /// id after the `#`. A file that was not loaded or an id that does not exist is an error.
    fn lookup(&self, file: SchematronId, href: &str) -> Result<(SchematronId, Target<'a>), Kind> {
        let missing = || Kind::MissingDependency {
            href: href.to_owned(),
        };

        let schemas: &'a Schemas = self.schemas;
        let (location, fragment) = href
            .split_once('#')
            .map_or((href, None), |(x, y)| (x, Some(y)));

        let id = if location.is_empty() {
            file
        } else {
            let info = schemas.get_schematron(&file).ok_or_else(missing)?;

            *info.dependencies.get(href).ok_or_else(missing)?
        };

        let root = &schemas.get_schematron(&id).ok_or_else(missing)?.root;

        let target = match fragment {
            None => Target::from_root(root),
            Some(fragment) => {
                Target::find(root, fragment).ok_or_else(|| Kind::UnknownFragment {
                    href: href.to_owned(),
                    id: fragment.to_owned(),
                })?
            }
        };

        Ok((id, target))
    }

    /* Emit */

    /// Builds the meta model of a pattern with its rules expanded. For an `is-a` pattern it
    /// takes the lets and rules of the abstract pattern and substitutes the parameters; such a
    /// pattern must not have rules or `let`s of its own. `index` is the position of the pattern,
    /// which names it in an error if it has no id.
    fn emit_pattern(
        &self,
        item: &PatternItem<'a>,
        index: usize,
        abstract_patterns: &BTreeMap<&str, &PatternItem<'a>>,
    ) -> Result<PatternMeta, Kind> {
        let pattern = item.pattern;
        let at = pattern.id.as_ref().map_or_else(
            || format!("pattern {}", index + 1),
            |x| format!("pattern '{x}'"),
        );

        let (source, substitution) = match pattern.is_a.as_deref() {
            None => (item, None),
            Some(id) => {
                if !item.rules.is_empty() || !item.lets.is_empty() {
                    return Err(Kind::unsupported("rules in an is-a pattern", at));
                }

                let source = abstract_patterns
                    .get(id)
                    .ok_or_else(|| Kind::UnknownAbstractPattern { id: id.to_owned() })?;

                (*source, Some(Substitution::new(&item.params)))
            }
        };

        self.visit(1 + source.lets.len())?;
        let mut lets = source
            .lets
            .iter()
            .map(|x| LetMeta::read(x, &at))
            .collect::<Result<Vec<_>, _>>()?;
        let documents = pattern
            .documents
            .clone()
            .or_else(|| source.pattern.documents.clone());
        if let Some(substitution) = &substitution {
            for x in &mut lets {
                substitution.apply(&mut x.value);
            }
        }

        let mut rules = Vec::new();
        for rule in &source.rules {
            let at = format!("{at}, rule {}", rules.len() + 1);
            let mut frames = rule.frames.clone();
            let mut expanded = Expanded::default();
            self.expand(rule.rule, &mut frames, &mut expanded)?;

            let mut meta = RuleMeta::read(rule.rule, &expanded, &at)?;
            if let Some(substitution) = &substitution {
                substitution.rule(&mut meta);
            }

            rules.push(meta);
        }

        Ok(PatternMeta {
            id: pattern.id.clone(),
            documents,
            lets,
            rules,
        })
    }

    /// Expands a rule only to find the errors in its includes and `extends`: the abstract rules
    /// and the rules of abstract patterns are otherwise never expanded.
    fn expand_discarded(&self, item: &RuleItem<'a>) -> Result<(), Kind> {
        let mut frames = item.frames.clone();

        self.expand(item.rule, &mut frames, &mut Expanded::default())
    }

    /// Adds the `let`s and tests of `rule` to `out`, following the includes and the `extends`.
    /// The tests of an extended rule come before the ones of the extending rule.
    fn expand(
        &self,
        rule: &'a Rule,
        frames: &mut Vec<Frame>,
        out: &mut Expanded<'a>,
    ) -> Result<(), Kind> {
        self.visit(1 + rule.content.len())?;
        for content in &rule.content {
            let depth = frames.len();
            let (node, href) = match content {
                RuleContent::Include(x) => (
                    self.follow(frames, &x.href, Edge::Include)?,
                    Some(x.href.as_str()),
                ),
                RuleContent::Let(x) => (Target::Let(x), None),
                RuleContent::Assert(x) => (Target::Assert(x), None),
                RuleContent::Report(x) => (Target::Report(x), None),
                RuleContent::Extends(x) => (Target::Extends(x), None),
                RuleContent::Any0(_) => continue,
            };

            match node {
                Target::Let(x) => out.lets.push(x),
                Target::Assert(x) => out.tests.push(Test::Assert(x)),
                Target::Report(x) => out.tests.push(Test::Report(x)),
                Target::Extends(x) => self.extend(x, frames, out)?,
                other => return Err(Self::misplaced(href, "rule", other)),
            }

            frames.truncate(depth);
        }

        Ok(())
    }

    /// Adds the `let`s and tests of the rule `extends` points to by `rule` or `href` to `out`. The
    /// target of an `href` must be a rule, one by `rule` an abstract rule.
    fn extend(
        &self,
        extends: &'a Extends,
        frames: &mut Vec<Frame>,
        out: &mut Expanded<'a>,
    ) -> Result<(), Kind> {
        let depth = frames.len();
        let rule = if let Some(id) = &extends.rule {
            let &(file, rule) = self
                .abstract_rules
                .get(id.as_str())
                .ok_or_else(|| Kind::UnknownAbstractRule { id: id.clone() })?;
            Self::push(frames, file, from_ref(rule).addr(), id, Edge::Extends)?;

            rule
        } else if let Some(href) = &extends.href {
            let Target::Rule(rule) = self.follow(frames, href, Edge::Extends)? else {
                return Err(Kind::ExtendsNonRule { href: href.clone() });
            };

            rule
        } else {
            return Err(Kind::unsupported("extends without rule or href", "rule"));
        };

        self.expand(rule, frames, out)?;
        frames.truncate(depth);

        Ok(())
    }
}

/// An element on the stack of the elements that are being resolved.
#[derive(Clone)]
struct Frame {
    /// The file the element is written in.
    file: SchematronId,
    /// The address of the element, to find a cycle.
    node: usize,
    /// The `href` that led to the element, `None` for the elements of the file itself.
    href: Option<String>,
}

/// What the walk over a file found, includes followed.
#[derive(Default)]
struct Index<'a> {
    /// The namespace declarations.
    namespaces: Vec<Ns>,
    /// The `let`s of the schema.
    lets: Vec<&'a Let>,
    /// The foreign elements of the schema, the candidates for functions.
    functions: Vec<&'a AnyElement>,
    /// The phases.
    phases: Vec<PhaseMeta>,
    /// The concrete patterns.
    patterns: Vec<PatternItem<'a>>,
    /// The abstract patterns, which only an `is-a` pattern uses.
    abstract_patterns: Vec<PatternItem<'a>>,
    /// The abstract rules, which only an `extends` uses.
    abstract_rules: Vec<RuleItem<'a>>,
    /// The diagnostics.
    diagnostics: Vec<&'a Diagnostic>,
    /// The properties.
    properties: Vec<&'a Property>,
}

/// A pattern with its parameters, lets and rules.
struct PatternItem<'a> {
    /// The pattern.
    pattern: &'a Pattern,
    /// The parameters, which an `is-a` pattern binds.
    params: Vec<&'a Param>,
    /// The `let`s of the pattern.
    lets: Vec<&'a Let>,
    /// The concrete rules of the pattern.
    rules: Vec<RuleItem<'a>>,
}

/// A rule with the frames it was found under, the rule itself is the last one.
struct RuleItem<'a> {
    /// The rule.
    rule: &'a Rule,
    /// The frames the rule was found under.
    frames: Vec<Frame>,
}

/// The children of a rule after includes and `extends` are expanded.
#[derive(Default)]
struct Expanded<'a> {
    /// The `let`s of the rule, those of an extended rule first.
    lets: Vec<&'a Let>,
    /// The assertions and reports of the rule, those of an extended rule first.
    tests: Vec<Test<'a>>,
}

/// A test of a rule.
enum Test<'a> {
    /// An `assert`.
    Assert(&'a Assert),
    /// A `report`.
    Report(&'a Report),
}

/// How a node was reached, to name a cycle.
#[derive(Clone, Copy)]
enum Edge {
    /// Through an `include`.
    Include,
    /// Through an `extends`.
    Extends,
}

/// Textual replacement of the parameters of an `is-a` pattern, the longest name first, the last
/// definition of a name wins.
struct Substitution(Vec<(String, String)>);

impl Substitution {
    /// Collects the parameters, the last definition of a name wins.
    fn new(params: &[&Param]) -> Self {
        let by_name: BTreeMap<_, _> = params.iter().map(|x| (&x.name, &x.value)).collect();
        let mut params: Vec<_> = by_name
            .into_iter()
            .map(|(name, value)| (format!("${name}"), value.clone()))
            .collect();
        params.sort_by_key(|x| Reverse(x.0.len()));

        Self(params)
    }

    /// Replaces every parameter in `text` in one pass: at each `$` the longest name that matches
    /// is replaced, and the inserted value is not scanned again.
    fn apply(&self, text: &mut String) {
        let mut result = String::with_capacity(text.len());
        let mut rest = text.as_str();
        while let Some(at) = rest.find('$') {
            let (before, found) = rest.split_at(at);
            result.push_str(before);

            let param = self
                .0
                .iter()
                .find_map(|(name, value)| Some((found.strip_prefix(name.as_str())?, value)));
            match param {
                Some((after, value)) => {
                    result.push_str(value);
                    rest = after;
                }
                None => {
                    result.push('$');
                    rest = found.strip_prefix('$').unwrap_or_default();
                }
            }
        }

        result.push_str(rest);
        *text = result;
    }

    /// Replaces the parameters in everything of `rule` that holds an expression.
    fn rule(&self, rule: &mut RuleMeta) {
        self.apply(&mut rule.context);
        rule.lets.iter_mut().for_each(|x| self.apply(&mut x.value));
        for test in &mut rule.tests {
            self.apply(&mut test.test);
            for part in &mut test.message {
                match part {
                    MessagePart::Text { .. } => (),
                    MessagePart::ValueOf { select } => self.apply(select),
                    MessagePart::Name { path } => path.iter_mut().for_each(|x| self.apply(x)),
                }
            }
        }
    }
}

/// Keys the items by id, items without id are dropped, a second item with an id is an error.
fn unique<'a, TValue, TItems>(items: TItems) -> Result<BTreeMap<&'a str, TValue>, Kind>
where
    TItems: Iterator<Item = (Option<&'a str>, TValue)>,
{
    let mut ret = BTreeMap::new();

    for (id, item) in items {
        if let Some(id) = id {
            if ret.insert(id, item).is_some() {
                return Err(Kind::DuplicateId { id: id.to_owned() });
            }
        }
    }

    Ok(ret)
}

/// Fails if a test names a diagnostic or a property that does not exist. The check runs on the
/// emitted patterns, so the order of the definitions in the files does not matter.
fn check_test_refs(
    patterns: &[PatternMeta],
    diagnostics: &BTreeMap<&str, &DiagnosticMeta>,
    properties: &BTreeMap<&str, &PropertyMeta>,
) -> Result<(), Kind> {
    let tests = patterns
        .iter()
        .flat_map(|x| &x.rules)
        .flat_map(|x| &x.tests);

    for test in tests {
        if let Some(id) = test
            .diagnostics
            .iter()
            .find(|x| !diagnostics.contains_key(x.as_str()))
        {
            return Err(Kind::UnknownDiagnostic { id: id.clone() });
        }

        if let Some(id) = test
            .properties
            .iter()
            .find(|x| !properties.contains_key(x.as_str()))
        {
            return Err(Kind::UnknownProperty { id: id.clone() });
        }
    }

    Ok(())
}

impl LetMeta {
    fn read(x: &Let, at: &str) -> Result<Self, Kind> {
        let value = x
            .value
            .clone()
            .ok_or_else(|| Kind::unsupported("let without value", at))?;

        Ok(Self {
            name: x.name.clone(),
            value,
        })
    }
}

impl RuleMeta {
    /// Reads a rule with its expanded `let`s and tests. `at` names the rule in an error, a rule
    /// without context is an error.
    fn read(rule: &Rule, expanded: &Expanded<'_>, at: &str) -> Result<Self, Kind> {
        let context = rule
            .context
            .clone()
            .ok_or_else(|| Kind::unsupported("rule without context", at))?;
        let lets = expanded
            .lets
            .iter()
            .map(|x| LetMeta::read(x, at))
            .collect::<Result<_, _>>()?;
        let tests = expanded
            .tests
            .iter()
            .map(|test| match test {
                Test::Assert(x) => test_meta!(TestKind::Assert, x, AssertContent),
                Test::Report(x) => test_meta!(TestKind::Report, x, ReportContent),
            })
            .collect();

        Ok(Self {
            id: rule.id.clone(),
            context,
            lets,
            tests,
        })
    }
}

impl DiagnosticMeta {
    fn read(x: &Diagnostic) -> Self {
        Self {
            id: x.id.clone(),
            message: message!(x.text_before, &x.content, DiagnosticContent),
        }
    }
}

impl PropertyMeta {
    fn read(x: &Property) -> Self {
        Self {
            id: x.id.clone(),
            role: x.role.clone(),
            scheme: x.scheme.clone(),
            message: message!(x.text_before, &x.content, PropertyContent, Name),
        }
    }
}

/// Collects the parts of a message, the text of inline markup joins the surrounding text.
#[derive(Default)]
struct Message(Vec<MessagePart>);

impl Message {
    fn text(&mut self, text: Option<&Text>) {
        let Some(text) = text.filter(|x| !x.0.is_empty()) else {
            return;
        };

        if let Some(MessagePart::Text { text: last }) = self.0.last_mut() {
            last.push_str(&text.0);
        } else {
            self.0.push(MessagePart::Text {
                text: text.0.clone(),
            });
        }
    }

    fn dir(&mut self, dir: &Dir) {
        self.text(dir.text_before.as_ref());
        for DirContent::Any0(x) in &dir.content {
            self.text(x.text_after.as_ref());
        }
    }

    fn span(&mut self, span: &Span) {
        self.text(span.text_before.as_ref());
        for SpanContent::Any0(x) in &span.content {
            self.text(x.text_after.as_ref());
        }
    }
}

/// The deepest nesting of includes, `extends` and XSLT bodies that is resolved. The resolution
/// recurses, so a file must not decide how deep.
const MAX_DEPTH: usize = 128;

/// The most contents the resolution of one file visits, far above any real schema: every rule,
/// include, `extends`, `let` and content of a rule it expands, again for every `is-a` pattern and
/// every `extends` that reaches it. An `extends` or an `is-a` pattern that reaches the same rule on
/// several paths multiplies the visits even if the rule holds nothing, so the nesting limit alone
/// does not bound the work.
const MAX_CONTENTS: usize = 30_000;
