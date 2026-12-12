//! Resolves the Schematron files of the [`Schemas`] into [`SchematronMeta`].
//!
//! A walk over the `schema` collects namespaces, lets, functions, phases, patterns, diagnostics
//! and properties and resolves every `include` on a stack of frames. The emit step expands the
//! rules (rule-site includes and `extends`) on the same stack, substitutes the `is-a` parameters
//! and builds the plain data.

mod function;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use xsd_parser_types::xml::{AnyElement, Text};

use crate::models::meta::{
    DiagnosticMeta, LetMeta, MessagePart, PatternMeta, PhaseMeta, PropertyMeta, RuleMeta,
    SchematronMeta, TestKind, TestMeta,
};
use crate::models::schema::sch::{
    Active, Assert, AssertContent, Diagnostic, DiagnosticContent, Diagnostics, DiagnosticsContent,
    Dir, DirContent, Extends, Let, Ns, Param, Pattern, PatternAbstractType, PatternContent, Phase,
    PhaseContent, Properties, Property, PropertyContent, Report, ReportContent, Rule, RuleContent,
    Schema, SchemaContent, Span, SpanContent, Title, P,
};
use crate::models::schema::{Schemas, SchematronId, SchematronInfo, SchematronRoot};

use super::super::{Error, ResolveErrorKind as Kind, SchematronResolveError};
use super::State;

macro_rules! message {
    ($text:expr, $content:expr, $enum:ident $(, $name:ident)?) => {{
        let mut message = Message::default();
        message.text($text.as_ref());
        for content in $content {
            match content {
                $enum::Any0(x) | $enum::Any1(x) => message.text(x.text_after.as_ref()),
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

struct Resolver<'a> {
    schemas: &'a Schemas,
    entry: SchematronId,
    abstract_rules: BTreeMap<&'a str, (SchematronId, &'a Rule)>,
}

/// An element on the stack of the elements that are being resolved.
#[derive(Clone)]
struct Frame {
    file: SchematronId,
    node: usize,
    href: Option<String>,
}

#[derive(Default)]
struct Index<'a> {
    namespaces: Vec<Ns>,
    lets: Vec<&'a Let>,
    functions: Vec<&'a AnyElement>,
    phases: Vec<PhaseMeta>,
    patterns: Vec<PatternItem<'a>>,
    abstract_patterns: Vec<PatternItem<'a>>,
    abstract_rules: Vec<RuleItem<'a>>,
    diagnostics: Vec<&'a Diagnostic>,
    properties: Vec<&'a Property>,
}

/// A pattern with its parameters, lets and rules.
struct PatternItem<'a> {
    pattern: &'a Pattern,
    params: Vec<&'a Param>,
    lets: Vec<&'a Let>,
    rules: Vec<RuleItem<'a>>,
}

/// A rule with the frames it was found under, the rule itself is the last one.
struct RuleItem<'a> {
    rule: &'a Rule,
    frames: Vec<Frame>,
}

/// The children of a rule after includes and `extends` are expanded.
#[derive(Default)]
struct Expanded<'a> {
    lets: Vec<&'a Let>,
    tests: Vec<Test<'a>>,
}

enum Test<'a> {
    Assert(&'a Assert),
    Report(&'a Report),
}

#[derive(Clone, Copy)]
enum Site {
    Schema,
    Phase,
    Diagnostics,
    Pattern,
    Rule,
}

#[derive(Clone, Copy)]
enum Edge {
    Include,
    Extends,
}

macro_rules! targets {
    ($($variant:ident => $name:literal),* $(,)?) => {
        /// An element an `include` or `extends` can point to.
        #[derive(Clone, Copy)]
        enum Target<'a> {
            $($variant(&'a $variant)),*
        }

        impl<'a> Target<'a> {
            fn from_root(root: &'a SchematronRoot) -> Self {
                match root {
                    $(SchematronRoot::$variant(x) => Self::$variant(x)),*
                }
            }

            fn name(self) -> &'static str {
                match self {
                    $(Self::$variant(_) => $name),*
                }
            }

            fn addr(self) -> usize {
                match self {
                    $(Self::$variant(x) => std::ptr::from_ref(x) as usize),*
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

impl Site {
    fn name(self) -> &'static str {
        match self {
            Self::Schema => "schema",
            Self::Phase => "phase",
            Self::Diagnostics => "diagnostics",
            Self::Pattern => "pattern",
            Self::Rule => "rule",
        }
    }

    fn fits(self, target: Target<'_>) -> bool {
        match self {
            Self::Schema => matches!(
                target,
                Target::Pattern(_)
                    | Target::Phase(_)
                    | Target::Diagnostics(_)
                    | Target::Properties(_)
                    | Target::Let(_)
                    | Target::Ns(_)
                    | Target::Title(_)
                    | Target::P(_)
            ),
            Self::Phase => matches!(target, Target::P(_) | Target::Let(_) | Target::Active(_)),
            Self::Diagnostics => matches!(target, Target::Diagnostic(_)),
            Self::Pattern => matches!(
                target,
                Target::Title(_)
                    | Target::P(_)
                    | Target::Param(_)
                    | Target::Let(_)
                    | Target::Rule(_)
            ),
            Self::Rule => matches!(
                target,
                Target::Let(_) | Target::Assert(_) | Target::Report(_) | Target::Extends(_)
            ),
        }
    }
}

impl<'a> Resolver<'a> {
    fn new(schemas: &'a Schemas, entry: SchematronId) -> Self {
        Self {
            schemas,
            entry,
            abstract_rules: BTreeMap::new(),
        }
    }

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

        let mut ix = Index::default();
        let mut frames = vec![Frame {
            file: self.entry,
            node: std::ptr::from_ref(schema) as usize,
            href: None,
        }];
        self.walk_schema(schema, &mut frames, &mut ix)?;
        let functions = ix
            .functions
            .iter()
            .filter_map(|x| function::read(x, query_binding, &ix.namespaces).transpose())
            .collect::<Result<Vec<_>, _>>()?;

        self.abstract_rules = unique(
            ix.abstract_rules
                .iter()
                .map(|x| (x.rule.id.as_deref(), (x.file(), x.rule))),
        )?;
        let abstract_patterns = unique(
            ix.abstract_patterns
                .iter()
                .map(|x| (x.pattern.id.as_deref(), x)),
        )?;

        let mut patterns = Vec::new();
        for (index, item) in ix.patterns.iter().enumerate() {
            patterns.push(self.emit_pattern(item, index, &abstract_patterns)?);
        }
        for item in ix.abstract_patterns.iter().flat_map(|x| &x.rules) {
            self.expand_discarded(item)?;
        }
        for item in &ix.abstract_rules {
            self.expand_discarded(item)?;
        }

        let diagnostics: Vec<_> = ix.diagnostics.iter().map(|x| diagnostic_meta(x)).collect();
        let properties: Vec<_> = ix.properties.iter().map(|x| property_meta(x)).collect();
        unique(diagnostics.iter().map(|x| (Some(x.id.as_str()), ())))?;
        let diagnostic_ids = diagnostics.iter().map(|x| x.id.as_str()).collect();
        unique(properties.iter().map(|x| (Some(x.id.as_str()), ())))?;
        let property_ids = properties.iter().map(|x| x.id.as_str()).collect();
        check_test_refs(&patterns, &diagnostic_ids, &property_ids)?;

        let mut pattern_ids = BTreeSet::new();
        for id in patterns.iter().filter_map(|x| x.id.as_deref()) {
            if !pattern_ids.insert(id) {
                return Err(Kind::DuplicateId { id: id.to_owned() });
            }
        }
        unique(ix.phases.iter().map(|x| (Some(x.id.as_str()), ())))?;
        for phase in &ix.phases {
            if let Some(pattern) = phase
                .active
                .iter()
                .find(|x| !pattern_ids.contains(x.as_str()))
            {
                return Err(Kind::UnknownActivePattern {
                    phase: phase.id.clone(),
                    pattern: pattern.clone(),
                });
            }
        }
        if let Some(id) = schema.default_phase.as_deref() {
            if id != "#ALL" && !ix.phases.iter().any(|x| x.id == id) {
                return Err(Kind::UnknownPhase { id: id.to_owned() });
            }
        }

        let lets = ix
            .lets
            .iter()
            .map(|x| let_meta(x, "schema"))
            .collect::<Result<_, _>>()?;

        Ok(SchematronMeta {
            name: info.name.clone(),
            query_binding: query_binding.map(ToOwned::to_owned),
            default_phase: schema.default_phase.clone(),
            namespaces: ix.namespaces,
            lets,
            functions,
            phases: ix.phases,
            patterns,
            diagnostics,
            properties,
        })
    }

    /* Walk */

    fn walk_schema(
        &self,
        schema: &'a Schema,
        frames: &mut Vec<Frame>,
        ix: &mut Index<'a>,
    ) -> Result<(), Kind> {
        for content in &schema.content {
            let (node, pushed) = match content {
                SchemaContent::Include(x) => (self.include(frames, &x.href, Site::Schema)?, true),
                SchemaContent::Pattern(x) => (self.descend(frames, Target::Pattern(x)), true),
                SchemaContent::Ns(x) => (Target::Ns(x), false),
                SchemaContent::Let(x) => (Target::Let(x), false),
                SchemaContent::Phase(x) => (Target::Phase(x), false),
                SchemaContent::Diagnostics(x) => (Target::Diagnostics(x), false),
                SchemaContent::Properties(x) => (Target::Properties(x), false),
                SchemaContent::Any0(x) | SchemaContent::Any1(x) => {
                    ix.functions.push(x);

                    continue;
                }
                SchemaContent::Title(_) | SchemaContent::P(_) => continue,
            };

            match node {
                Target::Ns(x) => ix.namespaces.push(x.clone()),
                Target::Let(x) => ix.lets.push(x),
                Target::Phase(x) => {
                    let phase = self.walk_phase(x, frames)?;
                    ix.phases.push(phase);
                }
                Target::Pattern(x) => self.walk_pattern(x, frames, ix)?,
                Target::Diagnostics(x) => self.walk_diagnostics(x, frames, ix)?,
                Target::Properties(x) => ix.properties.extend(&x.property),
                _ => (),
            }
            if pushed {
                frames.pop();
            }
        }

        Ok(())
    }

    fn walk_phase(&self, phase: &'a Phase, frames: &mut Vec<Frame>) -> Result<PhaseMeta, Kind> {
        let at = format!("phase '{}'", phase.id);
        let mut ret = PhaseMeta {
            id: phase.id.clone(),
            lets: Vec::new(),
            active: Vec::new(),
        };

        for content in &phase.content {
            let (node, pushed) = match content {
                PhaseContent::Include(x) => (self.include(frames, &x.href, Site::Phase)?, true),
                PhaseContent::Let(x) => (Target::Let(x), false),
                PhaseContent::Active(x) => (Target::Active(x), false),
                PhaseContent::P(_) | PhaseContent::Any0(_) | PhaseContent::Any1(_) => continue,
            };

            match node {
                Target::Let(x) => ret.lets.push(let_meta(x, &at)?),
                Target::Active(x) => ret.active.push(x.pattern.clone()),
                _ => (),
            }
            if pushed {
                frames.pop();
            }
        }

        Ok(ret)
    }

    fn walk_pattern(
        &self,
        pattern: &'a Pattern,
        frames: &mut Vec<Frame>,
        ix: &mut Index<'a>,
    ) -> Result<(), Kind> {
        let mut item = PatternItem {
            pattern,
            params: Vec::new(),
            lets: Vec::new(),
            rules: Vec::new(),
        };

        for content in &pattern.content {
            let (node, pushed) = match content {
                PatternContent::Include(x) => (self.include(frames, &x.href, Site::Pattern)?, true),
                PatternContent::Rule(x) => (self.descend(frames, Target::Rule(x)), true),
                PatternContent::Param(x) => (Target::Param(x), false),
                PatternContent::Let(x) => (Target::Let(x), false),
                PatternContent::Title(_)
                | PatternContent::P(_)
                | PatternContent::Any0(_)
                | PatternContent::Any1(_) => continue,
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
                        ix.abstract_rules.push(rule);
                    } else {
                        item.rules.push(rule);
                    }
                }
                _ => (),
            }
            if pushed {
                frames.pop();
            }
        }

        if pattern.abstract_ == Some(PatternAbstractType::True) {
            ix.abstract_patterns.push(item);
        } else {
            ix.patterns.push(item);
        }

        Ok(())
    }

    fn walk_diagnostics(
        &self,
        diagnostics: &'a Diagnostics,
        frames: &mut Vec<Frame>,
        ix: &mut Index<'a>,
    ) -> Result<(), Kind> {
        for content in &diagnostics.content {
            match content {
                DiagnosticsContent::Include(x) => {
                    if let Target::Diagnostic(x) =
                        self.include(frames, &x.href, Site::Diagnostics)?
                    {
                        ix.diagnostics.push(x);
                    }
                    frames.pop();
                }
                DiagnosticsContent::Diagnostic(x) => ix.diagnostics.push(x),
                DiagnosticsContent::Any0(_) | DiagnosticsContent::Any1(_) => (),
            }
        }

        Ok(())
    }

    /* Stack */

    fn descend(&self, frames: &mut Vec<Frame>, node: Target<'a>) -> Target<'a> {
        frames.push(Frame {
            file: self.top(frames),
            node: node.addr(),
            href: None,
        });

        node
    }

    fn top(&self, frames: &[Frame]) -> SchematronId {
        frames.last().map_or(self.entry, |x| x.file)
    }

    /// Follows `href` and pushes the target on the stack.
    fn follow(&self, frames: &mut Vec<Frame>, href: &str, edge: Edge) -> Result<Target<'a>, Kind> {
        let (file, target) = self.lookup(self.top(frames), href)?;

        if frames
            .iter()
            .any(|x| x.file == file && x.node == target.addr())
        {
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
            node: target.addr(),
            href: Some(href.to_owned()),
        });

        Ok(target)
    }

    fn include(&self, frames: &mut Vec<Frame>, href: &str, site: Site) -> Result<Target<'a>, Kind> {
        let target = self.follow(frames, href, Edge::Include)?;

        if site.fits(target) {
            Ok(target)
        } else {
            Err(Kind::MisplacedInclude {
                href: href.to_owned(),
                site: site.name(),
                target: target.name(),
            })
        }
    }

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
            Some(fragment) => find_id(root, fragment).ok_or_else(|| Kind::UnknownFragment {
                href: href.to_owned(),
                id: fragment.to_owned(),
            })?,
        };

        Ok((id, target))
    }

    /* Emit */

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

        let (source, subst) = match pattern.is_a.as_deref() {
            None => (item, None),
            Some(id) => {
                if !item.rules.is_empty() || !item.lets.is_empty() {
                    return Err(Kind::Unsupported {
                        construct: "rules in an is-a pattern".into(),
                        at,
                    });
                }
                let source = abstract_patterns
                    .get(id)
                    .ok_or_else(|| Kind::UnknownAbstractPattern { id: id.to_owned() })?;

                (*source, Some(Subst::new(&item.params)))
            }
        };

        let mut lets = source
            .lets
            .iter()
            .map(|x| let_meta(x, &at))
            .collect::<Result<Vec<_>, _>>()?;
        let mut documents = pattern.documents.clone();
        if let Some(subst) = &subst {
            for x in &mut lets {
                subst.apply(&mut x.value);
            }
            if documents.is_none() {
                documents.clone_from(&source.pattern.documents);
                if let Some(x) = &mut documents {
                    subst.apply(x);
                }
            }
        }

        let mut rules = Vec::new();
        for rule in &source.rules {
            let at = format!("{at}, rule {}", rules.len() + 1);
            let mut frames = rule.frames.clone();
            let mut expanded = Expanded::default();
            self.expand(rule.rule, &mut frames, &mut expanded)?;

            let mut meta = rule_meta(rule.rule, &expanded, &at)?;
            if let Some(subst) = &subst {
                subst.rule(&mut meta);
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

    fn expand_discarded(&self, item: &RuleItem<'a>) -> Result<(), Kind> {
        let mut frames = item.frames.clone();

        self.expand(item.rule, &mut frames, &mut Expanded::default())
    }

    fn expand(
        &self,
        rule: &'a Rule,
        frames: &mut Vec<Frame>,
        out: &mut Expanded<'a>,
    ) -> Result<(), Kind> {
        for content in &rule.content {
            let (node, pushed) = match content {
                RuleContent::Include(x) => (self.include(frames, &x.href, Site::Rule)?, true),
                RuleContent::Let(x) => (Target::Let(x), false),
                RuleContent::Assert(x) => (Target::Assert(x), false),
                RuleContent::Report(x) => (Target::Report(x), false),
                RuleContent::Extends(x) => (Target::Extends(x), false),
                RuleContent::Any0(_) | RuleContent::Any1(_) => continue,
            };

            match node {
                Target::Let(x) => out.lets.push(x),
                Target::Assert(x) => out.tests.push(Test::Assert(x)),
                Target::Report(x) => out.tests.push(Test::Report(x)),
                Target::Extends(x) => self.extend(x, frames, out)?,
                _ => (),
            }
            if pushed {
                frames.pop();
            }
        }

        Ok(())
    }

    fn extend(
        &self,
        extends: &'a Extends,
        frames: &mut Vec<Frame>,
        out: &mut Expanded<'a>,
    ) -> Result<(), Kind> {
        let rule = if let Some(id) = &extends.rule {
            let &(file, rule) = self
                .abstract_rules
                .get(id.as_str())
                .ok_or_else(|| Kind::UnknownAbstractRule { id: id.clone() })?;
            let node = std::ptr::from_ref(rule) as usize;

            if frames.iter().any(|x| x.file == file && x.node == node) {
                let chain = frames
                    .iter()
                    .filter_map(|x| x.href.clone())
                    .chain([id.clone()])
                    .collect();

                return Err(Kind::ExtendsCycle { chain });
            }
            frames.push(Frame {
                file,
                node,
                href: Some(id.clone()),
            });

            rule
        } else if let Some(href) = &extends.href {
            match self.follow(frames, href, Edge::Extends)? {
                Target::Rule(rule) => rule,
                _ => return Err(Kind::ExtendsNonRule { href: href.clone() }),
            }
        } else {
            return Err(Kind::Unsupported {
                construct: "extends without rule or href".into(),
                at: "rule".into(),
            });
        };

        self.expand(rule, frames, out)?;
        frames.pop();

        Ok(())
    }
}

impl RuleItem<'_> {
    fn file(&self) -> SchematronId {
        self.frames.last().map_or(SchematronId(0), |x| x.file)
    }
}

/// Textual replacement of the parameters of an `is-a` pattern, longest name first, the last
/// definition of a name wins.
struct Subst(Vec<(String, String)>);

impl Subst {
    fn new(params: &[&Param]) -> Self {
        let by_name: BTreeMap<_, _> = params.iter().map(|x| (&x.name, &x.value)).collect();
        let mut params: Vec<_> = by_name
            .into_iter()
            .map(|(name, value)| (format!("${name}"), value.clone()))
            .collect();
        params.sort_by_key(|x| Reverse(x.0.len()));

        Self(params)
    }

    fn apply(&self, text: &mut String) {
        for (name, value) in &self.0 {
            if text.contains(name.as_str()) {
                *text = text.replace(name.as_str(), value);
            }
        }
    }

    fn rule(&self, rule: &mut RuleMeta) {
        self.apply(&mut rule.context);
        rule.lets.iter_mut().for_each(|x| self.apply(&mut x.value));
        for test in &mut rule.tests {
            self.apply(&mut test.test);
            for part in &mut test.message {
                match part {
                    MessagePart::Text(_) => (),
                    MessagePart::ValueOf { select } => self.apply(select),
                    MessagePart::Name { path } => path.iter_mut().for_each(|x| self.apply(x)),
                }
            }
        }
    }
}

/// Keys the items by id, items without id are dropped, a second item with an id is an error.
fn unique<'a, T>(
    items: impl Iterator<Item = (Option<&'a str>, T)>,
) -> Result<BTreeMap<&'a str, T>, Kind> {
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

/// Every diagnostic and property a test names must exist.
fn check_test_refs(
    patterns: &[PatternMeta],
    diagnostics: &BTreeSet<&str>,
    properties: &BTreeSet<&str>,
) -> Result<(), Kind> {
    let tests = patterns
        .iter()
        .flat_map(|x| &x.rules)
        .flat_map(|x| &x.tests);

    for test in tests {
        if let Some(id) = test
            .diagnostics
            .iter()
            .find(|x| !diagnostics.contains(x.as_str()))
        {
            return Err(Kind::UnknownDiagnostic { id: id.clone() });
        }
        if let Some(id) = test
            .properties
            .iter()
            .find(|x| !properties.contains(x.as_str()))
        {
            return Err(Kind::UnknownProperty { id: id.clone() });
        }
    }

    Ok(())
}

fn let_meta(x: &Let, at: &str) -> Result<LetMeta, Kind> {
    let value = x.value.clone().ok_or_else(|| Kind::Unsupported {
        construct: "let without value".into(),
        at: at.to_owned(),
    })?;

    Ok(LetMeta {
        name: x.name.clone(),
        value,
    })
}

fn rule_meta(rule: &Rule, expanded: &Expanded<'_>, at: &str) -> Result<RuleMeta, Kind> {
    let context = rule.context.clone().ok_or_else(|| Kind::Unsupported {
        construct: "rule without context".into(),
        at: at.to_owned(),
    })?;
    let lets = expanded
        .lets
        .iter()
        .map(|x| let_meta(x, at))
        .collect::<Result<_, _>>()?;
    let tests = expanded
        .tests
        .iter()
        .map(|test| match test {
            Test::Assert(x) => test_meta!(TestKind::Assert, x, AssertContent),
            Test::Report(x) => test_meta!(TestKind::Report, x, ReportContent),
        })
        .collect();

    Ok(RuleMeta {
        id: rule.id.clone(),
        context,
        lets,
        tests,
    })
}

fn diagnostic_meta(x: &Diagnostic) -> DiagnosticMeta {
    DiagnosticMeta {
        id: x.id.clone(),
        message: message!(x.text_before, &x.content, DiagnosticContent),
    }
}

fn property_meta(x: &Property) -> PropertyMeta {
    PropertyMeta {
        id: x.id.clone(),
        role: x.role.clone(),
        scheme: x.scheme.clone(),
        message: message!(x.text_before, &x.content, PropertyContent, Name),
    }
}

/// The element of `root` with the id `id`, looked up in the tree of the file itself.
fn find_id<'a>(root: &'a SchematronRoot, id: &str) -> Option<Target<'a>> {
    let mut nodes = Vec::new();

    match root {
        SchematronRoot::Schema(x) => {
            nodes.push((x.id.as_deref(), Target::Schema(x)));
            for content in &x.content {
                match content {
                    SchemaContent::P(x) => nodes.push((x.id.as_deref(), Target::P(x))),
                    SchemaContent::Phase(x) => phase_nodes(x, &mut nodes),
                    SchemaContent::Pattern(x) => pattern_nodes(x, &mut nodes),
                    SchemaContent::Diagnostics(x) => diagnostics_nodes(x, &mut nodes),
                    SchemaContent::Properties(x) => property_nodes(&x.property, &mut nodes),
                    _ => (),
                }
            }
        }
        SchematronRoot::Phase(x) => phase_nodes(x, &mut nodes),
        SchematronRoot::Pattern(x) => pattern_nodes(x, &mut nodes),
        SchematronRoot::Rule(x) => rule_nodes(x, &mut nodes),
        SchematronRoot::Diagnostics(x) => diagnostics_nodes(x, &mut nodes),
        SchematronRoot::Diagnostic(x) => nodes.push((Some(&x.id), Target::Diagnostic(x))),
        SchematronRoot::Properties(x) => property_nodes(&x.property, &mut nodes),
        SchematronRoot::Property(x) => nodes.push((Some(&x.id), Target::Property(x))),
        SchematronRoot::P(x) => nodes.push((x.id.as_deref(), Target::P(x))),
        SchematronRoot::Assert(x) => nodes.push((x.id.as_deref(), Target::Assert(x))),
        SchematronRoot::Report(x) => nodes.push((x.id.as_deref(), Target::Report(x))),
        SchematronRoot::Let(_)
        | SchematronRoot::Ns(_)
        | SchematronRoot::Title(_)
        | SchematronRoot::Param(_)
        | SchematronRoot::Active(_)
        | SchematronRoot::Extends(_) => (),
    }

    nodes
        .into_iter()
        .find_map(|(x, target)| (x == Some(id)).then_some(target))
}

type Nodes<'a> = Vec<(Option<&'a str>, Target<'a>)>;

fn phase_nodes<'a>(phase: &'a Phase, nodes: &mut Nodes<'a>) {
    nodes.push((Some(&phase.id), Target::Phase(phase)));
    for content in &phase.content {
        if let PhaseContent::P(x) = content {
            nodes.push((x.id.as_deref(), Target::P(x)));
        }
    }
}

fn pattern_nodes<'a>(pattern: &'a Pattern, nodes: &mut Nodes<'a>) {
    nodes.push((pattern.id.as_deref(), Target::Pattern(pattern)));
    for content in &pattern.content {
        match content {
            PatternContent::P(x) => nodes.push((x.id.as_deref(), Target::P(x))),
            PatternContent::Rule(x) => rule_nodes(x, nodes),
            _ => (),
        }
    }
}

fn rule_nodes<'a>(rule: &'a Rule, nodes: &mut Nodes<'a>) {
    nodes.push((rule.id.as_deref(), Target::Rule(rule)));
    for content in &rule.content {
        match content {
            RuleContent::Assert(x) => nodes.push((x.id.as_deref(), Target::Assert(x))),
            RuleContent::Report(x) => nodes.push((x.id.as_deref(), Target::Report(x))),
            _ => (),
        }
    }
}

fn diagnostics_nodes<'a>(diagnostics: &'a Diagnostics, nodes: &mut Nodes<'a>) {
    for content in &diagnostics.content {
        if let DiagnosticsContent::Diagnostic(x) = content {
            nodes.push((Some(&x.id), Target::Diagnostic(x)));
        }
    }
}

fn property_nodes<'a>(properties: &'a [Property], nodes: &mut Nodes<'a>) {
    for x in properties {
        nodes.push((Some(&x.id), Target::Property(x)));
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

        match self.0.last_mut() {
            Some(MessagePart::Text(last)) => last.push_str(&text.0),
            _ => self.0.push(MessagePart::Text(text.0.clone())),
        }
    }

    fn dir(&mut self, dir: &Dir) {
        self.text(dir.text_before.as_ref());
        for DirContent::Any0(x) | DirContent::Any1(x) in &dir.content {
            self.text(x.text_after.as_ref());
        }
    }

    fn span(&mut self, span: &Span) {
        self.text(span.text_before.as_ref());
        for SpanContent::Any0(x) | SpanContent::Any1(x) in &span.content {
            self.text(x.text_after.as_ref());
        }
    }
}
