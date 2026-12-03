//! Keyed accumulators: the aggregates of the candidates of a path by the keys of their
//! predicate, for `agg(path[K = E]/value)` where `E` is known outside the stream.

use std::collections::HashMap;
use std::hash::Hash;

use rust_decimal::Decimal;

use crate::value::{
    multiple_keys, Applies, AtomicType, AtomicValue, EvalError, KeyError, KeyType, KeyedValue,
    SlotValue,
};

use super::fold::{Fold, Outcome};
use super::{FoldKind, Key};

/// What the conjuncts of a predicate behind the key comparison make of a candidate.
#[derive(Debug, Clone)]
pub(super) enum After {
    /// They hold: the candidate is folded.
    Holds,
    /// One is false: the candidate is not folded.
    Fails,
    /// One fails with an error, which is raised for the lookups the keys of the candidate equal.
    Raises(EvalError),
}

/// The state of one instance of a keyed accumulator: a fold per key and per way the keys are
/// compared with a lookup value.
#[derive(Debug)]
pub(super) struct KeyedFold {
    /// The fold every key starts with.
    kind: FoldKind,
    /// The type of the keys.
    key_type: KeyType,
    /// Whether the predicate is a value comparison (`eq`).
    value_comparison: bool,
    /// Whether the keys are evaluated before the lookup value.
    key_first: bool,
    /// The folds by key text, for untyped and string lookups.
    by_string: HashMap<String, Fold>,
    /// The folds by canonical double.
    by_double: HashMap<u64, Fold>,
    /// The folds by integer or decimal.
    by_decimal: HashMap<Decimal, Fold>,
    /// The folds by boolean.
    by_boolean: [Option<Fold>; 2],
    /// The errors in the order of the candidates.
    errors: Vec<KeyError>,
    /// Whether any candidate was seen.
    candidates: bool,
    /// Whether the first candidate had several keys.
    first_multi: Option<bool>,
}

impl KeyedFold {
    /// The state of an instance that has seen nothing.
    pub(super) fn new(kind: &FoldKind, key: &Key) -> Self {
        Self {
            kind: kind.clone(),
            key_type: key.key_type,
            value_comparison: key.value_comparison,
            key_first: key.value_comparison && key.key_first,
            by_string: HashMap::new(),
            by_double: HashMap::new(),
            by_decimal: HashMap::new(),
            by_boolean: [None, None],
            errors: Vec::new(),
            candidates: false,
            first_multi: None,
        }
    }

    /// Folds one candidate with the atomized `keys` of its predicate into the folds of its
    /// keys, unless a conjunct behind the comparison of `after` keeps it out.
    pub(super) fn absorb(
        &mut self,
        keys: &Result<Vec<AtomicValue>, EvalError>,
        outcome: &Outcome,
        after: &After,
    ) {
        self.candidates = true;
        let keys = match keys {
            Ok(keys) => keys,
            Err(error) => {
                return self.record(KeyError {
                    error: error.clone(),
                    applies: Applies::Any,
                    before: Vec::new(),
                });
            }
        };
        self.first_multi.get_or_insert(keys.len() > 1);
        let mut texts: Vec<String> = Vec::new();
        for key in keys {
            let text = key.to_string();
            if !texts.contains(&text) {
                texts.push(text);
            }
        }

        if self.value_comparison {
            match keys.len() {
                0 => {}
                1 => {
                    self.record(KeyError {
                        error: EvalError::new("XPTY0004", "cannot compare a string with a number"),
                        applies: Applies::NotString,
                        before: Vec::new(),
                    });
                    self.add_strings(texts, Some(outcome));
                }
                _ => self.record(KeyError {
                    error: multiple_keys(),
                    applies: Applies::Any,
                    before: Vec::new(),
                }),
            }

            return;
        }
        if keys.is_empty() {
            return;
        }
        if self.key_type != KeyType::Untyped {
            self.record(KeyError {
                error: EvalError::new("XPTY0004", "a key and a lookup value are not comparable"),
                applies: Applies::Route,
                before: Vec::new(),
            });
        }
        let outcome = match after {
            After::Holds => Some(outcome),
            After::Fails => None,
            After::Raises(error) => {
                self.errors.push(KeyError {
                    error: error.clone(),
                    applies: Applies::Replay(keys.clone()),
                    before: Vec::new(),
                });

                None
            }
        };
        match self.key_type {
            KeyType::Untyped => {
                self.add_strings(texts, outcome);
                self.add_doubles(keys, outcome);
                self.add_booleans(keys, outcome);
            }
            KeyType::String => self.add_strings(texts, outcome),
            KeyType::Boolean => self.add_booleans(keys, outcome),
            KeyType::Exact => {
                self.add_exacts(keys, outcome);
                self.add_doubles(keys, outcome);
            }
            KeyType::Double => self.add_doubles(keys, outcome),
        }
    }

    /// The finished aggregates.
    pub(super) fn finish(self) -> SlotValue {
        let finish = |fold: Fold| fold.finish();

        SlotValue::keyed(KeyedValue {
            key_type: self.key_type,
            by_string: self
                .by_string
                .into_iter()
                .map(|(key, fold)| (key, finish(fold)))
                .collect(),
            by_double: self
                .by_double
                .into_iter()
                .map(|(key, fold)| (key, finish(fold)))
                .collect(),
            by_decimal: self
                .by_decimal
                .into_iter()
                .map(|(key, fold)| (key, finish(fold)))
                .collect(),
            by_boolean: self.by_boolean.map(|fold| fold.map(finish)),
            nothing: Fold::new(&self.kind).finish(),
            errors: self.errors,
            candidates: self.candidates,
            key_first: self.key_first,
            first_multi: self.first_multi.unwrap_or(false),
        })
    }

    fn add_strings(&mut self, texts: Vec<String>, outcome: Option<&Outcome>) {
        for text in texts {
            fold_into(&mut self.by_string, text, &self.kind, outcome);
        }
    }

    /// Folds into every distinct integer or decimal of the keys.
    fn add_exacts(&mut self, keys: &[AtomicValue], outcome: Option<&Outcome>) {
        let mut seen = Vec::new();
        for value in keys.iter().filter_map(KeyedValue::exact) {
            if !seen.contains(&value) {
                seen.push(value);
                fold_into(&mut self.by_decimal, value, &self.kind, outcome);
            }
        }
    }

    /// Folds into every distinct double the keys cast to; the first key that does not cast is an
    /// error for the numeric lookups that no earlier key of the candidate equals.
    fn add_doubles(&mut self, keys: &[AtomicValue], outcome: Option<&Outcome>) {
        let mut before = Vec::new();
        for key in keys {
            match key.cast(AtomicType::Double).map(|value| value.to_double()) {
                Ok(Some(value)) => {
                    let Some(bits) = KeyedValue::canonical(value) else {
                        continue;
                    };
                    if !before.contains(&bits) {
                        before.push(bits);
                        fold_into(&mut self.by_double, bits, &self.kind, outcome);
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    return self.record(KeyError {
                        error,
                        applies: Applies::Numeric,
                        before,
                    });
                }
            }
        }
    }

    /// Like [`add_doubles`](Self::add_doubles) for the lookups with a boolean.
    fn add_booleans(&mut self, keys: &[AtomicValue], outcome: Option<&Outcome>) {
        let mut before = Vec::new();
        for key in keys {
            match key.cast(AtomicType::Boolean) {
                Ok(AtomicValue::Boolean(value)) => {
                    let key = KeyedValue::boolean_key(value);
                    if !before.contains(&key) {
                        before.push(key);
                        if let (Some(slot), Some(outcome)) =
                            (self.by_boolean.get_mut(usize::from(value)), outcome)
                        {
                            slot.get_or_insert_with(|| Fold::new(&self.kind))
                                .add(outcome);
                        }
                    }
                }
                Ok(_) => {}
                Err(error) => {
                    return self.record(KeyError {
                        error,
                        applies: Applies::Boolean,
                        before,
                    });
                }
            }
        }
    }

    /// Notes an error unless an earlier one applies to the same lookups for every key.
    fn record(&mut self, record: KeyError) {
        let covered = self
            .errors
            .iter()
            .any(|kept| kept.before.is_empty() && covers(&kept.applies, &record.applies));
        if !covered {
            self.errors.push(record);
        }
    }
}

/// Whether an error that applies to `earlier` is also raised for every lookup `later` applies
/// to.
fn covers(earlier: &Applies, later: &Applies) -> bool {
    match earlier {
        Applies::Any => true,
        Applies::NotString => matches!(
            later,
            Applies::NotString | Applies::Numeric | Applies::Boolean
        ),
        Applies::Numeric | Applies::Boolean | Applies::Route => earlier == later,
        Applies::Replay(_) => false,
    }
}

fn fold_into<K>(folds: &mut HashMap<K, Fold>, key: K, kind: &FoldKind, outcome: Option<&Outcome>)
where
    K: Hash + Eq,
{
    if let Some(outcome) = outcome {
        folds
            .entry(key)
            .or_insert_with(|| Fold::new(kind))
            .add(outcome);
    }
}
