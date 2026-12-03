//! The state of one accumulator instance and the order its errors win in.

use crate::program::{extreme_of, is_nan, numeric_value, same_value, ArithOp, CompareOp};
use crate::value::{AtomicType, AtomicValue, EvalError, Scalar};

use super::FoldKind;

/// What one candidate contributes to a fold.
#[derive(Debug, Clone)]
pub(super) enum Items {
    /// The number of items, for `count` and `exists`.
    Len(usize),
    /// The atomized items, for every fold that looks at values.
    Atoms(Vec<AtomicValue>),
    /// Whether the candidate decides a `some` or `every`.
    Decisive(bool),
}

impl Items {
    fn len(&self) -> usize {
        match self {
            Self::Len(len) => *len,
            Self::Atoms(atoms) => atoms.len(),
            Self::Decisive(_) => 0,
        }
    }

    fn atoms(&self) -> &[AtomicValue] {
        match self {
            Self::Atoms(atoms) => atoms,
            Self::Len(_) | Self::Decisive(_) => &[],
        }
    }

    fn decisive(&self) -> bool {
        matches!(self, Self::Decisive(true))
    }
}

/// An error of one candidate and the stage it belongs to.
#[derive(Debug, Clone)]
pub(super) struct Failure {
    /// The stage of the evaluation the error came from.
    pub(super) stage: Stage,
    /// The error.
    pub(super) error: EvalError,
}

/// What one candidate contributes: its items or the error it ended with.
pub(super) type Outcome = Result<Items, Failure>;

/// The stage of the evaluation an error belongs to. The evaluator materialises a path stage by
/// stage, so an error of an earlier stage wins over every error of a later one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Stage {
    /// The predicate of a candidate.
    Filter,
    /// The per-candidate value program.
    Value,
    /// The conversion of the items of an aggregate.
    Convert,
    /// The folding of the items.
    Combine,
}

/// The error of an instance: the one of the earliest stage, the first in document order within
/// a stage.
#[derive(Debug, Default)]
pub(super) struct Staged(Option<(Stage, EvalError)>);

impl Staged {
    /// Keeps `error` if it is the first or of a strictly earlier stage than the one kept.
    pub(super) fn record(&mut self, stage: Stage, error: EvalError) {
        if self.0.as_ref().is_none_or(|(kept, _)| stage < *kept) {
            self.0 = Some((stage, error));
        }
    }

    fn into_error(self) -> Option<EvalError> {
        self.0.map(|(_, error)| error)
    }
}

/// The state of one accumulator instance.
#[derive(Debug)]
pub(super) struct Fold {
    /// What has been folded.
    state: State,
    /// The error that wins, if any.
    error: Staged,
}

/// What a fold has folded so far.
#[derive(Debug)]
enum State {
    /// The number of items.
    Count(usize),
    /// Whether there is an item.
    Exists(bool),
    /// The sum of the items.
    Sum(Total),
    /// The sum and the number of the items.
    Avg(Total, usize),
    /// The best value per atomic type, in the order the types appeared.
    Extreme {
        /// `Lt` for the minimum, `Gt` for the maximum.
        op: CompareOp,
        /// One representative per type.
        reps: Vec<AtomicValue>,
        /// Whether a NaN was seen.
        nan: bool,
    },
    /// The values by first appearance, for the fold that runs on them at the end.
    Distinct {
        /// The values seen.
        seen: Vec<AtomicValue>,
        /// The fold the distinct values go into.
        inner: FoldKind,
    },
    /// The first item and whether there were more.
    Single {
        /// The first item.
        first: Option<AtomicValue>,
        /// Whether there was a second item.
        more: bool,
    },
    /// `some` (`every` false) or `every`: stops at the first decisive candidate or error.
    Decide {
        /// Whether the quantifier is `every`.
        every: bool,
        /// Whether a decisive candidate was found.
        decided: bool,
        /// Whether later candidates are masked.
        stopped: bool,
    },
}

/// A running sum.
#[derive(Debug, Default)]
struct Total {
    /// The sum so far, `None` before the first item.
    value: Option<AtomicValue>,
    /// Whether the sum failed, later items are only converted.
    stopped: bool,
}

impl Fold {
    /// The state of an instance that has seen nothing.
    pub(super) fn new(kind: &FoldKind) -> Self {
        let state = match kind {
            FoldKind::Count => State::Count(0),
            FoldKind::Exists => State::Exists(false),
            FoldKind::Sum => State::Sum(Total::default()),
            FoldKind::Avg => State::Avg(Total::default(), 0),
            FoldKind::Min | FoldKind::Max => State::Extreme {
                op: if matches!(kind, FoldKind::Min) {
                    CompareOp::Lt
                } else {
                    CompareOp::Gt
                },
                reps: Vec::new(),
                nan: false,
            },
            FoldKind::Distinct(inner) => State::Distinct {
                seen: Vec::new(),
                inner: (**inner).clone(),
            },
            FoldKind::Single => State::Single {
                first: None,
                more: false,
            },
            FoldKind::Any | FoldKind::All => State::Decide {
                every: matches!(kind, FoldKind::All),
                decided: false,
                stopped: false,
            },
        };

        Self {
            state,
            error: Staged::default(),
        }
    }

    /// Folds what one candidate contributes.
    pub(super) fn add(&mut self, outcome: &Outcome) {
        match outcome {
            Ok(items) => self.add_items(items),
            Err(Failure { stage, error }) => self.fail(*stage, error.clone()),
        }
    }

    fn add_items(&mut self, items: &Items) {
        let Self { state, error } = self;
        match state {
            State::Count(count) => *count = count.saturating_add(items.len()),
            State::Exists(seen) => *seen |= items.len() > 0,
            State::Sum(total) => {
                for item in items.atoms() {
                    total.add(item, error);
                }
            }
            State::Avg(total, count) => {
                for item in items.atoms() {
                    total.add(item, error);
                    *count = count.saturating_add(1);
                }
            }
            State::Extreme { op, reps, nan } => {
                for item in items.atoms() {
                    extend_extreme(*op, reps, nan, item, error);
                }
            }
            State::Distinct { seen, .. } => {
                for item in items.atoms() {
                    if !seen.iter().any(|kept| same_value(kept, item)) {
                        seen.push(item.clone());
                    }
                }
            }
            State::Single { first, more } => {
                for item in items.atoms() {
                    if first.is_none() {
                        *first = Some(item.clone());
                    } else {
                        *more = true;
                    }
                }
            }
            State::Decide {
                decided, stopped, ..
            } => {
                if !*stopped && items.decisive() {
                    *decided = true;
                    *stopped = true;
                }
            }
        }
    }

    /// Records that a candidate failed in `stage`. A failing decision of `some` or `every`
    /// ends the fold, later decisions are masked.
    pub(super) fn fail(&mut self, stage: Stage, error: EvalError) {
        if let State::Decide { stopped, .. } = &mut self.state {
            if stage == Stage::Combine {
                if *stopped {
                    return;
                }
                *stopped = true;
            }
        }
        self.error.record(stage, error);
    }

    /// The result of the instance.
    pub(super) fn finish(self) -> Scalar {
        let Self { state, error } = self;
        if let Some(error) = error.into_error() {
            return Err(error);
        }

        match state {
            State::Count(count) => i64::try_from(count)
                .map_err(|_| EvalError::numeric_overflow())
                .map(|count| vec![AtomicValue::Integer(count)]),
            State::Exists(seen) => Ok(vec![AtomicValue::Boolean(seen)]),
            State::Sum(total) => Ok(vec![total.value.unwrap_or(AtomicValue::Integer(0))]),
            State::Avg(total, count) => average(total, count),
            State::Extreme { op, mut reps, nan } => {
                if nan {
                    reps.push(AtomicValue::Double(f64::NAN));
                }

                extreme_of(reps, op).map(|best| best.into_iter().collect())
            }
            State::Distinct { seen, inner } => {
                let mut inner = Self::new(&inner);
                inner.add_items(&Items::Atoms(seen));

                inner.finish()
            }
            State::Single { first, more } => {
                if more {
                    return Err(EvalError::new(
                        "XPTY0004",
                        "a single item was expected, found a sequence of several",
                    ));
                }

                Ok(first.into_iter().collect())
            }
            State::Decide { every, decided, .. } => {
                Ok(vec![AtomicValue::Boolean(decided != every)])
            }
        }
    }
}

impl Total {
    /// Adds `item`: a conversion error is recorded at its stage, a failing addition ends the
    /// sum.
    fn add(&mut self, item: &AtomicValue, error: &mut Staged) {
        let value = match numeric_value(item.clone()) {
            Ok(value) => value,
            Err(failure) => return error.record(Stage::Convert, failure),
        };
        if self.stopped {
            return;
        }
        self.value = match self.value.take() {
            None => Some(value),
            Some(total) => match ArithOp::Add.apply(&total, &value) {
                Ok(sum) => Some(sum),
                Err(failure) => {
                    error.record(Stage::Combine, failure);
                    self.stopped = true;

                    Some(total)
                }
            },
        };
    }
}

/// `sum div count`, nothing for no items.
fn average(total: Total, count: usize) -> Scalar {
    let Some(sum) = total.value else {
        return Ok(Vec::new());
    };
    let count = i64::try_from(count).map_err(|_| EvalError::numeric_overflow())?;

    ArithOp::Div
        .apply(&sum, &AtomicValue::Integer(count))
        .map(|average| vec![average])
}

/// Keeps the best value of the type of `item` in `reps`, and remembers a NaN.
fn extend_extreme(
    op: CompareOp,
    reps: &mut Vec<AtomicValue>,
    nan: &mut bool,
    item: &AtomicValue,
    error: &mut Staged,
) {
    let value = match item {
        AtomicValue::UntypedAtomic(_) => match item.cast(AtomicType::Double) {
            Ok(value) => value,
            Err(failure) => return error.record(Stage::Convert, failure),
        },
        other => other.clone(),
    };
    if is_nan(&value) {
        *nan = true;

        return;
    }
    match reps
        .iter_mut()
        .find(|rep| rep.atomic_type() == value.atomic_type())
    {
        Some(rep) => match op.atomic(&value, rep) {
            Ok(true) => *rep = value,
            Ok(false) => {}
            Err(failure) => error.record(Stage::Combine, failure),
        },
        None => reps.push(value),
    }
}
