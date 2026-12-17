mod scanner;

use std::cmp::Ordering;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::hash::{Hash, Hasher};

use jiff::civil::{Date, DateTime as CivilDateTime};
use jiff::{SignedDuration, Span};

use super::{DataTypeError, Duration, OperationError};

use self::scanner::Scanner;

/// A value of one of the eight date and time types of XSD.
///
/// `xs:dateTime`, `xs:date`, `xs:time`, `xs:gYearMonth`, `xs:gYear`, `xs:gMonthDay`,
/// `xs:gMonth` and `xs:gDay` carry the same data and follow the same rules, the
/// [`kind`](Self::kind) says which one a value is. The parts a kind does not have are filled as
/// the specification does for comparing: the year 1972, December, the last day of the month and
/// midnight. The accessors return `None` for them.
///
/// The local year is between -9999 and 9999 and the seconds have up to 9 fraction digits. A
/// value is valid in the year 9999 although its moment in UTC is in the year 10000.
///
/// `==` and `Hash` mean "equal or identical": values of different kinds are never equal, with
/// and without time zone are never equal, and with a time zone the moment counts, so `12:00Z`
/// equals `13:00+01:00`. [`compare`](Self::compare) gives the order of XSD.
#[derive(Debug, Clone, Copy)]
pub struct DateTime {
    kind: DateTimeKind,
    local: CivilDateTime,
    offset: Option<i16>,
}

/// Which of the eight date and time types a [`DateTime`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DateTimeKind {
    /// `xs:dateTime`
    DateTime,
    /// `xs:date`
    Date,
    /// `xs:time`
    Time,
    /// `xs:gYearMonth`
    GYearMonth,
    /// `xs:gYear`
    GYear,
    /// `xs:gMonthDay`
    GMonthDay,
    /// `xs:gMonth`
    GMonth,
    /// `xs:gDay`
    GDay,
}

/// The largest time zone offset in minutes.
const MAX_OFFSET: i16 = 840;

/// The year the parts a kind does not have are filled with, a leap year.
pub(super) const FILL_YEAR: i16 = 1972;

const MINUTE_NANOSECONDS: i128 = 60_000_000_000;
const DAY_NANOSECONDS: i128 = 86_400_000_000_000;

impl DateTime {
    /// Reads the lexical form of a date and time type of the given `kind`.
    ///
    /// # Errors
    ///
    /// Returns [`DataTypeError::Invalid`] if `text` is no value of the type, and
    /// [`DataTypeError::NotSupported`] for a year outside -9999 to 9999, more than 9 fraction
    /// digits of the seconds, or `24:00:00` on the last day of the year 9999.
    pub fn parse(kind: DateTimeKind, text: &str) -> Result<Self, DataTypeError> {
        let (local, offset) = Scanner::read(kind, text)?;

        Ok(Self {
            kind,
            local,
            offset,
        })
    }

    /// Returns which of the eight types this value is.
    #[must_use]
    pub fn kind(&self) -> DateTimeKind {
        self.kind
    }

    /// Returns the year, if the kind has one.
    #[must_use]
    pub fn year(&self) -> Option<i16> {
        use DateTimeKind as K;

        matches!(self.kind, K::DateTime | K::Date | K::GYearMonth | K::GYear)
            .then(|| self.local.year())
    }

    /// Returns the month, if the kind has one.
    #[must_use]
    pub fn month(&self) -> Option<i8> {
        use DateTimeKind as K;

        matches!(
            self.kind,
            K::DateTime | K::Date | K::GYearMonth | K::GMonthDay | K::GMonth
        )
        .then(|| self.local.month())
    }

    /// Returns the day, if the kind has one.
    #[must_use]
    pub fn day(&self) -> Option<i8> {
        use DateTimeKind as K;

        matches!(self.kind, K::DateTime | K::Date | K::GMonthDay | K::GDay)
            .then(|| self.local.day())
    }

    /// Returns the hour, if the kind has one.
    #[must_use]
    pub fn hour(&self) -> Option<i8> {
        self.has_time().then(|| self.local.hour())
    }

    /// Returns the minute, if the kind has one.
    #[must_use]
    pub fn minute(&self) -> Option<i8> {
        self.has_time().then(|| self.local.minute())
    }

    /// Returns the whole seconds, if the kind has them.
    #[must_use]
    pub fn second(&self) -> Option<i8> {
        self.has_time().then(|| self.local.second())
    }

    /// Returns the nanoseconds after the whole seconds, if the kind has them.
    #[must_use]
    pub fn nanosecond(&self) -> Option<i32> {
        self.has_time().then(|| self.local.subsec_nanosecond())
    }

    /// Returns the time zone as the offset to UTC in minutes, from -840 to 840.
    #[must_use]
    pub fn offset_minutes(&self) -> Option<i16> {
        self.offset
    }

    /// Returns the order of XSD, or `None` if there is none.
    ///
    /// Values of different kinds have no order. With a time zone the moment counts. A value
    /// with a time zone and one without are only ordered if the order is the same for every
    /// zone from -14:00 to +14:00. The result is `Equal` exactly if `==` holds.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Option<Ordering> {
        if self.kind != other.kind {
            return None;
        }

        match (self.offset, other.offset) {
            (Some(_), None) => self.compare_to_floating(other),
            (None, Some(_)) => other.compare_to_floating(self).map(Ordering::reverse),
            (a, b) => Some(self.moment(a).cmp(&other.moment(b))),
        }
    }

    /// Adds `duration`: the months first, the day is limited to the length of the new month,
    /// then the time. The result has the kind and the time zone of `self`.
    ///
    /// The result of a `date` is a date, and a `time` wraps around midnight and takes no
    /// months.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::WrongKind`] for a kind that is no `dateTime`, `date` or
    /// `time`, and [`OperationError::DateRange`] if the result leaves the supported years.
    pub fn checked_add(&self, duration: &Duration) -> Result<Self, OperationError> {
        let local = match self.kind {
            DateTimeKind::Time if duration.months() == 0 => self.add_to_time(duration)?,
            DateTimeKind::DateTime | DateTimeKind::Date => self.add_to_date(duration)?,
            _ => return Err(OperationError::WrongKind),
        };

        Ok(self.with_local(local, self.offset))
    }

    /// Subtracts `duration` as [`checked_add`](Self::checked_add) adds it.
    ///
    /// # Errors
    ///
    /// The errors of [`checked_add`](Self::checked_add).
    pub fn checked_sub(&self, duration: &Duration) -> Result<Self, OperationError> {
        self.checked_add(&-duration)
    }

    /// Returns the duration from `other` to `self`, which is negative if `self` is earlier.
    ///
    /// A value without a time zone gets the `implicit_offset` in minutes. Of a `time` only the
    /// time of the day counts, the days of both values are the same.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::WrongKind`] if the kinds differ or are no `dateTime`, `date`
    /// or `time`, and [`OperationError::InvalidTimeZone`] for an offset beyond 14 hours.
    pub fn duration_since(
        &self,
        other: &Self,
        implicit_offset: i16,
    ) -> Result<Duration, OperationError> {
        if self.kind != other.kind || !self.supports_adjusting() {
            return Err(OperationError::WrongKind);
        }
        check_offset(implicit_offset)?;

        let moment = |x: &Self| x.moment(Some(x.offset.unwrap_or(implicit_offset)));

        Duration::new(0, moment(self) - moment(other))
    }

    /// Changes the time zone. Without an `offset` in minutes the time zone is removed and the
    /// local time stays. With one, a value without a time zone gets it, and a value with one
    /// is converted so it still is the same moment.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::WrongKind`] for a kind that is no `dateTime`, `date` or
    /// `time`, [`OperationError::InvalidTimeZone`] for an offset beyond 14 hours, and
    /// [`OperationError::DateRange`] if the converted value leaves the supported years.
    pub fn adjust(&self, offset: Option<i16>) -> Result<Self, OperationError> {
        if !self.supports_adjusting() {
            return Err(OperationError::WrongKind);
        }

        let local = match (self.offset, offset) {
            (Some(old), Some(new)) => {
                check_offset(new)?;
                let shift = SignedDuration::from_mins(i64::from(new - old));

                self.local
                    .checked_add(shift)
                    .map_err(|_| OperationError::DateRange)?
            }
            (_, Some(new)) => {
                check_offset(new)?;

                self.local
            }
            (_, None) => self.local,
        };

        Ok(self.with_local(local, offset))
    }

    /// Makes an `xs:dateTime` of the day of `date`, a `date`, and the time of day of `time`, a
    /// `time`, in the time zone `offset` in minutes, or without one.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::WrongKind`] if the kinds are not `date` and `time`, and
    /// [`OperationError::InvalidTimeZone`] for an offset beyond 14 hours.
    pub fn combine(date: &Self, time: &Self, offset: Option<i16>) -> Result<Self, OperationError> {
        if date.kind != DateTimeKind::Date || time.kind != DateTimeKind::Time {
            return Err(OperationError::WrongKind);
        }

        Self {
            kind: DateTimeKind::DateTime,
            local: CivilDateTime::from_parts(date.local.date(), time.local.time()),
            offset: None,
        }
        .with_offset(offset)
    }

    /// Takes `offset` in minutes as the time zone of every kind, or removes it, and keeps the
    /// local time. Unlike [`adjust`](Self::adjust) it does not convert a value that has a time
    /// zone, and it works for the `g` kinds too.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::InvalidTimeZone`] for an offset beyond 14 hours.
    pub fn with_offset(&self, offset: Option<i16>) -> Result<Self, OperationError> {
        if let Some(offset) = offset {
            check_offset(offset)?;
        }

        Ok(Self { offset, ..*self })
    }

    /// Returns the value as the type `kind`, keeping the parts both kinds have and the time
    /// zone, and filling the others as [`parse`](Self::parse) does. A `dateTime` can be any
    /// kind, a `date` any but a `time`, every other kind only its own.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::WrongKind`] if the value has no such `kind`.
    pub fn with_kind(&self, kind: DateTimeKind) -> Result<Self, OperationError> {
        use DateTimeKind as K;

        let possible = match self.kind {
            _ if self.kind == kind => true,
            K::DateTime => true,
            K::Date => kind != K::Time,
            _ => false,
        };
        if !possible {
            return Err(OperationError::WrongKind);
        }

        let (date, time) = (self.local.date(), self.local.time());
        let midnight = |date: Result<Date, jiff::Error>| date.map(|x| x.at(0, 0, 0, 0));
        let local = match kind {
            K::DateTime => Ok(self.local),
            K::Date => midnight(Ok(date)),
            K::Time => Date::new(FILL_YEAR, 12, 31).map(|x| x.to_datetime(time)),
            K::GYearMonth => midnight(Ok(date.last_of_month())),
            K::GYear => midnight(Date::new(date.year(), 12, 31)),
            K::GMonthDay => midnight(Date::new(FILL_YEAR, date.month(), date.day())),
            K::GMonth => midnight(Date::new(FILL_YEAR, date.month(), 1).map(Date::last_of_month)),
            K::GDay => midnight(Date::new(FILL_YEAR, 12, date.day())),
        }
        .map_err(|_| OperationError::DateRange)?;

        Ok(Self {
            kind,
            local,
            ..*self
        })
    }

    fn has_time(&self) -> bool {
        matches!(self.kind, DateTimeKind::DateTime | DateTimeKind::Time)
    }

    fn supports_adjusting(&self) -> bool {
        matches!(
            self.kind,
            DateTimeKind::DateTime | DateTimeKind::Date | DateTimeKind::Time
        )
    }

    /// The moment of the value in nanoseconds on a fixed time line, with the `offset` in
    /// minutes. The local time is not moved to UTC, so no year leaves the supported range.
    fn moment(&self, offset: Option<i16>) -> i128 {
        moment_nanos(self.local) - i128::from(offset.unwrap_or_default()) * MINUTE_NANOSECONDS
    }

    /// Compares a value with a time zone to one without. The one without can be any moment
    /// from 14 hours before to 14 hours after its local time.
    fn compare_to_floating(&self, floating: &Self) -> Option<Ordering> {
        let moment = self.moment(self.offset);
        let earliest = floating.moment(Some(MAX_OFFSET));
        let latest = floating.moment(Some(-MAX_OFFSET));

        if moment < earliest {
            Some(Ordering::Less)
        } else if moment > latest {
            Some(Ordering::Greater)
        } else {
            None
        }
    }

    fn add_to_date(&self, duration: &Duration) -> Result<CivilDateTime, OperationError> {
        let months = Span::new()
            .try_years(duration.months() / 12)
            .and_then(|x| x.try_months(duration.months() % 12))
            .map_err(|_| OperationError::DateRange)?;
        let time =
            signed_duration(duration.total_nanoseconds()).ok_or(OperationError::DateRange)?;

        self.local
            .checked_add(months)
            .and_then(|x| x.checked_add(time))
            .map_err(|_| OperationError::DateRange)
    }

    fn add_to_time(&self, duration: &Duration) -> Result<CivilDateTime, OperationError> {
        let day_start = self.local.start_of_day();
        let time_of_day = moment_nanos(self.local) - moment_nanos(day_start);
        let shifted = (time_of_day + duration.total_nanoseconds()).rem_euclid(DAY_NANOSECONDS);

        day_start
            .checked_add(signed_duration(shifted).ok_or(OperationError::DateRange)?)
            .map_err(|_| OperationError::DateRange)
    }

    /// Takes `local` as the new local time, keeping the parts the kind does not have.
    fn with_local(&self, local: CivilDateTime, offset: Option<i16>) -> Self {
        let local = match self.kind {
            DateTimeKind::Date => local.date().at(0, 0, 0, 0),
            DateTimeKind::Time => CivilDateTime::from_parts(self.local.date(), local.time()),
            _ => local,
        };

        Self {
            kind: self.kind,
            local,
            offset,
        }
    }
}

impl PartialEq for DateTime {
    fn eq(&self, other: &Self) -> bool {
        self.compare(other) == Some(Ordering::Equal)
    }
}

impl Eq for DateTime {}

impl Hash for DateTime {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.kind.hash(state);
        self.offset.is_some().hash(state);
        self.moment(self.offset).hash(state);
    }
}

impl Display for DateTime {
    /// Writes the lexical form of the kind, with `Z` for the offset 0 and without trailing
    /// zeros of the fraction.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        use DateTimeKind as K;

        let local = &self.local;
        let year = local.year();
        let sign = if year < 0 { "-" } else { "" };
        let year = format!("{sign}{:04}", year.abs());

        match self.kind {
            K::DateTime => {
                write!(f, "{year}-{:02}-{:02}T", local.month(), local.day())?;
                write_time(f, local)?;
            }
            K::Date => write!(f, "{year}-{:02}-{:02}", local.month(), local.day())?,
            K::Time => write_time(f, local)?,
            K::GYearMonth => write!(f, "{year}-{:02}", local.month())?,
            K::GYear => write!(f, "{year}")?,
            K::GMonthDay => write!(f, "--{:02}-{:02}", local.month(), local.day())?,
            K::GMonth => write!(f, "--{:02}", local.month())?,
            K::GDay => write!(f, "---{:02}", local.day())?,
        }

        match self.offset {
            None => Ok(()),
            Some(0) => f.write_str("Z"),
            Some(offset) => {
                let sign = if offset < 0 { '-' } else { '+' };

                write!(f, "{sign}{:02}:{:02}", offset.abs() / 60, offset.abs() % 60)
            }
        }
    }
}

/// The nanoseconds from a fixed day to `local`, which is every moment of the supported years.
pub(super) fn moment_nanos(local: CivilDateTime) -> i128 {
    let epoch = CivilDateTime::constant(0, 1, 1, 0, 0, 0, 0);
    let distance = local.duration_since(epoch);

    i128::from(distance.as_secs()) * 1_000_000_000 + i128::from(distance.subsec_nanos())
}

/// The `SignedDuration` of a number of nanoseconds, if it fits.
pub(super) fn signed_duration(nanoseconds: i128) -> Option<SignedDuration> {
    Some(SignedDuration::new(
        i64::try_from(nanoseconds / 1_000_000_000).ok()?,
        i32::try_from(nanoseconds % 1_000_000_000).ok()?,
    ))
}

fn check_offset(offset: i16) -> Result<(), OperationError> {
    if (-MAX_OFFSET..=MAX_OFFSET).contains(&offset) {
        Ok(())
    } else {
        Err(OperationError::InvalidTimeZone)
    }
}

fn write_time(f: &mut Formatter<'_>, local: &CivilDateTime) -> FmtResult {
    write!(
        f,
        "{:02}:{:02}:{:02}",
        local.hour(),
        local.minute(),
        local.second()
    )?;

    match local.subsec_nanosecond() {
        0 => Ok(()),
        nanoseconds => write!(f, ".{}", format!("{nanoseconds:09}").trim_end_matches('0')),
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    use super::{DataTypeError, DateTime, DateTimeKind, Duration, OperationError};

    use DateTimeKind as K;

    macro_rules! assert_orders {
        ($table:expr) => {
            for (left_kind, left, right_kind, right, order) in $table {
                let (a, b) = (parse(left_kind, left), parse(right_kind, right));

                assert_eq!(a.compare(&b), order, "{left} <=> {right}");
                assert_eq!(
                    b.compare(&a),
                    order.map(Ordering::reverse),
                    "{right} <=> {left}"
                );
                assert_eq!(a == b, order == Some(Ordering::Equal), "{left} == {right}");
                assert_eq!(b == a, order == Some(Ordering::Equal), "{right} == {left}");
                if a == b {
                    assert_eq!(hash_of(&a), hash_of(&b), "{left} and {right}");
                }
            }
        };
    }

    #[test]
    fn reads_and_writes_every_kind() {
        // kind, text, written back
        let table = [
            (
                K::DateTime,
                "2000-01-31T12:30:45.50+01:00",
                "2000-01-31T12:30:45.5+01:00",
            ),
            (K::DateTime, "2000-01-31T24:00:00", "2000-02-01T00:00:00"),
            (
                K::DateTime,
                "2000-12-31T24:00:00.000Z",
                "2001-01-01T00:00:00Z",
            ),
            (K::DateTime, "0000-02-29T00:00:00", "0000-02-29T00:00:00"),
            (
                K::DateTime,
                "-0001-12-31T23:59:59Z",
                "-0001-12-31T23:59:59Z",
            ),
            (
                K::DateTime,
                "2000-01-01T00:00:00-00:00",
                "2000-01-01T00:00:00Z",
            ),
            (
                K::DateTime,
                "2000-01-01T00:00:00+14:00",
                "2000-01-01T00:00:00+14:00",
            ),
            (
                K::DateTime,
                "2000-01-01T00:00:00-13:59",
                "2000-01-01T00:00:00-13:59",
            ),
            (K::Date, "2000-02-29", "2000-02-29"),
            (K::Date, "-0004-02-29", "-0004-02-29"),
            (K::Date, "1999-12-31Z", "1999-12-31Z"),
            (K::Time, "24:00:00", "00:00:00"),
            (K::Time, "13:20:00+14:00", "13:20:00+14:00"),
            (K::Time, "23:59:59.999999999", "23:59:59.999999999"),
            (K::GYearMonth, "2000-02", "2000-02"),
            (K::GYearMonth, "-0100-12Z", "-0100-12Z"),
            (K::GYear, "0000", "0000"),
            (K::GYear, "9999+01:00", "9999+01:00"),
            (K::GMonthDay, "--02-29", "--02-29"),
            (K::GMonth, "--12Z", "--12Z"),
            (K::GDay, "---31", "---31"),
        ];

        for (kind, text, written) in table {
            let value = parse(kind, text);

            assert_eq!(value.kind(), kind, "{text}");
            assert_eq!(value.to_string(), written, "{text}");
        }
    }

    #[test]
    fn rejects_text_that_is_no_value_of_the_kind() {
        let table = [
            (K::DateTime, "2000-01-01 12:00:00"),
            (K::DateTime, "2000-01-01"),
            (K::DateTime, "2000-01-01T12:00"),
            (K::DateTime, "2000-01-01T25:00:00"),
            (K::DateTime, "2000-01-01T24:00:01"),
            (K::DateTime, "2000-01-01T24:01:00"),
            (K::DateTime, "2000-01-01T24:00:00.5"),
            (K::DateTime, "2000-01-01T12:60:00"),
            (K::DateTime, "2000-01-01T12:00:60"),
            (K::DateTime, "2000-01-01T12:00:00."),
            (K::DateTime, "2000-01-01T12:00:00+14:30"),
            (K::DateTime, "2000-01-01T12:00:00+15:00"),
            (K::DateTime, "2000-01-01T12:00:00+14:01"),
            (K::DateTime, "2000-01-01T12:00:00+1:00"),
            (K::DateTime, "2000-01-01T12:00:00+01:60"),
            (K::DateTime, "2000-01-01T12:00:00z"),
            (K::DateTime, "2000-01-01T12:00:00 "),
            (K::DateTime, "2000-01-01T12:00:00Z "),
            (K::DateTime, "2000-02-30T12:00:00"),
            (K::DateTime, "2001-02-29T12:00:00"),
            (K::DateTime, "-0001-02-29T12:00:00"),
            (K::DateTime, "1900-02-29T12:00:00"),
            (K::DateTime, "2000-1-1T12:00:00"),
            (K::DateTime, "2000-13-01T12:00:00"),
            (K::DateTime, "2000-00-01T12:00:00"),
            (K::DateTime, "2000-01-00T12:00:00"),
            (K::DateTime, "20000-01-01T12:00:00X"),
            (K::DateTime, "02000-01-01T12:00:00"),
            (K::DateTime, "+2000-01-01T12:00:00"),
            (K::DateTime, "200-01-01T12:00:00"),
            (K::DateTime, "1_000-01-01T12:00:00"),
            (K::DateTime, "\u{ff12}000-01-01T12:00:00"),
            (K::DateTime, "inf"),
            (K::DateTime, ""),
            (K::Date, "2000-01-01T00:00:00"),
            (K::Date, "2000-01"),
            (K::Time, "12:00"),
            (K::Time, "2000-01-01"),
            (K::GYearMonth, "2000"),
            (K::GYearMonth, "2000-13"),
            (K::GYear, "99"),
            (K::GYear, "2000-01"),
            (K::GMonthDay, "--02-30"),
            (K::GMonthDay, "--13-01"),
            (K::GMonthDay, "02-01"),
            (K::GMonth, "--00"),
            (K::GMonth, "--12--"),
            (K::GDay, "---32"),
            (K::GDay, "---00"),
            (K::GDay, "--01"),
        ];

        for (kind, text) in table {
            assert_eq!(
                DateTime::parse(kind, text),
                Err(DataTypeError::Invalid),
                "{kind:?} {text:?}"
            );
        }
    }

    #[test]
    fn limits_the_years_and_the_fraction() {
        // kind, last text that parses, first text beyond
        let table = [
            (
                K::DateTime,
                "9999-12-31T23:59:59.999999999-14:00",
                "10000-01-01T00:00:00",
            ),
            (
                K::DateTime,
                "-9999-01-01T00:00:00+14:00",
                "-10000-01-01T00:00:00",
            ),
            (K::DateTime, "9999-12-31T23:59:59", "9999-12-31T24:00:00"),
            (
                K::DateTime,
                "9999-12-31T23:59:59.123456789",
                "9999-12-31T23:59:59.1234567891",
            ),
            (
                K::DateTime,
                "9999-12-31T23:59:59.1234567890",
                "9999-12-31T24:00:00.000",
            ),
            (K::Date, "9999-12-31", "10000-02-29"),
            (K::GYear, "9999", "10000"),
            (K::GYear, "-9999", "-99999999999999999999"),
            (K::GYearMonth, "-9999-01", "10000-01"),
            (K::Time, "00:00:00.000000001", "00:00:00.0000000001"),
        ];

        for (kind, last, first_beyond) in table {
            assert!(DateTime::parse(kind, last).is_ok(), "{kind:?} {last}");
            assert_eq!(
                DateTime::parse(kind, first_beyond),
                Err(DataTypeError::NotSupported),
                "{kind:?} {first_beyond}"
            );
        }
        assert_eq!(
            parse(K::DateTime, "9998-12-31T24:00:00").to_string(),
            "9999-01-01T00:00:00"
        );
        assert_eq!(
            parse(K::DateTime, "9999-12-31T23:59:59.1234567890").to_string(),
            "9999-12-31T23:59:59.123456789"
        );
    }

    #[test]
    fn checks_the_whole_text_before_it_reports_a_limit() {
        let table = [
            (K::DateTime, "10000-13-01T00:00:00"),
            (K::DateTime, "10001-02-29T00:00:00"),
            (K::DateTime, "10000-01-01T25:00:00"),
            (K::DateTime, "9999-12-31T12:00:00.1234567891+15:00"),
            (K::GYear, "10000x"),
        ];

        for (kind, text) in table {
            assert_eq!(
                DateTime::parse(kind, text),
                Err(DataTypeError::Invalid),
                "{text}"
            );
        }
        assert_eq!(
            DateTime::parse(K::DateTime, "10000-02-29T00:00:00"),
            Err(DataTypeError::NotSupported)
        );
    }

    #[test]
    fn gives_the_parts_the_kind_has() {
        let value = parse(K::DateTime, "-0044-03-15T10:20:30.25-05:30");
        let parts = (
            value.year(),
            value.month(),
            value.day(),
            value.hour(),
            value.minute(),
            value.second(),
            value.nanosecond(),
            value.offset_minutes(),
        );
        assert_eq!(
            parts,
            (
                Some(-44),
                Some(3),
                Some(15),
                Some(10),
                Some(20),
                Some(30),
                Some(250_000_000),
                Some(-330)
            )
        );

        // kind, text, year, month, day, hour
        let table = [
            (K::Date, "2000-02-29", Some(2000), Some(2), Some(29), None),
            (K::Time, "10:20:30", None, None, None, Some(10)),
            (K::GYearMonth, "2000-02", Some(2000), Some(2), None, None),
            (K::GYear, "2000", Some(2000), None, None, None),
            (K::GMonthDay, "--02-29", None, Some(2), Some(29), None),
            (K::GMonth, "--02", None, Some(2), None, None),
            (K::GDay, "---29", None, None, Some(29), None),
        ];
        for (kind, text, year, month, day, hour) in table {
            let value = parse(kind, text);

            assert_eq!(
                (value.year(), value.month(), value.day(), value.hour()),
                (year, month, day, hour),
                "{text}"
            );
            assert_eq!(value.offset_minutes(), None);
        }
    }

    #[test]
    fn compares_values_with_the_same_time_zone_state() {
        let table = [
            (
                K::Time,
                "12:00:00Z",
                K::Time,
                "13:00:00+01:00",
                Some(Ordering::Equal),
            ),
            (
                K::DateTime,
                "2000-01-01T12:00:00Z",
                K::DateTime,
                "2000-01-01T12:00:00+00:00",
                Some(Ordering::Equal),
            ),
            (
                K::DateTime,
                "2000-01-01T12:00:00",
                K::DateTime,
                "2000-01-01T12:00:00",
                Some(Ordering::Equal),
            ),
            (
                K::DateTime,
                "2000-01-01T24:00:00",
                K::DateTime,
                "2000-01-02T00:00:00",
                Some(Ordering::Equal),
            ),
            (
                K::DateTime,
                "2000-01-01T12:00:00.5",
                K::DateTime,
                "2000-01-01T12:00:00.50",
                Some(Ordering::Equal),
            ),
            (
                K::DateTime,
                "2000-01-01T12:00:00Z",
                K::DateTime,
                "2000-01-01T12:00:00+01:00",
                Some(Ordering::Greater),
            ),
            (
                K::DateTime,
                "2000-01-01T12:00:00",
                K::DateTime,
                "2000-01-01T12:00:01",
                Some(Ordering::Less),
            ),
            (
                K::Date,
                "2000-01-01",
                K::Date,
                "2000-01-02",
                Some(Ordering::Less),
            ),
            (
                K::Date,
                "2000-01-01Z",
                K::Date,
                "2000-01-01-01:00",
                Some(Ordering::Less),
            ),
        ];

        assert_orders!(table);
    }

    #[test]
    fn compares_a_value_with_a_time_zone_to_one_without() {
        let table = [
            (
                K::DateTime,
                "2000-01-01T12:00:00Z",
                K::DateTime,
                "2000-01-01T12:00:00",
                None,
            ),
            (
                K::DateTime,
                "2000-01-01T12:00:00Z",
                K::DateTime,
                "2000-01-01T22:00:00",
                None,
            ),
            (
                K::DateTime,
                "2000-01-01T12:00:00Z",
                K::DateTime,
                "2000-01-01T02:00:00",
                None,
            ),
            (
                K::DateTime,
                "2000-01-01T12:00:00Z",
                K::DateTime,
                "2000-01-02T02:00:01",
                Some(Ordering::Less),
            ),
            (
                K::DateTime,
                "2000-01-01T12:00:00Z",
                K::DateTime,
                "1999-12-31T21:59:59",
                Some(Ordering::Greater),
            ),
            (K::GYearMonth, "2000-02", K::GYearMonth, "2000-02Z", None),
        ];

        assert_orders!(table);
    }

    #[test]
    fn compares_without_leaving_the_years_at_the_edges() {
        let table = [
            (
                K::DateTime,
                "9999-12-31T23:59:59-14:00",
                K::DateTime,
                "9999-12-31T23:59:59+14:00",
                Some(Ordering::Greater),
            ),
            (
                K::DateTime,
                "-9999-01-01T00:00:00+14:00",
                K::DateTime,
                "-9999-01-01T00:00:00Z",
                Some(Ordering::Less),
            ),
            (
                K::DateTime,
                "9999-12-31T23:59:59-14:00",
                K::DateTime,
                "9999-12-31T23:59:59",
                None,
            ),
            (
                K::DateTime,
                "-9999-01-01T00:00:00+14:00",
                K::DateTime,
                "-9999-01-01T00:00:00",
                None,
            ),
            (
                K::DateTime,
                "9999-12-31T23:59:59.999999999-14:00",
                K::DateTime,
                "9999-12-31T23:59:59.999999998-14:00",
                Some(Ordering::Greater),
            ),
        ];

        assert_orders!(table);
    }

    #[test]
    fn compares_the_g_kinds_with_the_filled_parts_and_never_across_kinds() {
        let table = [
            (
                K::GDay,
                "---15Z",
                K::GDay,
                "---15+01:00",
                Some(Ordering::Greater),
            ),
            (
                K::GMonthDay,
                "--02-29",
                K::GMonthDay,
                "--03-01",
                Some(Ordering::Less),
            ),
            (K::GYear, "2000", K::GYear, "2001", Some(Ordering::Less)),
            (
                K::GMonth,
                "--12",
                K::GMonth,
                "--01",
                Some(Ordering::Greater),
            ),
            (
                K::GYearMonth,
                "2000-02",
                K::GYearMonth,
                "2000-02",
                Some(Ordering::Equal),
            ),
            (K::GYear, "2000", K::GYearMonth, "2000-12", None),
            (
                K::Date,
                "2000-01-01",
                K::DateTime,
                "2000-01-01T00:00:00",
                None,
            ),
            (K::GDay, "---15", K::Date, "2000-01-15", None),
            (
                K::Time,
                "00:00:00",
                K::DateTime,
                "1972-12-31T00:00:00",
                None,
            ),
        ];

        assert_orders!(table);
    }

    #[test]
    fn adds_durations_as_the_specification_does() {
        // kind, value, duration, result
        let table = [
            (
                K::DateTime,
                "2000-10-30T11:12:00",
                "P1Y2M",
                "2001-12-30T11:12:00",
            ),
            (
                K::DateTime,
                "2000-10-30T11:12:00",
                "P3DT1H15M",
                "2000-11-02T12:27:00",
            ),
            (
                K::DateTime,
                "2000-01-31T00:00:00Z",
                "P1M",
                "2000-02-29T00:00:00Z",
            ),
            (
                K::DateTime,
                "2001-01-31T00:00:00",
                "P1M",
                "2001-02-28T00:00:00",
            ),
            (
                K::DateTime,
                "2000-03-31T00:00:00",
                "-P1M",
                "2000-02-29T00:00:00",
            ),
            (
                K::DateTime,
                "2000-01-31T00:00:00",
                "P1MT24H",
                "2000-03-01T00:00:00",
            ),
            (
                K::DateTime,
                "2000-01-01T00:00:00.9",
                "PT0.2S",
                "2000-01-01T00:00:01.1",
            ),
            (
                K::DateTime,
                "0000-01-01T00:00:00",
                "-PT1S",
                "-0001-12-31T23:59:59",
            ),
            (K::Date, "-9999-01-01", "P19998Y11M", "9999-12-01"),
            (K::Date, "9999-12-01", "-P19998Y11M", "-9999-01-01"),
            (
                K::DateTime,
                "-9999-01-31T00:00:00",
                "P19998Y11M",
                "9999-12-31T00:00:00",
            ),
            (K::Date, "2000-10-30", "P1Y2M", "2001-12-30"),
            (K::Date, "2000-10-30-05:00", "P3DT1H15M", "2000-11-02-05:00"),
            (K::Date, "2000-10-30", "-PT1S", "2000-10-29"),
            (K::Time, "11:12:00", "PT3H", "14:12:00"),
            (K::Time, "23:00:00Z", "PT2H", "01:00:00Z"),
            (K::Time, "01:00:00", "-P2D", "01:00:00"),
            (K::Time, "01:00:00", "-PT2H", "23:00:00"),
            (K::Time, "00:00:00", "PT9223372036854775807S", "15:30:07"),
        ];

        for (kind, text, duration, result) in table {
            let value = parse(kind, text);
            let duration = duration.parse::<Duration>().expect("a duration");

            assert_eq!(
                value.checked_add(&duration),
                Ok(parse(kind, result)),
                "{text} + {duration}"
            );
            assert_eq!(
                value.checked_add(&duration).map(|x| x.to_string()),
                Ok(result.to_string())
            );
        }
    }

    #[test]
    fn subtracts_durations() {
        let value = parse(K::DateTime, "2000-10-30T11:12:00");

        assert_eq!(
            value
                .checked_sub(&"P1Y2M".parse().expect("a duration"))
                .map(|x| x.to_string()),
            Ok("1999-08-30T11:12:00".to_string())
        );
        assert_eq!(
            value
                .checked_sub(&"-P1D".parse().expect("a duration"))
                .map(|x| x.to_string()),
            Ok("2000-10-31T11:12:00".to_string())
        );
    }

    #[test]
    fn refuses_what_leaves_the_years() {
        let last = parse(K::DateTime, "9999-12-31T23:59:59");
        let first = parse(K::DateTime, "-9999-01-01T00:00:00");
        let durations = [
            "PT1S",
            "P1D",
            "P1M",
            "P768614336404564650Y7M",
            "PT9223372036854775807S",
        ]
        .map(|x| x.parse::<Duration>().expect("a duration"));

        for duration in durations {
            assert_eq!(
                last.checked_add(&duration),
                Err(OperationError::DateRange),
                "{duration}"
            );
            assert_eq!(
                first.checked_sub(&duration),
                Err(OperationError::DateRange),
                "{duration}"
            );
        }
        assert_eq!(
            parse(K::DateTime, "9999-12-30T23:59:59")
                .checked_add(&"P1D".parse().expect("a duration"))
                .map(|x| x.to_string()),
            Ok("9999-12-31T23:59:59".to_string())
        );
        assert_eq!(
            parse(K::DateTime, "9999-01-31T00:00:00")
                .checked_add(&"P239976M".parse().expect("a duration")),
            Err(OperationError::DateRange)
        );
        assert_eq!(
            parse(K::DateTime, "0000-01-31T00:00:00")
                .checked_add(&"P9999Y".parse().expect("a duration"))
                .map(|x| x.to_string()),
            Ok("9999-01-31T00:00:00".to_string())
        );
    }

    #[test]
    fn adds_only_to_the_kinds_that_define_it() {
        let one_day = "P1D".parse::<Duration>().expect("a duration");
        let one_month = "P1M".parse::<Duration>().expect("a duration");

        for (kind, text) in [
            (K::GYear, "2000"),
            (K::GMonthDay, "--02-29"),
            (K::GDay, "---01"),
        ] {
            let value = parse(kind, text);

            assert_eq!(
                value.checked_add(&one_day),
                Err(OperationError::WrongKind),
                "{text}"
            );
            assert_eq!(value.adjust(None), Err(OperationError::WrongKind), "{text}");
            assert_eq!(
                value.duration_since(&value, 0),
                Err(OperationError::WrongKind),
                "{text}"
            );
        }
        assert_eq!(
            parse(K::Time, "10:00:00").checked_add(&one_month),
            Err(OperationError::WrongKind)
        );
    }

    #[test]
    fn subtracts_values_with_the_implicit_time_zone() {
        // kind, left, right, implicit offset, result
        let table = [
            (
                K::DateTime,
                "2000-10-30T06:12:00",
                "1999-11-28T09:00:00Z",
                -300,
                "P337DT2H12M",
            ),
            (K::Date, "2000-10-30", "1999-11-28", 0, "P337D"),
            (K::Date, "2000-10-30", "1999-11-28Z", 300, "P336DT19H"),
            (K::Date, "2000-10-15-05:00", "2000-10-10+02:00", 0, "P5DT7H"),
            (K::Time, "11:12:00Z", "04:00:00", -300, "PT2H12M"),
            (K::Time, "11:00:00-05:00", "21:30:00+05:30", -300, "PT0S"),
            (K::Time, "17:00:00-06:00", "08:00:00+09:00", -300, "P1D"),
            (K::Time, "24:00:00", "23:59:59", -300, "-PT23H59M59S"),
            (
                K::DateTime,
                "2000-01-01T00:00:00.5Z",
                "2000-01-01T00:00:00Z",
                0,
                "PT0.5S",
            ),
            (
                K::DateTime,
                "9999-12-31T23:59:59-14:00",
                "-9999-01-01T00:00:00+14:00",
                0,
                "P7304485DT3H59M59S",
            ),
        ];

        for (kind, left, right, implicit, result) in table {
            let (a, b) = (parse(kind, left), parse(kind, right));

            assert_eq!(
                a.duration_since(&b, implicit).map(|x| x.to_string()),
                Ok(result.to_string()),
                "{left} - {right}"
            );
        }
        assert_eq!(
            parse(K::Date, "2000-01-01")
                .duration_since(&parse(K::DateTime, "2000-01-01T00:00:00"), 0),
            Err(OperationError::WrongKind)
        );
        assert_eq!(
            parse(K::Date, "2000-01-01").duration_since(&parse(K::Date, "2000-01-01"), 841),
            Err(OperationError::InvalidTimeZone)
        );
    }

    #[test]
    fn adjusts_the_time_zone_as_the_specification_does() {
        // kind, value, new offset, result
        let table = [
            (
                K::DateTime,
                "2002-03-07T10:00:00",
                Some(-300),
                "2002-03-07T10:00:00-05:00",
            ),
            (
                K::DateTime,
                "2002-03-07T10:00:00-07:00",
                Some(-300),
                "2002-03-07T12:00:00-05:00",
            ),
            (
                K::DateTime,
                "2002-03-07T10:00:00-07:00",
                Some(-600),
                "2002-03-07T07:00:00-10:00",
            ),
            (
                K::DateTime,
                "2002-03-07T10:00:00-07:00",
                Some(600),
                "2002-03-08T03:00:00+10:00",
            ),
            (
                K::DateTime,
                "2002-03-07T00:00:00+01:00",
                Some(-480),
                "2002-03-06T15:00:00-08:00",
            ),
            (
                K::DateTime,
                "2002-03-07T10:00:00",
                None,
                "2002-03-07T10:00:00",
            ),
            (
                K::DateTime,
                "2002-03-07T10:00:00-07:00",
                None,
                "2002-03-07T10:00:00",
            ),
            (
                K::DateTime,
                "2002-03-07T10:00:00Z",
                Some(0),
                "2002-03-07T10:00:00Z",
            ),
            (K::Date, "2002-03-07", Some(-300), "2002-03-07-05:00"),
            (K::Date, "2002-03-07-07:00", Some(-300), "2002-03-07-05:00"),
            (K::Date, "2002-03-07-07:00", Some(-600), "2002-03-06-10:00"),
            (K::Date, "2002-03-07-07:00", None, "2002-03-07"),
            (K::Time, "10:00:00-07:00", Some(600), "03:00:00+10:00"),
            (K::Time, "10:00:00", Some(60), "10:00:00+01:00"),
            (K::Time, "00:30:00+01:00", Some(0), "23:30:00Z"),
        ];

        for (kind, text, offset, result) in table {
            let value = parse(kind, text);

            assert_eq!(
                value.adjust(offset).map(|x| x.to_string()),
                Ok(result.to_string()),
                "{text}"
            );
        }
    }

    #[test]
    fn refuses_a_wrong_time_zone_and_a_result_out_of_range() {
        let value = parse(K::DateTime, "2000-01-01T00:00:00");

        assert_eq!(
            value.adjust(Some(841)),
            Err(OperationError::InvalidTimeZone)
        );
        assert_eq!(
            value.adjust(Some(-841)),
            Err(OperationError::InvalidTimeZone)
        );
        assert!(value.adjust(Some(840)).is_ok());
        assert!(value.adjust(Some(-840)).is_ok());

        let zoned = parse(K::DateTime, "2000-01-01T00:00:00Z");
        for offset in [i16::MIN, i16::MAX] {
            assert_eq!(
                value.adjust(Some(offset)),
                Err(OperationError::InvalidTimeZone)
            );
            assert_eq!(
                zoned.adjust(Some(offset)),
                Err(OperationError::InvalidTimeZone)
            );
            assert_eq!(
                value.duration_since(&value, offset),
                Err(OperationError::InvalidTimeZone)
            );
        }
        assert_eq!(
            parse(K::DateTime, "9999-12-31T23:00:00-14:00").adjust(Some(840)),
            Err(OperationError::DateRange)
        );
        assert_eq!(
            parse(K::DateTime, "-9999-01-01T00:00:00+14:00").adjust(Some(-840)),
            Err(OperationError::DateRange)
        );
    }

    #[test]
    fn sets_the_time_zone_without_converting() {
        let table = [
            (
                K::DateTime,
                "2000-01-01T10:00:00",
                Some(60),
                "2000-01-01T10:00:00+01:00",
            ),
            (
                K::DateTime,
                "2000-01-01T10:00:00Z",
                Some(-90),
                "2000-01-01T10:00:00-01:30",
            ),
            (
                K::DateTime,
                "2000-01-01T10:00:00+05:00",
                None,
                "2000-01-01T10:00:00",
            ),
            (K::GYear, "2000", Some(840), "2000+14:00"),
            (K::GMonthDay, "--02-29+01:00", Some(0), "--02-29Z"),
            (K::Time, "10:00:00", Some(-840), "10:00:00-14:00"),
        ];

        for (kind, text, offset, result) in table {
            let value = parse(kind, text)
                .with_offset(offset)
                .expect("a valid offset");

            assert_eq!(value.to_string(), result, "{text}");
            assert_eq!(value.kind(), kind);
        }

        for offset in [841, -841, i16::MIN, i16::MAX] {
            assert_eq!(
                parse(K::GYear, "2000").with_offset(Some(offset)),
                Err(OperationError::InvalidTimeZone)
            );
        }
    }

    #[test]
    fn converts_to_the_kinds_that_have_the_parts() {
        let table = [
            (
                K::DateTime,
                "2002-10-29T17:30:15.5+01:00",
                K::DateTime,
                "2002-10-29T17:30:15.5+01:00",
            ),
            (
                K::DateTime,
                "2002-10-29T17:30:15.5+01:00",
                K::Date,
                "2002-10-29+01:00",
            ),
            (
                K::DateTime,
                "2002-10-29T17:30:15.5+01:00",
                K::Time,
                "17:30:15.5+01:00",
            ),
            (
                K::DateTime,
                "2002-10-29T17:30:15.5+01:00",
                K::GYearMonth,
                "2002-10+01:00",
            ),
            (
                K::DateTime,
                "2002-10-29T17:30:15.5+01:00",
                K::GYear,
                "2002+01:00",
            ),
            (
                K::DateTime,
                "2002-10-29T17:30:15.5+01:00",
                K::GMonthDay,
                "--10-29+01:00",
            ),
            (
                K::DateTime,
                "2002-10-29T17:30:15.5+01:00",
                K::GMonth,
                "--10+01:00",
            ),
            (
                K::DateTime,
                "2002-10-29T17:30:15.5+01:00",
                K::GDay,
                "---29+01:00",
            ),
            (K::DateTime, "2000-02-29T10:00:00", K::GMonth, "--02"),
            (K::DateTime, "2001-02-28T10:00:00", K::GYearMonth, "2001-02"),
            (
                K::DateTime,
                "9999-12-31T23:59:59.999999999-14:00",
                K::GYear,
                "9999-14:00",
            ),
            (K::DateTime, "-9999-01-01T00:00:00", K::GMonthDay, "--01-01"),
            (K::Date, "2002-10-29Z", K::DateTime, "2002-10-29T00:00:00Z"),
            (K::Date, "2002-10-29Z", K::GMonthDay, "--10-29Z"),
            (K::Date, "2002-10-29Z", K::GDay, "---29Z"),
            (K::GYear, "2002", K::GYear, "2002"),
        ];

        for (from, text, to, result) in table {
            let value = parse(from, text).with_kind(to).expect("a possible kind");

            assert_eq!(value, parse(to, result), "{text} to {to:?}");
            assert_eq!(value.kind(), to, "{text}");
        }
    }

    #[test]
    fn refuses_a_kind_the_value_has_not_the_parts_for() {
        let table = [
            (K::Date, "2002-10-29", K::Time),
            (K::Time, "17:30:15", K::DateTime),
            (K::Time, "17:30:15", K::Date),
            (K::GYearMonth, "2002-10", K::GYear),
            (K::GYear, "2002", K::GYearMonth),
            (K::GMonthDay, "--10-29", K::GDay),
        ];

        for (from, text, to) in table {
            assert_eq!(
                parse(from, text).with_kind(to),
                Err(OperationError::WrongKind),
                "{text} to {to:?}"
            );
        }
    }

    #[test]
    fn combines_a_date_and_a_time() {
        let date = parse(K::Date, "2002-10-29+05:00");
        let time = parse(K::Time, "17:30:15.5Z");

        assert_eq!(
            DateTime::combine(&date, &time, Some(-60)).map(|x| x.to_string()),
            Ok("2002-10-29T17:30:15.5-01:00".to_owned())
        );
        assert_eq!(
            DateTime::combine(&date, &time, None).map(|x| x.to_string()),
            Ok("2002-10-29T17:30:15.5".to_owned())
        );
        assert_eq!(
            DateTime::combine(&date, &time, Some(841)),
            Err(OperationError::InvalidTimeZone)
        );
        assert_eq!(
            DateTime::combine(&time, &date, None),
            Err(OperationError::WrongKind)
        );
    }

    fn parse(kind: DateTimeKind, text: &str) -> DateTime {
        DateTime::parse(kind, text).expect("a valid value")
    }

    fn hash_of(value: &DateTime) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);

        hasher.finish()
    }
}
