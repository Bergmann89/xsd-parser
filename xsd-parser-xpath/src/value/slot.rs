//! The result of an accumulator, as the rest program of a streamed test reads it.

use super::{AtomicValue, EvalError};

/// The value of one accumulator, handed to the evaluation of the rest program through
/// [`DynamicContext::slots`](crate::DynamicContext::slots). An error is a value too: it surfaces
/// only when the rest program reads the slot.
#[derive(Debug, Clone)]
pub struct SlotValue(SlotInner);

/// The kinds of slot values.
#[derive(Debug, Clone)]
enum SlotInner {
    /// The atomic items of a path aggregate, or the error it ended with.
    Scalar(Result<Vec<AtomicValue>, EvalError>),
}

impl SlotValue {
    /// A slot holding `result`.
    pub(crate) fn scalar(result: Result<Vec<AtomicValue>, EvalError>) -> Self {
        Self(SlotInner::Scalar(result))
    }

    /// The items of the slot, or its error.
    pub(crate) fn scalar_result(&self) -> Result<&[AtomicValue], &EvalError> {
        let SlotInner::Scalar(result) = &self.0;

        result.as_ref().map(Vec::as_slice)
    }
}
