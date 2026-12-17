//! Arithmetic on dates, times and durations.

use xsd_parser_types::xml::{
    BuiltInType, DateTime, DateTimeKind, Decimal, Duration, OperationError,
};

use crate::program::ir::ArithOp;
use crate::program::Pass;
use crate::value::{AtomicType, AtomicValue, EvalError, Number};

impl ArithOp {
    /// Applies the operator if an operand is a date, a time or a duration, `None` for any other
    /// pair. A pair of such values that has no operator is `XPTY0004`.
    pub(super) fn temporal(
        self,
        left: &AtomicValue,
        right: &AtomicValue,
        pass: &Pass,
    ) -> Result<Option<AtomicValue>, EvalError> {
        let result = match (
            left.date_time(),
            left.duration(),
            right.date_time(),
            right.duration(),
        ) {
            (Some(l), _, Some(r), _) => self.between_dates(l, r, pass),
            (Some(date), _, _, Some(duration)) => {
                self.shift(date, duration, right, self == ArithOp::Sub)
            }
            (_, Some(duration), Some(date), _) if self == ArithOp::Add => {
                self.shift(date, duration, left, false)
            }
            (_, Some(l), _, Some(r)) => self.between_durations(l, r, left, right),
            (_, Some(duration), _, _) => self.scale(duration, left, right),
            (_, _, _, Some(duration)) if self == ArithOp::Mul => self.scale(duration, right, left),
            (None, None, None, None) => return Ok(None),
            _ => Err(Self::no_operator(left, right)),
        };

        result.map(Some)
    }

    fn between_dates(
        self,
        left: &DateTime,
        right: &DateTime,
        pass: &Pass,
    ) -> Result<AtomicValue, EvalError> {
        if self != ArithOp::Sub {
            return Err(EvalError::new(
                "XPTY0004",
                "dates and times can only be subtracted",
            ));
        }

        let duration = left
            .duration_since(right, pass.implicit_offset())
            .map_err(date_error)?;

        AtomicValue::of_duration(&duration, BuiltInType::DayTimeDuration)
    }

    /// `date + duration`, `duration + date` and `date - duration`. A `time` takes a day-time
    /// duration only.
    fn shift(
        self,
        date: &DateTime,
        duration: &Duration,
        duration_value: &AtomicValue,
        subtract: bool,
    ) -> Result<AtomicValue, EvalError> {
        let target = duration_target(duration_value);
        let kind = date.kind();
        let supported = matches!(self, ArithOp::Add | ArithOp::Sub)
            && match kind {
                DateTimeKind::DateTime | DateTimeKind::Date => target.is_some(),
                DateTimeKind::Time => target == Some(BuiltInType::DayTimeDuration),
                _ => false,
            };
        if !supported {
            return Err(EvalError::new(
                "XPTY0004",
                format!(
                    "there is no operator between a {kind:?} value and {}",
                    duration_value.atomic_type()
                ),
            ));
        }

        let moved = if subtract {
            date.checked_sub(duration)
        } else {
            date.checked_add(duration)
        };

        Ok(AtomicValue::from(moved.map_err(date_error)?))
    }

    fn between_durations(
        self,
        left: &Duration,
        right: &Duration,
        left_value: &AtomicValue,
        right_value: &AtomicValue,
    ) -> Result<AtomicValue, EvalError> {
        let target = duration_target(left_value)
            .filter(|_| left_value.atomic_type() == right_value.atomic_type())
            .ok_or_else(|| Self::no_operator(left_value, right_value))?;
        let result = match self {
            ArithOp::Add => left.checked_add(right),
            ArithOp::Sub => left.checked_sub(right),
            ArithOp::Div => return Self::ratio(left, right, target),
            ArithOp::Mul | ArithOp::IDiv | ArithOp::Mod => {
                return Err(Self::no_operator(left_value, right_value));
            }
        };

        AtomicValue::of_duration(&result.map_err(duration_error)?, target)
    }

    /// `duration div duration` as a decimal, in months or in nanoseconds.
    fn ratio(
        left: &Duration,
        right: &Duration,
        target: BuiltInType,
    ) -> Result<AtomicValue, EvalError> {
        let parts = |duration: &Duration| {
            if target == BuiltInType::YearMonthDuration {
                Ok(Decimal::from(duration.months()))
            } else {
                Decimal::from(duration.seconds())
                    .checked_mul(&Decimal::from(1_000_000_000))
                    .and_then(|seconds| {
                        seconds.checked_add(&Decimal::from(i64::from(duration.nanoseconds())))
                    })
            }
        };
        let dividend = parts(left).map_err(duration_error)?;
        let divisor = parts(right).map_err(duration_error)?;
        if divisor.is_zero() {
            return Err(EvalError::division_by_zero());
        }

        dividend
            .checked_div(&divisor)
            .map(AtomicValue::from)
            .map_err(|_| EvalError::arithmetic_overflow("decimal overflow"))
    }

    /// `duration * number`, `number * duration` and `duration div number`.
    fn scale(
        self,
        duration: &Duration,
        duration_value: &AtomicValue,
        other: &AtomicValue,
    ) -> Result<AtomicValue, EvalError> {
        let factor = other
            .numeric_operand()
            .ok()
            .and_then(|operand| operand.number().map(Number::to_double));
        let (Some(target), Some(factor), true) = (
            duration_target(duration_value),
            factor,
            matches!(self, ArithOp::Mul | ArithOp::Div),
        ) else {
            return Err(Self::no_operator(duration_value, other));
        };
        if factor.is_nan() {
            return Err(EvalError::new(
                "FOCA0005",
                "a duration cannot be scaled by NaN",
            ));
        }

        let scaled = if self == ArithOp::Mul {
            duration.checked_mul(factor)
        } else {
            duration.checked_div(factor)
        };

        AtomicValue::of_duration(&scaled.map_err(duration_error)?, target)
    }

    fn no_operator(left: &AtomicValue, right: &AtomicValue) -> EvalError {
        EvalError::new(
            "XPTY0004",
            format!(
                "there is no operator between {} and {}",
                left.atomic_type(),
                right.atomic_type()
            ),
        )
    }
}

/// The duration type of `value` if it is one of the two that take part in arithmetic.
fn duration_target(value: &AtomicValue) -> Option<BuiltInType> {
    [BuiltInType::YearMonthDuration, BuiltInType::DayTimeDuration]
        .into_iter()
        .find(|&type_| value.atomic_type() == AtomicType::BuiltIn(type_))
}

/// `FODT0001` for a result beyond the years of the date types, `XPTY0004` for a kind the
/// operation does not take.
fn date_error(error: OperationError) -> EvalError {
    match error {
        OperationError::WrongKind => EvalError::new("XPTY0004", "the operand has the wrong type"),
        _ => EvalError::new("FODT0001", format!("the result is out of range: {error}")),
    }
}

/// `FODT0002` for a result beyond the length of a duration.
fn duration_error(error: OperationError) -> EvalError {
    EvalError::new("FODT0002", format!("the result is out of range: {error}"))
}
