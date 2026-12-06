//! `XPath`-level building blocks for evaluating expressions on an event stream.
//!
//! A streaming consumer cannot keep the whole document, but the evaluator needs a tree. The
//! module closes the gap: a [`Projection`] says which nodes of the tree an
//! expression reaches and when everything it reaches is complete (its [`Anchor`]), so the
//! consumer keeps only those nodes and evaluates at that point on the unchanged evaluator.
//!
//! [`Program::projection`](crate::Program::projection) analyses a compiled program. Expressions
//! whose needs no path can bound are never rejected: they fall back to a whole subtree or the
//! whole document, see [`ProjectionClass`]. A fallback costs memory, never correctness.
//!
//! A [`Pattern`] is a rule context in the form of an XSLT match pattern. Its name steps are
//! matched against the names of the open elements without a tree, its predicates are programs
//! that run on the projected tree.
//!
//! Streamable subexpressions of a test, such as `count(//line)`, can be computed while the events
//! pass by instead of being kept: [`RuleSplit`] splits the programs of a rule into
//! [`Accumulator`]s and a rest program that reads their results, see [`Accumulators`].
//!
//! A [`ProjectionSet`] collects the patterns and projections of all rules of one stream into a
//! path [`Automaton`] over the open element names; the projected builder of `xsd-parser-document`
//! drives it to keep only the nodes the set needs. [`Automaton`], [`AutomatonState`], [`StateId`],
//! [`ReportId`] and [`Hold`] are the low-level API for implementers of such builders, not for
//! typical `XPath` users.
//!
//! # Example
//!
//! ```
//! use xsd_parser_xpath::stream::{Pattern, ProjectionClass, ProjectionSet};
//! use xsd_parser_xpath::{Expr, Program, QName, StaticContext};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let ctx = StaticContext::new();
//! let pattern = Pattern::compile(&Expr::parse("//item")?, &ctx)?;
//! let test = Program::compile(&Expr::parse("price > 10")?, &ctx)?;
//!
//! let mut set = ProjectionSet::new();
//! set.add_pattern(&pattern);
//! set.add(&pattern, &test.projection());
//!
//! assert!(pattern.matches(&[QName::local("list"), QName::local("item")]));
//! assert_eq!(test.projection().class(), ProjectionClass::Bounded);
//! # Ok(())
//! # }
//! ```

mod accumulator;
mod evaluator;
mod pattern;
mod plan;
mod projection;
mod query;

pub use self::accumulator::{
    Accumulator, AccumulatorId, AccumulatorPlan, Accumulators, Finished, RuleSplit, Split,
};
pub use self::evaluator::{
    Evaluator, Need, NodeOf, NodeStore, NodeType, PinScope, QuerySink, Resolver,
};
pub use self::pattern::Pattern;
pub use self::plan::QueryPlan;
pub use self::projection::{
    Anchor, Automaton, AutomatonState, Hold, Projection, ProjectionClass, ProjectionSet, ReportId,
    StateId,
};
pub use self::query::{Query, QueryId};

#[cfg(feature = "roxmltree")]
pub use self::evaluator::{evaluate_rox, RoxStore};
