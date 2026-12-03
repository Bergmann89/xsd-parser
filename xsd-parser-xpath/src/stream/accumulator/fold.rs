//! The state of one accumulator instance and the order its errors win in.

use crate::value::{AtomicValue, EvalError, SlotValue};

use super::FoldKind;

/// The state of one accumulator instance.
#[derive(Debug)]
pub(super) enum Fold {
    /// The number of items so far.
    Count {
        /// The items seen.
        items: usize,
        /// The error that wins, if any.
        error: Staged,
    },
    /// Whether an item was seen.
    Exists {
        /// Whether an item was seen.
        seen: bool,
        /// The error that wins, if any.
        error: Staged,
    },
}

impl Fold {
    /// The state of an instance that has seen nothing.
    pub(super) fn new(kind: &FoldKind) -> Self {
        match kind {
            FoldKind::Count => Self::Count {
                items: 0,
                error: Staged::default(),
            },
            FoldKind::Exists => Self::Exists {
                seen: false,
                error: Staged::default(),
            },
        }
    }

    /// Folds `items` items of one candidate.
    pub(super) fn add(&mut self, items: usize) {
        match self {
            Self::Count { items: total, .. } => *total = total.saturating_add(items),
            Self::Exists { seen, .. } => *seen |= items > 0,
        }
    }

    /// Records that a candidate failed in `stage`.
    pub(super) fn fail(&mut self, stage: Stage, error: EvalError) {
        match self {
            Self::Count { error: staged, .. } | Self::Exists { error: staged, .. } => {
                staged.record(stage, error);
            }
        }
    }

    /// The result of the instance.
    pub(super) fn finish(self) -> SlotValue {
        let (value, error) = match self {
            Self::Count { items, error } => (
                i64::try_from(items)
                    .map(AtomicValue::Integer)
                    .map_err(|_| EvalError::numeric_overflow()),
                error,
            ),
            Self::Exists { seen, error } => (Ok(AtomicValue::Boolean(seen)), error),
        };

        SlotValue::scalar(match error.0 {
            Some((_, error)) => Err(error),
            None => value.map(|value| vec![value]),
        })
    }
}

/// The stage of the evaluation an error belongs to. The evaluator materialises a path stage by
/// stage, so an error of an earlier stage wins over every error of a later one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Stage {
    /// The per-candidate value program.
    Value,
}

/// The error of an instance: the one of the earliest stage, the first in document order within
/// a stage.
#[derive(Debug, Default)]
pub(super) struct Staged(Option<(Stage, EvalError)>);

impl Staged {
    /// Keeps `error` if it is the first or of a strictly earlier stage than the one kept.
    fn record(&mut self, stage: Stage, error: EvalError) {
        if self.0.as_ref().is_none_or(|(kept, _)| stage < *kept) {
            self.0 = Some((stage, error));
        }
    }
}
