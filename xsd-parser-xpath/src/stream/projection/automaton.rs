//! The union of all projections as a path automaton over the open element stack.

use std::collections::HashMap;

use crate::node::{NameRef, QName};

use super::super::pattern::Pattern;
use super::{Anchor, Content, Globals, Need, NeedStep, Projection, Start};

/// A lazily built DFA over the [`ProjectionSet`]: the state of an element says which paths are
/// still running below it, and each transition is memoized, so a known element name costs one
/// lookup however many rules are registered.
#[derive(Debug)]
pub(crate) struct Automaton<'s> {
    /// The paths the automaton runs.
    set: &'s ProjectionSet,
    /// The states created so far with their memoized transitions, by id.
    states: Vec<StateEntry>,
    /// The state of every set of threads.
    ids: HashMap<Vec<Thread>, StateId>,
}

impl<'s> Automaton<'s> {
    /// The state of the document node.
    pub(crate) const ROOT: StateId = StateId(0);

    /// The most transitions memoized per state, so that documents with endless distinct names
    /// cannot grow the automaton without bound.
    const MEMO_LIMIT: usize = 1024;

    /// Creates the automaton with its start state, the document node.
    #[must_use]
    pub(crate) fn new(set: &'s ProjectionSet) -> Self {
        let mut automaton = Self {
            set,
            states: Vec::new(),
            ids: HashMap::new(),
        };

        let start = (0..set.paths.len()).map(|path| (path, 0)).collect();
        automaton.intern(start);

        automaton
    }

    /// The state of a child element called `name` of an element in `state`. A state without
    /// running paths steps to itself.
    pub(crate) fn step(&mut self, state: StateId, name: &QName) -> StateId {
        let Some(entry) = self
            .states
            .get(state.0)
            .filter(|entry| !entry.state.threads.is_empty())
        else {
            return state;
        };

        if let Some(&known) = entry.next.get(name) {
            return known;
        }

        let threads: Vec<Thread> = entry
            .state
            .threads
            .iter()
            .filter_map(|&(path, position)| {
                let step = self.set.paths.get(path)?.steps.get(position)?;
                match step {
                    NeedStep::Child(test) => test
                        .matches_name(NameRef::from(name))
                        .then_some((path, position + 1)),
                    NeedStep::Descendants => Some((path, position)),
                }
            })
            .collect();
        let target = self.intern(threads);
        if let Some(entry) = self.states.get_mut(state.0) {
            if entry.next.len() < Self::MEMO_LIMIT {
                entry.next.insert(name.clone(), target);
            }
        }

        target
    }

    /// The state `id`; an id of another automaton yields a state without paths.
    #[must_use]
    pub(crate) fn state(&self, id: StateId) -> &AutomatonState {
        self.states
            .get(id.0)
            .map_or(&DEAD_STATE, |entry| &entry.state)
    }

    /// The id of the state with these threads, which are closed and sorted first.
    fn intern(&mut self, mut threads: Vec<Thread>) -> StateId {
        let mut index = 0;
        while let Some(&(path, position)) = threads.get(index) {
            let next = (path, position + 1);
            if self.step_at(path, position) == Some(&NeedStep::Descendants)
                && !threads.contains(&next)
            {
                threads.push(next);
            }

            index += 1;
        }

        threads.sort_unstable();
        threads.dedup();

        if let Some(&id) = self.ids.get(&threads) {
            return id;
        }

        let state = self.build(&threads);
        let id = StateId(self.states.len());
        self.states.push(StateEntry {
            state,
            next: HashMap::new(),
        });

        self.ids.insert(threads, id);

        id
    }

    /// The state for a set of threads. The paths that end here decide what is kept, with the
    /// widest content and the longest hold, and which reports fire; a thread still inside a
    /// path keeps the state live.
    fn build(&self, threads: &[Thread]) -> AutomatonState {
        let mut state = AutomatonState {
            threads: threads.to_vec(),
            live: false,
            needed: None,
            content: Content::Element,
            own_text_hold: None,
            reports: Vec::new(),
        };

        for &(path, position) in threads {
            let Some(nfa) = self.set.paths.get(path) else {
                continue;
            };

            let complete = position >= nfa.steps.len();
            match nfa.report {
                Some(id) if complete => state.reports.push(id),
                Some(_) => {}
                None if complete => {
                    state.content = state.content.max(nfa.content);
                    state.needed = Some(state.needed.map_or(nfa.hold, |hold| hold.max(nfa.hold)));
                    if nfa.content == Content::OwnText {
                        state.own_text_hold = Some(
                            state
                                .own_text_hold
                                .map_or(nfa.hold, |hold| hold.max(nfa.hold)),
                        );
                    }
                }
                None => state.live = true,
            }
        }

        state.reports.sort_unstable();
        state.reports.dedup();

        state
    }

    fn step_at(&self, path: usize, position: usize) -> Option<&NeedStep> {
        self.set.paths.get(path)?.steps.get(position)
    }
}

/// The projections of all rules of one stream, compiled into a single set of paths from the
/// document node.
///
/// Registering every pattern and every program of a rule here is what makes one shared tree
/// possible: a node is kept if any registered path needs it, once.
#[derive(Debug, Default)]
pub(crate) struct ProjectionSet {
    /// The needed paths from the document node.
    paths: Vec<NfaPath>,
}

impl ProjectionSet {
    /// Creates an empty set.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Registers the element `pattern` matches and what its predicates reach.
    pub(crate) fn add_pattern(&mut self, pattern: &Pattern, globals: &Globals) {
        self.add(pattern, &pattern.projection(globals));
    }

    /// Registers the needs of `projection`, an expression that runs with an element matched by
    /// `pattern` as context. Pass the pattern the expression is evaluated for: a need starting at
    /// an ancestor is resolved against its steps.
    pub(crate) fn add(&mut self, pattern: &Pattern, projection: &Projection) {
        for (rooted, steps) in pattern.paths() {
            for need in projection.needs() {
                if let Some(path) = NfaPath::new(rooted, &steps, need, projection.anchor()) {
                    self.push(path);
                }
            }
        }
    }

    /// Registers `path` unless it is known.
    pub(in crate::stream) fn push(&mut self, path: NfaPath) {
        if !self.paths.contains(&path) {
            self.paths.push(path);
        }
    }
}

/// Id of an [`Automaton`] state. Only the automaton hands them out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct StateId(usize);

/// A state of the [`Automaton`].
#[derive(Debug)]
pub(crate) struct AutomatonState {
    /// The running paths, epsilon-closed, sorted.
    threads: Vec<Thread>,
    /// Whether a path can still match below, so the element has to be kept.
    live: bool,
    /// How long the element itself is needed, if it is.
    needed: Option<Hold>,
    /// What the element keeps besides itself, the maximum over its complete keep paths.
    content: Content,
    /// The maximum hold over the complete paths that keep [`Content::OwnText`].
    own_text_hold: Option<Hold>,
    /// The report paths that end at the element, sorted, without duplicates.
    reports: Vec<ReportId>,
}

impl AutomatonState {
    /// Whether a path can still match below, so the element has to be kept.
    #[must_use]
    pub(crate) fn live(&self) -> bool {
        self.live
    }

    /// How long the element itself is needed, `None` if it is not.
    #[must_use]
    pub(crate) fn needed(&self) -> Option<Hold> {
        self.needed
    }

    /// What the element keeps besides itself and its attributes.
    #[must_use]
    pub(crate) fn content(&self) -> Content {
        self.content
    }

    /// The maximum hold over the complete paths that keep only the own text of the element.
    pub(crate) fn own_text_hold(&self) -> Option<Hold> {
        self.own_text_hold
    }

    /// Whether any path still runs at the element, report paths included: its children may
    /// matter even if nothing keeps it.
    pub(crate) fn runs(&self) -> bool {
        !self.threads.is_empty()
    }

    /// The report paths that end at the element, each once however many paths lead to it. A
    /// report keeps nothing: it only tells the consumer that the element matches.
    #[must_use]
    pub(crate) fn reports(&self) -> &[ReportId] {
        &self.reports
    }
}

/// Names a report path of a [`ProjectionSet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct ReportId(usize);

impl ReportId {
    /// The id for the position `index` of the registrant.
    pub(in crate::stream) fn new(index: usize) -> Self {
        Self(index)
    }

    /// The position the id was created for.
    pub(in crate::stream) fn index(self) -> usize {
        self.0
    }
}

/// How long a needed node has to stay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    /// Until the close of the element this many levels above the node.
    Up(usize),
    /// Until the end of the document.
    DocumentEnd,
}

impl Hold {
    /// The depth of the element whose close ends the hold of a node at `depth`, `0` for the end
    /// of the document.
    pub(in crate::stream) fn depth(self, depth: usize) -> usize {
        match self {
            Self::Up(levels) => depth.saturating_sub(levels),
            Self::DocumentEnd => 0,
        }
    }

    /// The one that holds longer.
    fn max(self, other: Self) -> Self {
        match (self, other) {
            (Self::DocumentEnd, _) | (_, Self::DocumentEnd) => Self::DocumentEnd,
            (Self::Up(a), Self::Up(b)) => Self::Up(a.max(b)),
        }
    }
}

/// A path from the document node and how long the node it ends at is needed, or the elements it
/// only reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::stream) struct NfaPath {
    /// The steps from the document node to the needed node.
    steps: Vec<NeedStep>,
    /// What is kept of the node besides itself and its attributes.
    content: Content,
    /// How long the node has to stay.
    hold: Hold,
    /// The id the path reports for the elements it ends at, if it is a report path. Such a path
    /// keeps nothing.
    report: Option<ReportId>,
}

impl NfaPath {
    /// A path that reports the elements `steps` leads to as `id` and keeps nothing.
    pub(in crate::stream) fn report_path(steps: Vec<NeedStep>, id: ReportId) -> Self {
        Self {
            steps,
            content: Content::Element,
            hold: Hold::Up(0),
            report: Some(id),
        }
    }

    /// A path that keeps the nodes `steps` leads to, with `content`, as long as `hold` says.
    pub(in crate::stream) fn keep_path(steps: Vec<NeedStep>, content: Content, hold: Hold) -> Self {
        Self {
            steps,
            content,
            hold,
            report: None,
        }
    }

    /// Resolves `need` of an element matched by the pattern alternative `steps`, held until the
    /// close that `anchor` names. `None` if the need lies above the document node.
    fn new(rooted: bool, steps: &[NeedStep], need: &Need, anchor: Anchor) -> Option<Self> {
        let (mut path, mut hold) = match need.start {
            Start::Root => (Vec::new(), Hold::DocumentEnd),
            Start::Context { up } => {
                let above = steps.len().checked_sub(up).is_none();
                if above && rooted {
                    return None;
                }

                let kept = steps.len().saturating_sub(up);
                let mut path = Vec::new();
                if !rooted {
                    path.push(NeedStep::Descendants);
                }

                path.extend(steps.iter().take(kept).cloned());
                let hold = match anchor {
                    _ if rooted && up == steps.len() => Hold::DocumentEnd,
                    Anchor::Context => Hold::Up(need.steps.len()),
                    Anchor::Ancestor(levels) => {
                        Hold::Up(need.steps.len() + levels.saturating_sub(up))
                    }
                    Anchor::DocumentEnd => Hold::DocumentEnd,
                };

                (path, hold)
            }
        };

        path.extend(need.steps.iter().cloned());
        if need.steps.contains(&NeedStep::Descendants) {
            hold = Hold::DocumentEnd;
        }

        Some(Self {
            steps: path,
            content: need.content,
            hold,
            report: None,
        })
    }
}

/// A running path: its index in the set and the number of steps matched.
type Thread = (usize, usize);

/// A state of the [`Automaton`] with the transitions memoized from it.
#[derive(Debug)]
struct StateEntry {
    /// The state.
    state: AutomatonState,
    /// The target state by element name.
    next: HashMap<QName, StateId>,
}

/// What [`Automaton::state`] returns for a foreign id: no path runs.
static DEAD_STATE: AutomatonState = AutomatonState {
    threads: Vec::new(),
    live: false,
    needed: None,
    content: Content::Element,
    own_text_hold: None,
    reports: Vec::new(),
};

#[cfg(test)]
mod tests {
    use std::error::Error;

    use crate::program::{NameTest, NamespaceTest};
    use crate::stream::projection::{Globals, NeedStep};
    use crate::stream::Pattern;
    use crate::test_support::compile;
    use crate::{Expr, QName, StaticContext};

    use super::{Automaton, Content, Hold, NfaPath, ProjectionSet, ReportId};

    #[test]
    fn needs_relative_to_a_pattern_become_document_paths() -> Result<(), Box<dyn Error>> {
        let mut set = ProjectionSet::new();
        let context = pattern("/r/s/t")?;
        set.add_pattern(&context, &Globals::default());
        set.add(
            &context,
            &compile("../u/v = 1 and w", &StaticContext::new())?.projection(),
        );
        let mut auto = Automaton::new(&set);
        let root = auto.step(Automaton::ROOT, &name("r"));
        let section = auto.step(root, &name("s"));
        let target = auto.step(section, &name("t"));
        let sibling = auto.step(section, &name("u"));
        let value = auto.step(sibling, &name("v"));
        let word = auto.step(target, &name("w"));
        let unknown = auto.step(section, &name("x"));

        assert!(auto.state(section).live());
        assert_eq!(auto.state(section).needed(), None);
        assert_eq!(auto.state(target).needed(), Some(Hold::Up(0)));
        assert_eq!(
            (auto.state(value).needed(), auto.state(value).content()),
            (Some(Hold::Up(2)), Content::Subtree)
        );
        assert_eq!(
            (auto.state(word).needed(), auto.state(word).content()),
            (Some(Hold::Up(2)), Content::Element)
        );
        assert!(!auto.state(unknown).live());
        assert_eq!(auto.state(unknown).needed(), None);

        Ok(())
    }

    #[test]
    fn a_state_without_paths_steps_to_itself() -> Result<(), Box<dyn Error>> {
        let mut set = ProjectionSet::new();
        set.add_pattern(&pattern("/a/b")?, &Globals::default());
        let mut automaton = Automaton::new(&set);

        let dead = automaton.step(Automaton::ROOT, &name("x"));
        let states = automaton.states.len();
        for local in ["y", "z", "w"] {
            assert_eq!(automaton.step(dead, &name(local)), dead);
        }

        assert!(!automaton.state(dead).live());
        assert_eq!(automaton.state(dead).needed(), None);
        assert_eq!(automaton.states.len(), states);
        assert!(automaton
            .states
            .get(dead.0)
            .is_some_and(|entry| entry.next.is_empty()));

        Ok(())
    }

    #[test]
    fn descendant_patterns_keep_every_element_live() -> Result<(), Box<dyn Error>> {
        let mut set = ProjectionSet::new();
        set.add_pattern(&pattern("//b")?, &Globals::default());
        set.add(
            &pattern("//b")?,
            &compile("/r/c", &StaticContext::new())?.projection(),
        );
        let mut auto = Automaton::new(&set);
        let root = auto.step(Automaton::ROOT, &name("r"));
        let other = auto.step(root, &name("x"));
        let matched = auto.step(other, &name("b"));
        let absolute = auto.step(root, &name("c"));

        assert!(auto.state(other).live());
        assert_eq!(auto.state(other).needed(), None);
        assert!(auto.state(matched).needed().is_some());
        assert_eq!(auto.state(absolute).needed(), Some(Hold::DocumentEnd));
        assert_eq!(auto.step(root, &name("x")), other);

        Ok(())
    }

    #[test]
    fn report_paths_report_without_keeping() -> Result<(), Box<dyn Error>> {
        let mut set = ProjectionSet::new();
        set.add_pattern(&pattern("/r/k")?, &Globals::default());
        let id = ReportId(7);
        set.push(NfaPath::report_path(
            vec![NeedStep::Descendants, step("b"), step("c")],
            id,
        ));
        let mut auto = Automaton::new(&set);
        let r = auto.step(Automaton::ROOT, &name("r"));
        let b = auto.step(r, &name("b"));
        let c = auto.step(b, &name("c"));
        let other = auto.step(r, &name("c"));

        assert_eq!(auto.state(c).reports(), [id]);
        assert!(auto.state(b).reports().is_empty());
        assert!(auto.state(other).reports().is_empty());
        assert!(!auto.state(b).live());
        assert_eq!(auto.state(b).needed(), None);
        assert!(!auto.state(c).live());
        assert_eq!(auto.state(c).needed(), None);

        Ok(())
    }

    #[test]
    fn a_subtree_path_wins_over_own_text_at_the_same_element() {
        let cases = [
            (vec![Content::OwnText], Content::OwnText),
            (vec![Content::OwnText, Content::Subtree], Content::Subtree),
            (vec![Content::Subtree, Content::OwnText], Content::Subtree),
        ];

        for (paths, expected) in cases {
            let mut set = ProjectionSet::new();
            for content in paths {
                set.push(NfaPath::keep_path(vec![step("a")], content, Hold::Up(0)));
            }

            let mut auto = Automaton::new(&set);
            let a = auto.step(Automaton::ROOT, &name("a"));

            assert_eq!(auto.state(a).content(), expected);
        }
    }

    fn step(local: &str) -> NeedStep {
        NeedStep::Child(NameTest {
            namespace: NamespaceTest::NoNamespace,
            local: Some(local.to_owned()),
        })
    }

    fn name(local: &str) -> QName {
        QName::local(local)
    }

    fn pattern(expr: &str) -> Result<Pattern, Box<dyn Error>> {
        Ok(Pattern::compile(
            &Expr::parse(expr)?,
            &StaticContext::new(),
        )?)
    }
}
