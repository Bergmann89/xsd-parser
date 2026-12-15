//! The accumulator results a streamed program reads from its dynamic context.

use crate::program::SlotValue;

use super::DynamicContext;

impl<N> DynamicContext<'_, N> {
    /// Sets the accumulator results the rest program of a streamed test reads: slot `n` is
    /// `slots[n]`.
    #[must_use]
    pub(crate) fn slots(mut self, slots: Vec<SlotValue>) -> Self {
        self.slots = slots;

        self
    }

    pub(crate) fn slot(&self, index: usize) -> Option<&SlotValue> {
        self.slots.get(index)
    }

    /// The same context with `node` as the context item.
    pub(crate) fn with_node(&self, node: N) -> Self
    where
        N: Clone,
    {
        Self {
            node,
            variables: self.variables.clone(),
            globals: self.globals.clone(),
            resolver: self.resolver,
            slots: self.slots.clone(),
        }
    }
}
