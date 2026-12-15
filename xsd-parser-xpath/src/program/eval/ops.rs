//! Comparison and arithmetic on atomic values.

use std::borrow::Cow;
use std::cmp::Ordering;

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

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
                let matched = match (text(l), text(r)) {
                    (Some(l), Some(r)) => self.holds(Some(l.cmp(r))),
                    _ => {
                        let (lhs, rhs) = (general_operand(l, r)?, general_operand(r, l)?);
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
        match (text(left), text(right)) {
            (Some(l), Some(r)) => Ok(self.holds(Some(l.cmp(r)))),
            _ => self.atomic(&untyped_as_string(left), &untyped_as_string(right)),
        }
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

    /// Applies the operator to two numeric values.
    pub(crate) fn apply(
        self,
        left: &AtomicValue,
        right: &AtomicValue,
    ) -> Result<AtomicValue, EvalError> {
        let (left, right) = (numeric_operand(left)?, numeric_operand(right)?);

        match (&left, &right) {
            (AtomicValue::Integer(l), AtomicValue::Integer(r)) => integer_arithmetic(self, *l, *r),
            (AtomicValue::Double(_), _) | (_, AtomicValue::Double(_)) => {
                match (left.to_double(), right.to_double()) {
                    (Some(l), Some(r)) => double_arithmetic(self, l, r),
                    _ => Err(EvalError::arithmetic_overflow(
                        "decimal operand is out of range for xs:double",
                    )),
                }
            }
            _ => match (left.to_decimal(), right.to_decimal()) {
                (Some(l), Some(r)) => decimal_arithmetic(self, l, r),
                _ => Err(EvalError::arithmetic_overflow("operand is not a decimal")),
            },
        }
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
        numeric_operand(self)
    }

    /// Arithmetic negation of a numeric value (untyped values are taken as doubles).
    pub(crate) fn negate(&self) -> Result<AtomicValue, EvalError> {
        match numeric_operand(self)? {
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
}

/// Converts an untyped operand of a general comparison to the type of the other operand: a
/// string for strings and untyped values, a double for numbers, the type itself otherwise.
fn general_operand<'v>(
    value: &'v AtomicValue,
    other: &AtomicValue,
) -> Result<Cow<'v, AtomicValue>, EvalError> {
    let AtomicValue::UntypedAtomic(text) = value else {
        return Ok(Cow::Borrowed(value));
    };

    Ok(Cow::Owned(match other {
        AtomicValue::UntypedAtomic(_) | AtomicValue::String(_) => AtomicValue::String(text.clone()),
        other if other.is_numeric() => value.cast(AtomicType::Double)?,
        other => value.cast(other.atomic_type())?,
    }))
}

/// The string of a value that compares as a string against untyped values.
pub(crate) fn text(value: &AtomicValue) -> Option<&str> {
    match value {
        AtomicValue::String(text) | AtomicValue::UntypedAtomic(text) => Some(text),
        _ => None,
    }
}

fn untyped_as_string(value: &AtomicValue) -> Cow<'_, AtomicValue> {
    match value {
        AtomicValue::UntypedAtomic(text) => Cow::Owned(AtomicValue::String(text.clone())),
        other => Cow::Borrowed(other),
    }
}

/// Untyped values are taken as doubles, strings and booleans are rejected.
fn numeric_operand(value: &AtomicValue) -> Result<AtomicValue, EvalError> {
    match value {
        AtomicValue::UntypedAtomic(_) => value.cast(AtomicType::Double),
        other if other.is_numeric() => Ok(other.clone()),
        _ => Err(EvalError::not_numeric()),
    }
}

fn integer_arithmetic(op: ArithOp, left: i64, right: i64) -> Result<AtomicValue, EvalError> {
    let checked = match op {
        ArithOp::Add => left.checked_add(right),
        ArithOp::Sub => left.checked_sub(right),
        ArithOp::Mul => left.checked_mul(right),
        ArithOp::Div => {
            return decimal_arithmetic(op, Decimal::from(left), Decimal::from(right));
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

fn decimal_arithmetic(
    op: ArithOp,
    left: Decimal,
    right: Decimal,
) -> Result<AtomicValue, EvalError> {
    if right.is_zero() && matches!(op, ArithOp::Div | ArithOp::IDiv | ArithOp::Mod) {
        return Err(EvalError::division_by_zero());
    }
    let checked = match op {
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

#[allow(
    clippy::float_cmp,
    reason = "the divisor is compared with zero, which is exact in IEEE arithmetic"
)]
fn double_arithmetic(op: ArithOp, left: f64, right: f64) -> Result<AtomicValue, EvalError> {
    Ok(AtomicValue::Double(match op {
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
