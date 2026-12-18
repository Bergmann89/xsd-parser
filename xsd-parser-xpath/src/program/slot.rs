//! The result of an accumulator, as the rest program of a streamed test reads it.

use std::collections::HashMap;
use std::slice::from_ref;

use xsd_parser_types::xml::{BuiltInType, Decimal, Integer};

use crate::value::{AtomicType, AtomicValue, EvalError, Number};

use super::{CompareOp, Pass};

/// The value of one accumulator, handed to the evaluation of the rest program through
/// [`DynamicContext::slots`](crate::DynamicContext::slots). An error is a value too: it surfaces
/// only when the rest program reads the slot.
#[derive(Debug, Clone)]
pub(crate) enum SlotValue {
    /// The atomic items of a path aggregate, or the error it ended with.
    Scalar(Scalar),
    /// The aggregates of the candidates of a path by the keys of their predicate.
    Keyed(Box<KeyedValue>),
}

/// The atomic items of an aggregate, or the error it ended with.
pub(crate) type Scalar = Result<Vec<AtomicValue>, EvalError>;

impl SlotValue {
    /// The slot of an accumulator the plan does not know: reading it is an error.
    pub(crate) fn missing() -> Self {
        Self::Scalar(Err(EvalError::new(
            "XPDY0002",
            "the accumulator is not part of the plan",
        )))
    }

    /// The items of the slot, or its error. A keyed slot cannot be read without a key.
    pub(crate) fn scalar_result(&self) -> Result<&[AtomicValue], EvalError> {
        match self {
            Self::Scalar(result) => result.as_ref().map(Vec::as_slice).map_err(Clone::clone),
            Self::Keyed(_) => Err(EvalError::new(
                "XPDY0002",
                "a keyed accumulator needs a key",
            )),
        }
    }

    /// The aggregate for `key`, the atomized key expression of the lookup. A scalar slot cannot
    /// be looked up.
    pub(crate) fn lookup(&self, key: Result<Vec<AtomicValue>, EvalError>, pass: &Pass) -> Scalar {
        match self {
            Self::Keyed(keyed) => keyed.lookup(key, pass),
            Self::Scalar(_) => Err(EvalError::new(
                "XPDY0002",
                "a scalar accumulator cannot be looked up",
            )),
        }
    }
}

/// The finished aggregates of a keyed accumulator: one per key and index, and the errors the
/// comparison of the keys with a lookup value raises for some lookups.
#[derive(Debug, Clone)]
pub(crate) struct KeyedValue {
    /// The type of the keys of the candidates.
    pub(crate) key_type: KeyType,
    /// The aggregates of the candidates by key.
    pub(crate) entries: HashMap<Key, Scalar>,
    /// The aggregate of no candidate, for a key nothing matched.
    pub(crate) nothing: Scalar,
    /// The errors in the order of the candidates that raised them.
    pub(crate) errors: Vec<KeyError>,
    /// Whether any candidate evaluated its predicate: only then an error of the lookup value
    /// is raised.
    pub(crate) candidates: bool,
    /// Whether the keys are evaluated before the lookup value, as in `K eq E`: a first
    /// candidate with several keys fails before the lookup value is evaluated.
    pub(crate) key_first: bool,
    /// Whether the first candidate had several keys.
    pub(crate) first_multi: bool,
}

impl KeyedValue {
    /// The canonical form of a double as an index key: `None` for NaN, which never matches, and
    /// the same bits for both zeros.
    pub(crate) fn canonical(value: f64) -> Option<u64> {
        // Adding positive zero turns -0.0 into 0.0 and leaves every other value alone.
        (!value.is_nan()).then(|| (value + 0.0).to_bits())
    }

    /// The canonical key of a boolean in `before`.
    pub(crate) fn boolean_key(value: bool) -> u64 {
        u64::from(value)
    }

    /// The aggregate a lookup of `key` reads in the rest program, the aggregate of nothing for an
    /// empty key. The lookup fails with the first recorded error that applies to the key, as the
    /// evaluation without accumulators would have failed.
    fn lookup(&self, key: Result<Vec<AtomicValue>, EvalError>, pass: &Pass) -> Scalar {
        let key = match key {
            Ok(key) => key,
            Err(_) if self.key_first && self.first_multi => return Err(EvalError::several_items()),
            Err(error) if self.candidates => return Err(error),
            Err(_) => return self.nothing.clone(),
        };

        let value = match key.as_slice() {
            [] => None,
            [value] => Some(value),
            _ => return Err(EvalError::several_items()),
        };

        let route = value.map(|value| self.route(value));
        let index = route.as_ref().and_then(|route| route.as_ref().ok());
        let comparison_error = route.as_ref().and_then(|route| route.as_ref().err());
        let canonical = match index {
            Some(Index::Double(bits)) => *bits,
            Some(Index::Boolean(value)) => Some(Self::boolean_key(*value)),
            Some(Index::String(_) | Index::Exact(_)) | None => None,
        };

        let failed = self.errors.iter().find_map(|record| {
            let applies = match &record.applies {
                Applies::Any => true,
                Applies::NotString => matches!(index, Some(Index::Double(_) | Index::Boolean(_))),
                Applies::Numeric => matches!(index, Some(Index::Double(_))),
                Applies::Boolean => matches!(index, Some(Index::Boolean(_))),
                Applies::Route => return comparison_error.cloned(),
                Applies::Replay(keys) => {
                    return match CompareOp::Eq.general(keys, value.map_or(&[], from_ref), pass) {
                        Ok(true) => Some(record.error.clone()),
                        Ok(false) => None,
                        Err(error) => Some(error),
                    };
                }
            };

            (applies && !canonical.is_some_and(|key| record.before.contains(&key)))
                .then(|| record.error.clone())
        });

        if let Some(error) = failed {
            return Err(error);
        }

        let found = route
            .and_then(Result::ok)
            .and_then(Index::into_key)
            .and_then(|key| self.entries.get(&key));

        found.unwrap_or(&self.nothing).clone()
    }

    /// The index `value` reads, or the error comparing it with a key raises.
    fn route(&self, value: &AtomicValue) -> Result<Index, EvalError> {
        let untyped = matches!(value, AtomicValue::Untyped(_));

        match (self.key_type, value.text(), value.boolean(), value.number()) {
            (KeyType::Untyped | KeyType::String, Some(text), _, _) => {
                Ok(Index::String(text.to_owned()))
            }
            (KeyType::Untyped | KeyType::Boolean, _, Some(value), _) => Ok(Index::Boolean(value)),
            (KeyType::Boolean, _, _, _) if untyped => {
                match value
                    .cast(AtomicType::BuiltIn(BuiltInType::Boolean))?
                    .boolean()
                {
                    Some(value) => Ok(Index::Boolean(value)),
                    None => Err(self.mismatch(value)),
                }
            }
            (KeyType::Exact, _, _, Some(number @ (Number::Integer(_) | Number::Decimal(_)))) => {
                Key::exact(number)
                    .map(Index::Exact)
                    .ok_or_else(|| self.mismatch(value))
            }
            (KeyType::Exact | KeyType::Double, _, _, _) if untyped => Ok(Self::double_index(
                &value.cast(AtomicType::BuiltIn(BuiltInType::Double))?,
            )),
            (KeyType::Untyped | KeyType::Exact | KeyType::Double, _, _, Some(_)) => {
                Ok(Self::double_index(value))
            }
            _ => Err(self.mismatch(value)),
        }
    }

    /// The index of the canonical double `value` converts to.
    fn double_index(value: &AtomicValue) -> Index {
        Index::Double(value.to_double().and_then(Self::canonical))
    }

    fn mismatch(&self, value: &AtomicValue) -> EvalError {
        EvalError::new(
            "XPTY0004",
            format!(
                "cannot compare a key of type {:?} with {}",
                self.key_type,
                value.atomic_type()
            ),
        )
    }
}

/// A key of a keyed accumulator, by the kind of lookup that reads it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    /// The key text, for untyped and string lookups.
    String(String),
    /// The canonical double, for numeric lookups.
    Double(u64),
    /// An integer, or a decimal without fraction as the integer of the same value, so integers
    /// and decimals that are equal have one key.
    Integer(Integer),
    /// A decimal with a fraction.
    Decimal(Decimal),
    /// The boolean, for boolean lookups.
    Boolean(bool),
}

impl Key {
    /// The key of an integer or a decimal, `None` for a double.
    pub(crate) fn exact(number: Number<'_>) -> Option<Self> {
        match number {
            Number::Integer(value) => Some(Self::Integer(value.clone())),
            Number::Decimal(value) => Some(
                value
                    .to_integer()
                    .map_or(Self::Decimal(*value), Self::Integer),
            ),
            Number::Float(_) | Number::Double(_) => None,
        }
    }
}

/// The type of the keys of a keyed accumulator, which decides how a lookup value is compared
/// with them: node values are untyped, a cast or constructor fixes the type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyType {
    /// `xs:untypedAtomic`, the values of nodes.
    Untyped,
    /// `xs:string`.
    String,
    /// `xs:boolean`.
    Boolean,
    /// `xs:integer` and `xs:decimal`.
    Exact,
    /// `xs:double`.
    Double,
}

impl KeyType {
    /// The key type of values of the atomic type `target`, `None` for a type that is not
    /// indexed: a lookup by such a value keeps its nodes. A derived type has the key type of
    /// its base: the values of `xs:int` are integers and those of `xs:token` are strings.
    pub(crate) fn of(target: AtomicType) -> Option<Self> {
        match target {
            AtomicType::UntypedAtomic => Some(Self::Untyped),
            AtomicType::BuiltIn(BuiltInType::String) => Some(Self::String),
            AtomicType::BuiltIn(BuiltInType::Boolean) => Some(Self::Boolean),
            AtomicType::BuiltIn(BuiltInType::Integer | BuiltInType::Decimal) => Some(Self::Exact),
            AtomicType::BuiltIn(BuiltInType::Double) => Some(Self::Double),
            AtomicType::BuiltIn(built_in) => Self::of(AtomicType::BuiltIn(built_in.base()?)),
        }
    }
}

/// An error a candidate raises when its keys are compared with some lookup values.
#[derive(Debug, Clone)]
pub(crate) struct KeyError {
    /// The error.
    pub(crate) error: EvalError,
    /// The lookups it is raised for.
    pub(crate) applies: Applies,
    /// The canonical keys of the candidate before the failing one: a lookup equal to one of them
    /// decides the comparison before the failure.
    pub(crate) before: Vec<u64>,
}

/// The kinds of lookup values an error applies to.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Applies {
    /// Every lookup.
    Any,
    /// Lookups that are neither strings nor untyped.
    NotString,
    /// Numeric lookups.
    Numeric,
    /// Boolean lookups.
    Boolean,
    /// Lookups that cannot be compared with the keys of the type of the accumulator. The error
    /// is the one the comparison raises, not the one of the record.
    Route,
    /// Lookups that equal one of these keys: the candidate passed the comparison and failed
    /// a conjunct behind it.
    Replay(Vec<AtomicValue>),
}

impl Applies {
    /// Whether an error that applies to `self` is also raised for every lookup `later` applies to.
    pub(crate) fn covers(&self, later: &Applies) -> bool {
        match self {
            Applies::Any => true,
            Applies::NotString => matches!(
                later,
                Applies::NotString | Applies::Numeric | Applies::Boolean
            ),
            Applies::Numeric | Applies::Boolean | Applies::Route => self == later,
            Applies::Replay(_) => false,
        }
    }
}

/// A lookup value reduced to the index it reads.
enum Index {
    /// Text.
    String(String),
    /// Numbers by canonical double, `None` for NaN.
    Double(Option<u64>),
    /// Integers and decimals.
    Exact(Key),
    /// Booleans.
    Boolean(bool),
}

impl Index {
    /// The key of the entry the lookup reads, `None` for NaN, which matches nothing.
    fn into_key(self) -> Option<Key> {
        match self {
            Self::String(text) => Some(Key::String(text)),
            Self::Double(bits) => bits.map(Key::Double),
            Self::Exact(key) => Some(key),
            Self::Boolean(value) => Some(Key::Boolean(value)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boolean_lookup_reads_the_entry_of_its_key() {
        let one = Ok(vec![AtomicValue::from(1)]);
        let nothing = Ok(vec![AtomicValue::from(0)]);
        let keyed = KeyedValue {
            key_type: KeyType::Boolean,
            entries: HashMap::from([(Key::Boolean(true), one.clone())]),
            nothing: nothing.clone(),
            errors: Vec::new(),
            candidates: true,
            key_first: false,
            first_multi: false,
        };

        assert_eq!(lookup(&keyed, true), one);
        assert_eq!(lookup(&keyed, false), nothing);
    }

    #[test]
    fn only_the_types_with_an_index_have_a_key_type() {
        let key_type = |type_| KeyType::of(AtomicType::BuiltIn(type_));

        assert_eq!(
            KeyType::of(AtomicType::UntypedAtomic),
            Some(KeyType::Untyped)
        );
        assert_eq!(key_type(BuiltInType::String), Some(KeyType::String));
        assert_eq!(key_type(BuiltInType::Boolean), Some(KeyType::Boolean));
        assert_eq!(key_type(BuiltInType::Integer), Some(KeyType::Exact));
        assert_eq!(key_type(BuiltInType::Decimal), Some(KeyType::Exact));
        assert_eq!(key_type(BuiltInType::Double), Some(KeyType::Double));
        for type_ in [BuiltInType::Float, BuiltInType::Date, BuiltInType::AnyUri] {
            assert_eq!(key_type(type_), None, "{type_:?}");
        }
        assert_eq!(key_type(BuiltInType::Int), Some(KeyType::Exact));
        assert_eq!(key_type(BuiltInType::UnsignedByte), Some(KeyType::Exact));
        assert_eq!(key_type(BuiltInType::NcName), Some(KeyType::String));
        assert_eq!(key_type(BuiltInType::DateTimeStamp), None);
    }

    fn lookup(keyed: &KeyedValue, value: bool) -> Scalar {
        keyed.lookup(Ok(vec![AtomicValue::from(value)]), &Pass::default())
    }
}
