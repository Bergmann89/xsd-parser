//! The accumulator results a streamed program reads from its dynamic context.

use std::sync::Arc;

use crate::program::SlotValue;

use super::DynamicContext;

impl<TNode> DynamicContext<'_, TNode> {
    /// Sets the accumulator results the rest program of a streamed test reads: slot `n` is
    /// `slots[n]`.
    #[must_use]
    pub(crate) fn slots(mut self, slots: Vec<SlotValue>) -> Self {
        self.slots = slots.into();

        self
    }

    pub(crate) fn slot(&self, index: usize) -> Option<&SlotValue> {
        self.slots.get(index)
    }

    /// The same context with `node` as the context item.
    pub(crate) fn with_node(&self, node: TNode) -> Self {
        Self {
            node,
            variables: Arc::clone(&self.variables),
            globals: Arc::clone(&self.globals),
            resolver: self.resolver,
            slots: Arc::clone(&self.slots),
        }
    }
}
