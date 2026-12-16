//! What the evaluator needs from a node source and gives to a result receiver.

use crate::node::XNode;
use crate::program::FunctionResolver;

use super::super::query::QueryId;
use super::run::Outcome;

/// A node source for the [`Evaluator`](super::Evaluator): resolves handles to nodes and keeps
/// pinned nodes alive.
///
/// The evaluator stores handles only and resolves them while it evaluates. A store has to keep
/// every node the [`Need`](super::Need) of `open` asked for and every pinned node; a store that
/// breaks this gets wrong results without an error, only a missing context node is reported
/// (`XPDY0002`).
pub trait NodeStore: for<'n> NodeOf<'n> {
    /// A copyable reference to a node, ordered in document order.
    type Handle: Copy + Ord;

    /// The node of `handle`, `None` if the store no longer has it.
    fn node(&self, handle: Self::Handle) -> Option<NodeType<'_, Self>>;

    /// Keeps `handle` (with its subtree for [`PinScope::Subtree`]) until it is unpinned as often
    /// as it was pinned with the same scope.
    fn pin(&mut self, handle: Self::Handle, scope: PinScope);

    /// Releases one pin of `handle` with `scope`.
    fn unpin(&mut self, handle: Self::Handle, scope: PinScope);
}

/// What a pin keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinScope {
    /// The node itself; the nodes below survive only by their own needs.
    Node,
    /// The node and its whole subtree.
    Subtree,
}

/// The node type of a store for one borrow of it.
///
/// `TGuard` makes `Self: 'n` an implied bound, which a generic associated type cannot do under
/// `for<'n>`; implement it as `impl<'n> NodeOf<'n> for MyStore { type Node = MyNode<'n>; }`.
pub trait NodeOf<'n, TGuard = &'n Self> {
    /// The node type.
    type Node: XNode<'n>;
}

/// The node type of the store `TStore` for the borrow `'n`.
pub type NodeType<'n, TStore> = <TStore as NodeOf<'n>>::Node;

/// A host function resolver that works for every borrow of the store `TStore`.
pub type Resolver<'r, TStore> = dyn for<'n> FunctionResolver<'n, NodeType<'n, TStore>> + 'r;

/// Receives the candidates and the results of an [`Evaluator`](super::Evaluator).
pub trait QuerySink<TStore>
where
    TStore: NodeStore,
{
    /// What the sink remembers about a candidate, handed back with each of its results.
    type Tag;

    /// An element whose context pattern matches structurally started (or, for a query without
    /// context pattern, the document ended); its predicates are not decided yet. A losing
    /// candidate's tag is dropped without a result.
    fn candidate(
        &mut self,
        query: QueryId,
        handle: TStore::Handle,
        node: NodeType<'_, TStore>,
    ) -> Self::Tag;

    /// The outcome of `expression` of `query` at the candidate of `tag`, with its details on
    /// demand. The nodes in it are valid only during the call. The order of results is
    /// unspecified.
    fn result<'n, TNode>(
        &mut self,
        query: QueryId,
        expression: usize,
        tag: &Self::Tag,
        outcome: Outcome<'_, 'n, TNode>,
    ) where
        TNode: XNode<'n>;
}
