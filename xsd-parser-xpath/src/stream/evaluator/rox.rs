//! The query evaluator on `roxmltree` documents.

use std::ptr::eq;

use roxmltree::Document;

use crate::node::{QName, RoxNode, XNode};

use super::super::plan::QueryPlan;
use super::store::{NodeOf, NodeStore, PinScope, QuerySink, Resolver};
use super::{Evaluator, Need};

/// A full `roxmltree` document as node store: every node exists, pins do nothing.
#[derive(Debug, Clone, Copy)]
pub struct RoxStore<'d, 'input> {
    /// The document the handles point into.
    document: &'d Document<'input>,
}

impl<'d, 'input> RoxStore<'d, 'input> {
    /// The store of `document`.
    #[must_use]
    pub fn new(document: &'d Document<'input>) -> Self {
        Self { document }
    }
}

impl<'n, 'input> NodeOf<'n> for RoxStore<'_, 'input> {
    type Node = RoxNode<'n, 'input>;
}

impl<'d, 'input> NodeStore for RoxStore<'d, 'input> {
    type Handle = RoxNode<'d, 'input>;

    fn node(&self, handle: Self::Handle) -> Option<RoxNode<'_, 'input>> {
        eq(handle.node().document(), self.document).then_some(handle)
    }

    fn pin(&mut self, _: Self::Handle, _: PinScope) {}

    fn unpin(&mut self, _: Self::Handle, _: PinScope) {}
}

/// Evaluates the queries of `plan` on the elements of `document` in document order: `open` and
/// `start` on entry of an element, `end` after its descendants, `finish` at the end. An element
/// the evaluator drops is skipped with everything inside it.
///
/// A free function generic over the store `TStore`: as a method of `RoxStore` rustc normalizes the
/// node type under the `for<'n>` of the resolver too early and fails to match it (E0308).
/// `TStore` is in practice always a `RoxStore`, the handle type pins it to `roxmltree`.
pub fn evaluate_rox<'r, 'd, 'input: 'd, TStore, TSink>(
    plan: &QueryPlan,
    document: RoxNode<'d, 'input>,
    store: &mut TStore,
    sink: &mut TSink,
    resolver: Option<&'r Resolver<'r, TStore>>,
) where
    TStore: NodeStore<Handle = RoxNode<'d, 'input>> + 'r,
    TSink: QuerySink<TStore>,
{
    evaluate_rox_with(plan.evaluator(), document, store, sink, resolver);
}

/// Like [`evaluate_rox`] with the pass run by `evaluator`, for one that has an implicit time
/// zone set.
pub fn evaluate_rox_with<'p, 'r, 'd, 'input: 'd, TStore, TSink>(
    mut evaluator: Evaluator<'p, RoxNode<'d, 'input>, TSink::Tag>,
    document: RoxNode<'d, 'input>,
    store: &mut TStore,
    sink: &mut TSink,
    resolver: Option<&'r Resolver<'r, TStore>>,
) where
    TStore: NodeStore<Handle = RoxNode<'d, 'input>> + 'r,
    TSink: QuerySink<TStore>,
{
    let mut current = document.node().first_child();
    while let Some(mut node) = current {
        let entered = RoxNode::new(node)
            .filter(|_| node.is_element())
            .filter(|&element| {
                qname(element).is_some_and(|name| evaluator.open(&name) != Need::Drop)
            });
        if let Some(element) = entered {
            evaluator.start(element, store, sink, resolver);
            if let Some(child) = node.first_child() {
                current = Some(child);
                continue;
            }

            evaluator.end(element, store, sink, resolver);
        }

        current = loop {
            if let Some(sibling) = node.next_sibling() {
                break Some(sibling);
            }

            let Some(parent) = node.parent().filter(|parent| !parent.is_root()) else {
                break None;
            };

            if let Some(element) = RoxNode::new(parent) {
                evaluator.end(element, store, sink, resolver);
            }

            node = parent;
        };
    }

    evaluator.finish(document, store, sink, resolver);
}

/// The expanded name of `element`.
fn qname(element: RoxNode<'_, '_>) -> Option<QName> {
    element.name().map(|name| QName {
        namespace: name.namespace.map(str::to_owned),
        local: name.local.to_owned(),
    })
}
