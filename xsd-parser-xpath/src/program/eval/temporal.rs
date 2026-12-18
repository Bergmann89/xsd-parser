//! Arithmetic on dates, times and durations.

use xsd_parser_types::xml::{
    BuiltInType, DateTime, DateTimeKind, Decimal, Duration, OperationError,
};

use crate::program::ir::{ArithOp, Part, Source};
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

/// `fn:dateTime`: the date and the time as one value. The two may have a time zone if it is the
/// same one.
pub(super) fn combine(
    date: Option<AtomicValue>,
    time: Option<AtomicValue>,
) -> Result<Option<AtomicValue>, EvalError> {
    let (Some(date), Some(time)) = (date, time) else {
        return Ok(None);
    };
    let (date, time) = (
        expect(date, BuiltInType::Date)?,
        expect(time, BuiltInType::Time)?,
    );
    let (Some(date), Some(time)) = (date.date_time(), time.date_time()) else {
        return Err(EvalError::new(
            "XPTY0004",
            "a date and a time were expected",
        ));
    };
    let zone = match (date.offset_minutes(), time.offset_minutes()) {
        (Some(d), Some(t)) if d != t => {
            return Err(EvalError::new(
                "FORG0008",
                "the date and the time have different time zones",
            ));
        }
        (zone, other) => zone.or(other),
    };

    DateTime::combine(date, time, zone)
        .map(|x| Some(AtomicValue::from(x)))
        .map_err(date_error)
}

/// The component `part` of a value of the type `source`, nothing for no value.
pub(super) fn component(
    part: Part,
    source: Source,
    value: Option<AtomicValue>,
) -> Result<Option<AtomicValue>, EvalError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let type_ = match source {
        Source::DateTime => BuiltInType::DateTime,
        Source::Date => BuiltInType::Date,
        Source::Time => BuiltInType::Time,
        Source::Duration => BuiltInType::Duration,
    };
    let value = expect(value, type_)?;

    match (value.date_time(), value.duration()) {
        (Some(date), _) => date_part(part, date),
        (_, Some(duration)) => duration_part(part, duration).map(Some),
        _ => Err(EvalError::new("XPTY0004", "the value has no components")),
    }
}

/// The second argument of `fn:adjust-dateTime-to-timezone` and the like.
pub(super) enum Zone {
    /// There is none: the implicit time zone.
    Implicit,
    /// The empty sequence: no time zone.
    Removed,
    /// A day-time duration.
    Given(AtomicValue),
}

/// `fn:adjust-dateTime-to-timezone` and the like.
pub(super) fn adjust(
    kind: DateTimeKind,
    value: Option<AtomicValue>,
    timezone: Zone,
    pass: &Pass,
) -> Result<Option<AtomicValue>, EvalError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = expect(value, kind.built_in_type())?;
    let offset = match timezone {
        Zone::Implicit => Some(pass.implicit_offset()),
        Zone::Removed => None,
        Zone::Given(zone) => Some(offset_of(&expect(zone, BuiltInType::DayTimeDuration)?)?),
    };
    let Some(date) = value.date_time() else {
        return Err(EvalError::new("XPTY0004", "a date or a time was expected"));
    };
    let adjusted = date.adjust(offset).map_err(|error| match error {
        OperationError::InvalidTimeZone => invalid_zone(),
        other => date_error(other),
    })?;

    Ok(Some(AtomicValue::from(adjusted)))
}

/// `fn:current-dateTime`, `fn:current-date` and `fn:current-time`.
pub(super) fn current(kind: DateTimeKind, pass: &Pass) -> Result<AtomicValue, EvalError> {
    let now = AtomicValue::from(pass.now()?);

    now.cast(AtomicType::BuiltIn(kind.built_in_type()))
}

/// The value as the type `type_` a function takes: an untyped value is cast, a typed value has
/// to be of the type or derived from it.
fn expect(value: AtomicValue, type_: BuiltInType) -> Result<AtomicValue, EvalError> {
    match value.atomic_type() {
        AtomicType::UntypedAtomic => value.cast(AtomicType::BuiltIn(type_)),
        AtomicType::BuiltIn(actual) if actual.is_derived_from(type_) => Ok(value),
        AtomicType::BuiltIn(_) => Err(EvalError::new(
            "XPTY0004",
            format!("{} is not an xs:{}", value.atomic_type(), type_.name()),
        )),
    }
}

fn date_part(part: Part, date: &DateTime) -> Result<Option<AtomicValue>, EvalError> {
    let integer = |value: Option<i64>| {
        value
            .map(AtomicValue::from)
            .ok_or_else(|| EvalError::new("XPTY0004", "the value has no such component"))
    };

    match part {
        Part::Year => integer(date.year().map(i64::from)).map(Some),
        Part::Month => integer(date.month().map(i64::from)).map(Some),
        Part::Day => integer(date.day().map(i64::from)).map(Some),
        Part::Hour => integer(date.hour().map(i64::from)).map(Some),
        Part::Minute => integer(date.minute().map(i64::from)).map(Some),
        Part::Second => {
            let whole = date.second().map(i64::from);
            let nanos = date.nanosecond().unwrap_or_default();
            let text = format!("{}.{nanos:09}", whole.unwrap_or_default());

            seconds(&text).map(Some)
        }
        Part::Timezone => date
            .offset_minutes()
            .map(AtomicValue::of_offset)
            .transpose(),
    }
}

fn duration_part(part: Part, duration: &Duration) -> Result<AtomicValue, EvalError> {
    let (months, whole, nanos) = (
        duration.months(),
        duration.seconds(),
        duration.nanoseconds(),
    );

    Ok(match part {
        Part::Year => AtomicValue::from(months / 12),
        Part::Month => AtomicValue::from(months % 12),
        Part::Day => AtomicValue::from(whole / 86_400),
        Part::Hour => AtomicValue::from(whole % 86_400 / 3_600),
        Part::Minute => AtomicValue::from(whole % 3_600 / 60),
        Part::Second => {
            let sign = if whole < 0 || nanos < 0 { "-" } else { "" };
            let text = format!("{sign}{}.{:09}", (whole % 60).abs(), nanos.abs());

            return seconds(&text);
        }
        Part::Timezone => {
            return Err(EvalError::new(
                "XPTY0004",
                "a duration has no time zone component",
            ));
        }
    })
}

fn seconds(text: &str) -> Result<AtomicValue, EvalError> {
    text.parse::<Decimal>()
        .map(AtomicValue::from)
        .map_err(|_| EvalError::numeric_overflow())
}

/// The time zone offset in minutes of a duration, which has to be a whole number of minutes
/// between -14 and 14 hours.
fn offset_of(zone: &AtomicValue) -> Result<i16, EvalError> {
    let duration = zone.duration().ok_or_else(invalid_zone)?;
    let seconds = duration.seconds();
    if seconds % 60 != 0 || duration.nanoseconds() != 0 {
        return Err(invalid_zone());
    }

    i16::try_from(seconds / 60).map_err(|_| invalid_zone())
}

fn invalid_zone() -> EvalError {
    EvalError::new(
        "FODT0003",
        "a time zone is a whole number of minutes between -PT14H and PT14H",
    )
}
