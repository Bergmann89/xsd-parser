//! Evaluates many `XPath` queries in one pass over a document.
//!
//! A [`Query`] is a context [`Pattern`] with optional excluding patterns, variables and
//! expressions. A [`QueryPlan`] analyses a list of queries once: which elements each of them
//! needs, when everything it reaches is complete and which parts can be computed while the
//! document passes by. [`QueryPlan::with_accumulators`] additionally computes streamable
//! subexpressions such as `count(//line)` on the fly instead of keeping their nodes.
//!
//! The [`Evaluator`] runs a plan over a [`NodeStore`]. It is told about every element in document
//! order: [`Evaluator::open`] answers with a [`Need`] whether the element has to be kept, the
//! consumer keeps what it says, and the results arrive in a [`QuerySink`]. Expressions whose
//! needs no path can bound fall back to a whole subtree or the whole document, see
//! [`ProjectionClass`]; a fallback costs memory, never correctness. A rule context that only
//! matches elements without child elements keeps just their own text, see [`Content`].
//!
//! `RoxStore` and `evaluate_rox` (feature `roxmltree`) run a plan on a full `roxmltree`
//! document; the projected builder of `xsd-parser-document` is a store that keeps only the nodes
//! the plan needs.
//!
//! # Example
//!
//! ```
//! # #[cfg(feature = "roxmltree")]
//! # {
//! use xsd_parser_xpath::stream::{
//!     evaluate_rox, NodeStore, NodeType, Outcome, Pattern, Query, QueryId, QueryPlan, QuerySink,
//!     RoxStore,
//! };
//! use xsd_parser_xpath::{EvalError, Expr, Program, RoxNode, Sequence, StaticContext, XNode};
//!
//! struct Counts(Vec<String>);
//!
//! impl<TStore> QuerySink<TStore> for Counts
//! where
//!     TStore: NodeStore,
//! {
//!     type Tag = ();
//!
//!     fn candidate(&mut self, _: QueryId, _: TStore::Handle, _: NodeType<'_, TStore>) {}
//!
//!     fn result<'n, TNode>(
//!         &mut self,
//!         _: QueryId,
//!         _: usize,
//!         (): &(),
//!         outcome: Outcome<'_, 'n, TNode>,
//!     ) where
//!         TNode: XNode<'n>,
//!     {
//!         self.0.push(format!("{:?}", outcome.into_value().map(|sequence| sequence.atomize())));
//!     }
//! }
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let ctx = StaticContext::new();
//! let query = Query::new()
//!     .with_context(Pattern::compile(&Expr::parse("//list")?, &ctx)?)
//!     .with_expression(Program::compile(&Expr::parse("count(item)")?, &ctx)?);
//! let plan = QueryPlan::new(vec![query]);
//!
//! let document = roxmltree::Document::parse("<list><item/><item/></list>")?;
//! let mut sink = Counts(Vec::new());
//! evaluate_rox(&plan, RoxNode::root(&document), &mut RoxStore::new(&document), &mut sink, None);
//!
//! assert_eq!(sink.0.len(), 1);
//! # Ok(())
//! # }
//! # }
//! ```

mod accumulator;
mod evaluator;
mod pattern;
mod plan;
mod projection;
mod query;

pub use self::evaluator::{
    Evaluator, Need, NodeOf, NodeStore, NodeType, Outcome, PinScope, QuerySink, Resolver,
};
pub use self::pattern::Pattern;
pub use self::plan::QueryPlan;
pub use self::projection::{Content, Hold, ProjectionClass};
pub use self::query::{Query, QueryExpression, QueryId};

#[cfg(feature = "roxmltree")]
pub use self::evaluator::{evaluate_rox, evaluate_rox_with, RoxStore};
