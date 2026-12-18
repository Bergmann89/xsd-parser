//! Dates, times and durations as atomic values: the casts between them and the comparison with
//! the implicit time zone.

use std::cmp::Ordering;

use xsd_parser_types::xml::{
    BuiltInType, DateTime, Duration, OperationError, SimpleValue, TypedValue,
};

use super::{AtomicType, AtomicValue, EvalError};

impl From<DateTime> for AtomicValue {
    /// The value of the type of its kind.
    fn from(value: DateTime) -> Self {
        Self::Typed(TypedValue::from(value))
    }
}

impl AtomicValue {
    /// The value of a date or time type, `None` for any other type.
    pub(crate) fn date_time(&self) -> Option<&DateTime> {
        match self {
            Self::Typed(value) => match value.value() {
                SimpleValue::DateTime(value) => Some(value),
                _ => None,
            },
            Self::Untyped(_) => None,
        }
    }

    /// The value of a duration type, `None` for any other type.
    pub(crate) fn duration(&self) -> Option<&Duration> {
        match self {
            Self::Typed(value) => match value.value() {
                SimpleValue::Duration(value) => Some(value),
                _ => None,
            },
            Self::Untyped(_) => None,
        }
    }

    /// Whether the value is a year-month or a day-time duration, which are ordered and take
    /// part in arithmetic.
    pub(crate) fn is_calculated_duration(&self) -> bool {
        [BuiltInType::YearMonthDuration, BuiltInType::DayTimeDuration]
            .into_iter()
            .any(|type_| self.atomic_type() == AtomicType::BuiltIn(type_))
    }

    /// The `xs:dayTimeDuration` of a time zone offset in minutes.
    pub(crate) fn of_offset(minutes: i16) -> Result<Self, EvalError> {
        Self::of_duration(
            &Duration::from_minutes(minutes),
            BuiltInType::DayTimeDuration,
        )
    }

    /// A value of the duration type `target`, which has the parts of `value` the type has.
    pub(crate) fn of_duration(value: &Duration, target: BuiltInType) -> Result<Self, EvalError> {
        let part = match target {
            BuiltInType::YearMonthDuration => value.year_month_part(),
            BuiltInType::DayTimeDuration => value.day_time_part(),
            _ => *value,
        };

        TypedValue::from_duration(target, part)
            .map(Self::Typed)
            .map_err(|_| {
                EvalError::new(
                    "XPTY0004",
                    format!("xs:{} is no duration type", target.name()),
                )
            })
    }

    /// Casts a date or time value to `target`.
    pub(super) fn from_date_time(value: &DateTime, target: BuiltInType) -> Result<Self, EvalError> {
        let Some(kind) = target.date_time_kind() else {
            return Err(Self::not_castable(&Self::from(*value), target));
        };

        match value.with_kind(kind) {
            Ok(cast) => Ok(Self::from(cast)),
            Err(OperationError::WrongKind) => Err(Self::not_castable(&Self::from(*value), target)),
            Err(error) => Err(EvalError::new(
                "FODT0001",
                format!("the result is out of range: {error}"),
            )),
        }
    }

    /// Casts a duration value to `target`.
    pub(super) fn from_duration(value: &Duration, target: BuiltInType) -> Result<Self, EvalError> {
        match target {
            BuiltInType::Duration
            | BuiltInType::YearMonthDuration
            | BuiltInType::DayTimeDuration => Self::of_duration(value, target),
            _ => Err(Self::not_castable(
                &Self::of_duration(value, BuiltInType::Duration)?,
                target,
            )),
        }
    }

    pub(super) fn not_castable(value: &Self, target: BuiltInType) -> EvalError {
        EvalError::new(
            "XPTY0004",
            format!(
                "a value of {} cannot be cast to xs:{}",
                value.atomic_type(),
                target.name()
            ),
        )
    }
}

/// Orders two values of the same date or time type as `XPath` does: a value without a time zone
/// has the implicit one, `offset` in minutes. `None` for no order, and an error for two values of
/// different types.
pub(crate) fn compare_date_times(
    left: &DateTime,
    right: &DateTime,
    offset: i16,
) -> Result<Option<Ordering>, EvalError> {
    if left.kind() != right.kind() {
        return Err(EvalError::new(
            "XPTY0004",
            "dates and times of different types cannot be compared",
        ));
    }

    match (left.offset_minutes(), right.offset_minutes()) {
        (Some(_), None) => Ok(left.compare(&with_zone(right, offset)?)),
        (None, Some(_)) => Ok(with_zone(left, offset)?.compare(right)),
        _ => Ok(left.compare(right)),
    }
}

/// `value` with the offset `offset` in minutes if it has no time zone.
fn with_zone(value: &DateTime, offset: i16) -> Result<DateTime, EvalError> {
    value
        .with_offset(Some(offset))
        .map_err(|_| EvalError::new("FODT0003", "the implicit time zone is not a valid offset"))
}
