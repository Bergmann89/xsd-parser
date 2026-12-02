//! The union of all projections as a path automaton over the open element stack.

use std::collections::HashMap;

use crate::node::{NameRef, QName};

use super::pattern::Pattern;
use super::projection::{Anchor, Need, NeedStep, Projection, Start};

/// The projections of all rules of one stream, compiled into a single set of paths from the
/// document node.
///
/// Registering every pattern and every program of a rule here is what makes one shared tree
/// possible: a node is kept if any registered path needs it, once.
#[derive(Debug, Default)]
pub struct ProjectionSet {
    /// The needed paths from the document node.
    paths: Vec<NfaPath>,
}

impl ProjectionSet {
    /// Creates an empty set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers the element `pattern` matches and what its predicates reach.
    pub fn add_pattern(&mut self, pattern: &Pattern) {
        self.add(pattern, &pattern.projection());
    }

    /// Registers the needs of `projection`, an expression that runs with an element matched by
    /// `pattern` as context. Pass the pattern the expression is evaluated for: a need starting at
    /// an ancestor is resolved against its steps.
    pub fn add(&mut self, pattern: &Pattern, projection: &Projection) {
        for (rooted, steps) in pattern.paths() {
            for need in projection.needs() {
                if let Some(path) = NfaPath::new(rooted, &steps, need, projection.anchor()) {
                    if !self.paths.contains(&path) {
                        self.paths.push(path);
                    }
                }
            }
        }
    }
}

/// A lazily built DFA over the [`ProjectionSet`]: the state of an element says which paths are
/// still running below it, and each transition is memoized, so a known element name costs one
/// lookup however many rules are registered.
///
/// This is a low-level API for implementers of projected tree builders, which step it with the
/// names of the open elements and keep what the states say. Users of a builder such as the
/// `ProjectedBuilder` of `xsd-parser-document` only need the [`ProjectionSet`].
#[derive(Debug)]
pub struct Automaton<'s> {
    /// The paths the automaton runs.
    set: &'s ProjectionSet,
    /// The states created so far with their memoized transitions, by id.
    states: Vec<StateEntry>,
    /// The state of every set of threads.
    ids: HashMap<Vec<Thread>, StateId>,
}

impl<'s> Automaton<'s> {
    /// The state of the document node.
    pub const ROOT: StateId = StateId(0);

    /// The most transitions memoized per state, so that documents with endless distinct names
    /// cannot grow the automaton without bound.
    const MEMO_LIMIT: usize = 1024;

    /// Creates the automaton with its start state, the document node.
    #[must_use]
    pub fn new(set: &'s ProjectionSet) -> Self {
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
    pub fn step(&mut self, state: StateId, name: &QName) -> StateId {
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
    pub fn state(&self, id: StateId) -> &AutomatonState {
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

    fn build(&self, threads: &[Thread]) -> AutomatonState {
        let mut state = AutomatonState {
            threads: threads.to_vec(),
            live: false,
            needed: None,
            subtree: false,
        };
        for &(path, position) in threads {
            let Some(nfa) = self.set.paths.get(path) else {
                continue;
            };
            if position < nfa.steps.len() {
                state.live = true;
            } else {
                state.subtree |= nfa.subtree;
                state.needed = Some(state.needed.map_or(nfa.hold, |hold| hold.max(nfa.hold)));
            }
        }

        state
    }

    fn step_at(&self, path: usize, position: usize) -> Option<&NeedStep> {
        self.set.paths.get(path)?.steps.get(position)
    }
}

/// Id of an [`Automaton`] state. Only the automaton hands them out. Part of the low-level API of
/// the automaton.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StateId(usize);

/// A state of the [`Automaton`], part of its low-level API.
#[derive(Debug)]
pub struct AutomatonState {
    /// The running paths, epsilon-closed, sorted.
    threads: Vec<Thread>,
    /// Whether a path can still match below, so the element has to be kept.
    live: bool,
    /// How long the element itself is needed, if it is.
    needed: Option<Hold>,
    /// Whether the whole subtree of the element is needed.
    subtree: bool,
}

impl AutomatonState {
    /// Whether a path can still match below, so the element has to be kept.
    #[must_use]
    pub fn live(&self) -> bool {
        self.live
    }

    /// How long the element itself is needed, `None` if it is not.
    #[must_use]
    pub fn needed(&self) -> Option<Hold> {
        self.needed
    }

    /// Whether the whole subtree of the element is needed.
    #[must_use]
    pub fn subtree(&self) -> bool {
        self.subtree
    }
}

/// How long a needed node has to stay. Part of the low-level API of the [`Automaton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    /// Until the close of the element this many levels above the node.
    Up(usize),
    /// Until the end of the document.
    DocumentEnd,
}

impl Hold {
    /// The one that holds longer.
    fn max(self, other: Self) -> Self {
        match (self, other) {
            (Self::DocumentEnd, _) | (_, Self::DocumentEnd) => Self::DocumentEnd,
            (Self::Up(a), Self::Up(b)) => Self::Up(a.max(b)),
        }
    }
}

/// A path from the document node and how long the node it ends at is needed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct NfaPath {
    /// The steps from the document node to the needed node.
    steps: Vec<NeedStep>,
    /// Whether the whole subtree of the node is needed.
    subtree: bool,
    /// How long the node has to stay.
    hold: Hold,
}

impl NfaPath {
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
            subtree: need.subtree,
            hold,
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
    subtree: false,
};

#[cfg(test)]
mod tests {
    use crate::stream::Pattern;
    use crate::{Expr, Program, QName, StaticContext};

    use super::{Automaton, Hold, ProjectionSet};

    #[test]
    fn needs_relative_to_a_pattern_become_document_paths() {
        let mut set = ProjectionSet::new();
        let context = pattern("/r/s/t");
        set.add_pattern(&context);
        set.add(&context, &program("../u/v = 1 and w").projection());
        let mut auto = Automaton::new(&set);
        let root = auto.step(Automaton::ROOT, &name("r"));
        let section = auto.step(root, &name("s"));
        let target = auto.step(section, &name("t"));
        let sibling = auto.step(section, &name("u"));
        let value = auto.step(sibling, &name("v"));
        let word = auto.step(target, &name("w"));
        let unknown = auto.step(section, &name("x"));

        assert!(auto.state(section).live() && auto.state(section).needed().is_none());
        assert_eq!(auto.state(target).needed(), Some(Hold::Up(0)));
        assert_eq!(
            (auto.state(value).needed(), auto.state(value).subtree()),
            (Some(Hold::Up(2)), true)
        );
        assert_eq!(
            (auto.state(word).needed(), auto.state(word).subtree()),
            (Some(Hold::Up(2)), false)
        );
        assert!(!auto.state(unknown).live() && auto.state(unknown).needed().is_none());
    }

    #[test]
    fn a_state_without_paths_steps_to_itself() {
        let mut set = ProjectionSet::new();
        set.add_pattern(&pattern("/a/b"));
        let mut automaton = Automaton::new(&set);

        let dead = automaton.step(Automaton::ROOT, &name("x"));
        let states = automaton.states.len();
        for local in ["y", "z", "w"] {
            assert_eq!(automaton.step(dead, &name(local)), dead);
        }
        assert!(!automaton.state(dead).live() && automaton.state(dead).needed().is_none());
        assert_eq!(automaton.states.len(), states);
        assert!(automaton
            .states
            .get(dead.0)
            .is_some_and(|entry| entry.next.is_empty()));
    }

    #[test]
    fn descendant_patterns_keep_every_element_live() {
        let mut set = ProjectionSet::new();
        set.add_pattern(&pattern("//b"));
        set.add(&pattern("//b"), &program("/r/c").projection());
        let mut auto = Automaton::new(&set);
        let root = auto.step(Automaton::ROOT, &name("r"));
        let other = auto.step(root, &name("x"));
        let matched = auto.step(other, &name("b"));
        let absolute = auto.step(root, &name("c"));

        assert!(auto.state(other).live() && auto.state(other).needed().is_none());
        assert!(auto.state(matched).needed().is_some());
        assert_eq!(auto.state(absolute).needed(), Some(Hold::DocumentEnd));
        assert_eq!(auto.step(root, &name("x")), other);
    }

    fn name(local: &str) -> QName {
        QName::local(local)
    }

    fn pattern(expr: &str) -> Pattern {
        Pattern::compile(&Expr::parse(expr).unwrap(), &StaticContext::new()).unwrap()
    }

    fn program(expr: &str) -> Program {
        Program::compile(&Expr::parse(expr).unwrap(), &StaticContext::new()).unwrap()
    }
}
