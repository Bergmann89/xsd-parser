//! Comparison and arithmetic on atomic values.

use std::borrow::Cow;
use std::cmp::Ordering;

use rust_decimal::{prelude::ToPrimitive, Decimal};

use crate::program::ir::{ArithOp, CompareOp};
use crate::value::{AtomicType, AtomicValue, EvalError};

impl CompareOp {
    /// General comparison: true if any pair of `left` and `right` compares true. The pairs are
    /// visited in order and the search stops at the first match, so an error in a later pair is
    /// only raised when no earlier pair matched.
    pub(crate) fn general(
        self,
        left: &[AtomicValue],
        right: &[AtomicValue],
    ) -> Result<bool, EvalError> {
        for l in left {
            for r in right {
                let matched = match (l.text(), r.text()) {
                    (Some(l), Some(r)) => self.holds(Some(l.cmp(r))),
                    _ => {
                        let lhs = l.general_operand(r)?;
                        let rhs = r.general_operand(l)?;

                        self.atomic(&lhs, &rhs)?
                    }
                };

                if matched {
                    return Ok(true);
                }
            }
        }

        Ok(false)
    }

    /// Value comparison of two single atomic values. Untyped values are compared as strings.
    pub(crate) fn value(self, left: &AtomicValue, right: &AtomicValue) -> Result<bool, EvalError> {
        match (left.text(), right.text()) {
            (Some(l), Some(r)) => Ok(self.holds(Some(l.cmp(r)))),
            _ => self.atomic(&left.untyped_as_string(), &right.untyped_as_string()),
        }
    }

    /// The minimum (`Lt`) or maximum (`Gt`) of `values`, whose untyped items are already doubles,
    /// `None` for no values.
    pub(crate) fn extreme(
        self,
        values: Vec<AtomicValue>,
    ) -> Result<Option<AtomicValue>, EvalError> {
        let numeric = values.iter().all(AtomicValue::is_numeric);
        if !numeric
            && !values
                .iter()
                .all(|value| matches!(value, AtomicValue::String(_)))
        {
            return Err(EvalError::new(
                "FORG0006",
                "min and max need values that are all numbers or all strings",
            ));
        }

        if numeric && values.iter().any(AtomicValue::is_nan) {
            return Ok(Some(AtomicValue::Double(f64::NAN)));
        }

        let values = promote_numeric(values)?;

        let mut values = values.into_iter();
        let Some(mut best) = values.next() else {
            return Ok(None);
        };

        for value in values {
            if self.atomic(&value, &best)? {
                best = value;
            }
        }

        Ok(Some(best))
    }

    /// Compares two atomic values of comparable types.
    pub(crate) fn atomic(self, left: &AtomicValue, right: &AtomicValue) -> Result<bool, EvalError> {
        let ordering = match (left, right) {
            (AtomicValue::String(l), AtomicValue::String(r)) => Some(l.cmp(r)),
            (AtomicValue::Boolean(l), AtomicValue::Boolean(r)) => Some(l.cmp(r)),
            (l, r) if l.is_numeric() && r.is_numeric() => l.numeric_cmp(r),
            (l, r) => {
                return Err(EvalError::new(
                    "XPTY0004",
                    format!(
                        "cannot compare {} with {}",
                        l.atomic_type().name(),
                        r.atomic_type().name()
                    ),
                ))
            }
        };

        Ok(self.holds(ordering))
    }

    /// Whether `ordering` satisfies the operator; `None` (NaN) satisfies only `Ne`.
    fn holds(self, ordering: Option<Ordering>) -> bool {
        match self {
            CompareOp::Eq => ordering == Some(Ordering::Equal),
            CompareOp::Ne => ordering != Some(Ordering::Equal),
            CompareOp::Lt => ordering == Some(Ordering::Less),
            CompareOp::Le => matches!(ordering, Some(Ordering::Less | Ordering::Equal)),
            CompareOp::Gt => ordering == Some(Ordering::Greater),
            CompareOp::Ge => matches!(ordering, Some(Ordering::Greater | Ordering::Equal)),
        }
    }
}

impl ArithOp {
    /// The mean of `count` items whose sum is `sum`.
    pub(crate) fn mean(sum: &AtomicValue, count: usize) -> Result<AtomicValue, EvalError> {
        let count = i64::try_from(count).map_err(|_| EvalError::numeric_overflow())?;

        Self::Div.apply(sum, &AtomicValue::Integer(count))
    }

    /// The sum of `values`, `0` for no values.
    pub(crate) fn sum(values: &[AtomicValue]) -> Result<AtomicValue, EvalError> {
        let mut values = values.iter();
        let Some(first) = values.next() else {
            return Ok(AtomicValue::Integer(0));
        };

        let mut total = first.clone();
        for value in values {
            total = Self::Add.apply(&total, value)?;
        }

        Ok(total)
    }

    /// Applies the operator to two numeric values.
    pub(crate) fn apply(
        self,
        left: &AtomicValue,
        right: &AtomicValue,
    ) -> Result<AtomicValue, EvalError> {
        let left = left.numeric_operand()?;
        let right = right.numeric_operand()?;

        match (&left, &right) {
            (AtomicValue::Integer(l), AtomicValue::Integer(r)) => self.integers(*l, *r),
            (AtomicValue::Double(_), _) | (_, AtomicValue::Double(_)) => {
                match (left.to_double(), right.to_double()) {
                    (Some(l), Some(r)) => self.doubles(l, r),
                    _ => Err(EvalError::arithmetic_overflow(
                        "decimal operand is out of range for xs:double",
                    )),
                }
            }
            _ => match (left.to_decimal(), right.to_decimal()) {
                (Some(l), Some(r)) => self.decimals(l, r),
                _ => Err(EvalError::arithmetic_overflow("operand is not a decimal")),
            },
        }
    }

    fn integers(self, left: i64, right: i64) -> Result<AtomicValue, EvalError> {
        let checked = match self {
            ArithOp::Add => left.checked_add(right),
            ArithOp::Sub => left.checked_sub(right),
            ArithOp::Mul => left.checked_mul(right),
            ArithOp::Div => {
                return self.decimals(Decimal::from(left), Decimal::from(right));
            }
            ArithOp::IDiv | ArithOp::Mod if right == 0 => return Err(EvalError::division_by_zero()),
            ArithOp::IDiv => left.checked_div(right),
            // The only overflow is `i64::MIN mod -1`, whose mathematical result is 0.
            ArithOp::Mod => Some(left.checked_rem(right).unwrap_or(0)),
        };

        checked
            .map(AtomicValue::Integer)
            .ok_or_else(|| EvalError::arithmetic_overflow("integer overflow"))
    }

    /// Applies the operator to two decimals, an overflow or a division by zero is an error.
    fn decimals(self, left: Decimal, right: Decimal) -> Result<AtomicValue, EvalError> {
        if right.is_zero() && matches!(self, ArithOp::Div | ArithOp::IDiv | ArithOp::Mod) {
            return Err(EvalError::division_by_zero());
        }

        let checked = match self {
            ArithOp::Add => left.checked_add(right),
            ArithOp::Sub => left.checked_sub(right),
            ArithOp::Mul => left.checked_mul(right),
            ArithOp::Div => left.checked_div(right),
            ArithOp::IDiv => {
                let quotient = left
                    .checked_div(right)
                    .and_then(|quotient| quotient.trunc().to_i64())
                    .ok_or_else(|| {
                        EvalError::arithmetic_overflow("integer division result is out of range")
                    })?;

                return Ok(AtomicValue::Integer(quotient));
            }
            ArithOp::Mod => left.checked_rem(right),
        };

        checked
            .map(AtomicValue::Decimal)
            .ok_or_else(|| EvalError::arithmetic_overflow("decimal overflow"))
    }

    /// Applies the operator to two doubles. Only `idiv` by zero is an error, the other operators follow
    /// IEEE 754.
    fn doubles(self, left: f64, right: f64) -> Result<AtomicValue, EvalError> {
        Ok(AtomicValue::Double(match self {
            ArithOp::Add => left + right,
            ArithOp::Sub => left - right,
            ArithOp::Mul => left * right,
            ArithOp::Div => left / right,
            ArithOp::Mod => left % right,
            ArithOp::IDiv => {
                if right == 0.0 {
                    return Err(EvalError::division_by_zero());
                }

                if !left.is_finite() || right.is_nan() {
                    return Err(EvalError::arithmetic_overflow(
                        "integer division of NaN or infinity",
                    ));
                }

                return AtomicValue::Double(left / right)
                    .cast(AtomicType::Integer)
                    .map_err(|_| {
                        EvalError::arithmetic_overflow("integer division result is out of range")
                    });
            }
        }))
    }
}

impl AtomicValue {
    /// Orders two numeric values, `None` if either is not numeric or one of them is NaN.
    pub(crate) fn numeric_cmp(&self, right: &AtomicValue) -> Option<Ordering> {
        match (self, right) {
            (AtomicValue::Integer(l), AtomicValue::Integer(r)) => Some(l.cmp(r)),
            (AtomicValue::Double(_), _) | (_, AtomicValue::Double(_)) => {
                self.to_double()?.partial_cmp(&right.to_double()?)
            }
            _ => Some(self.to_decimal()?.cmp(&right.to_decimal()?)),
        }
    }

    /// Unary plus: the numeric value itself (untyped values are taken as doubles).
    pub(crate) fn plus(&self) -> Result<AtomicValue, EvalError> {
        self.numeric_operand()
    }

    /// Arithmetic negation of a numeric value (untyped values are taken as doubles).
    pub(crate) fn negate(&self) -> Result<AtomicValue, EvalError> {
        match self.numeric_operand()? {
            AtomicValue::Integer(value) => value
                .checked_neg()
                .map(AtomicValue::Integer)
                .ok_or_else(|| EvalError::arithmetic_overflow("integer overflow")),
            AtomicValue::Decimal(value) => Ok(AtomicValue::Decimal(-value)),
            AtomicValue::Double(value) => Ok(AtomicValue::Double(-value)),
            AtomicValue::String(_) | AtomicValue::Boolean(_) | AtomicValue::UntypedAtomic(_) => {
                Err(EvalError::not_numeric())
            }
        }
    }

    /// The value as a double: exact for doubles, converted for integers and decimals.
    pub(crate) fn to_double(&self) -> Option<f64> {
        match self {
            AtomicValue::Double(value) => Some(*value),
            AtomicValue::Integer(_) | AtomicValue::Decimal(_) => {
                match self.cast(AtomicType::Double) {
                    Ok(AtomicValue::Double(value)) => Some(value),
                    _ => None,
                }
            }
            AtomicValue::String(_) | AtomicValue::Boolean(_) | AtomicValue::UntypedAtomic(_) => {
                None
            }
        }
    }

    /// The value of an integer or decimal as a decimal.
    pub(crate) fn to_decimal(&self) -> Option<Decimal> {
        match self {
            AtomicValue::Integer(value) => Some(Decimal::from(*value)),
            AtomicValue::Decimal(value) => Some(*value),
            AtomicValue::String(_)
            | AtomicValue::Boolean(_)
            | AtomicValue::Double(_)
            | AtomicValue::UntypedAtomic(_) => None,
        }
    }

    /// The numeric value of an item for `sum` and `avg`: untyped values become doubles and
    /// anything else that is not numeric is `FORG0006`.
    pub(crate) fn into_numeric(self) -> Result<AtomicValue, EvalError> {
        match self {
            AtomicValue::UntypedAtomic(_) => self.cast(AtomicType::Double),
            value if value.is_numeric() => Ok(value),
            _ => Err(EvalError::new("FORG0006", "a numeric value was expected")),
        }
    }

    /// Whether the value is a number that is NaN.
    pub(crate) fn is_nan(&self) -> bool {
        self.to_double().is_some_and(f64::is_nan)
    }

    /// Whether the values are equal for `distinct-values`: untyped values compare as strings and
    /// NaN equals NaN.
    pub(crate) fn same_value(&self, other: &AtomicValue) -> bool {
        match (self, other) {
            (
                AtomicValue::String(l) | AtomicValue::UntypedAtomic(l),
                AtomicValue::String(r) | AtomicValue::UntypedAtomic(r),
            ) => l == r,
            (AtomicValue::Boolean(l), AtomicValue::Boolean(r)) => l == r,
            (l, r) if l.is_numeric() && r.is_numeric() => {
                l.numeric_cmp(r) == Some(Ordering::Equal) || (l.is_nan() && r.is_nan())
            }
            _ => false,
        }
    }

    /// The string of a value that compares as a string against untyped values.
    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            AtomicValue::String(text) | AtomicValue::UntypedAtomic(text) => Some(text),
            AtomicValue::Boolean(_)
            | AtomicValue::Integer(_)
            | AtomicValue::Decimal(_)
            | AtomicValue::Double(_) => None,
        }
    }

    fn untyped_as_string(&self) -> Cow<'_, AtomicValue> {
        match self {
            AtomicValue::UntypedAtomic(text) => Cow::Owned(AtomicValue::String(text.clone())),
            other => Cow::Borrowed(other),
        }
    }

    /// Untyped values are taken as doubles, strings and booleans are rejected.
    fn numeric_operand(&self) -> Result<AtomicValue, EvalError> {
        match self {
            AtomicValue::UntypedAtomic(_) => self.cast(AtomicType::Double),
            other if other.is_numeric() => Ok(other.clone()),
            _ => Err(EvalError::not_numeric()),
        }
    }

    /// Converts an untyped operand of a general comparison to the type of the other operand: a
    /// string for strings and untyped values, a double for numbers, the type itself otherwise.
    fn general_operand(&self, other: &AtomicValue) -> Result<Cow<'_, AtomicValue>, EvalError> {
        let AtomicValue::UntypedAtomic(text) = self else {
            return Ok(Cow::Borrowed(self));
        };

        Ok(Cow::Owned(match other {
            AtomicValue::UntypedAtomic(_) | AtomicValue::String(_) => {
                AtomicValue::String(text.clone())
            }
            other if other.is_numeric() => self.cast(AtomicType::Double)?,
            other => self.cast(other.atomic_type())?,
        }))
    }
}

/// Converts numbers to their common type: `xs:double` if any is one, else `xs:decimal` if any is
/// one. Strings are returned unchanged.
fn promote_numeric(values: Vec<AtomicValue>) -> Result<Vec<AtomicValue>, EvalError> {
    let Some(target) = [AtomicType::Double, AtomicType::Decimal]
        .into_iter()
        .find(|&target| values.iter().any(|value| value.atomic_type() == target))
    else {
        return Ok(values);
    };

    values.into_iter().map(|value| value.cast(target)).collect()
}
