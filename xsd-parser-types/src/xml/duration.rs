use std::cmp::Ordering;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::ops::Neg;
use std::str::FromStr;

use jiff::civil::Date;
use jiff::{SignedDuration, Span};
use num_traits::ToPrimitive;

use super::date_time::{moment_nanos, signed_duration};
use super::{DataTypeError, OperationError};

/// An `xs:duration`, which is also the value of `xs:yearMonthDuration` and
/// `xs:dayTimeDuration`.
///
/// A duration has a number of months as `i64` and a time as a number of seconds as `i64` plus
/// up to 9 fraction digits. Both parts have the same sign. `==` and `Hash` compare both parts,
/// so `P1Y` equals `P12M`. [`compare`](Self::compare) gives the order of XSD, which is not
/// total: `P1M` and `P30D` have none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Duration {
    months: i64,
    time: SignedDuration,
}

const NANOS_PER_SECOND: i128 = 1_000_000_000;

/// Four reference dates of the specification, as year and month of the first day.
const REFERENCES: [(i16, i8); 4] = [(1696, 9), (1697, 2), (1903, 3), (1903, 7)];

/// 400 years are 4,800 months and 146,097 days, so a whole number of them moves a date to
/// the same day of the year 400 years later.
const CYCLE_MONTHS: i64 = 4_800;
const CYCLE_NANOSECONDS: i128 = 146_097 * 86_400 * NANOS_PER_SECOND;

/// The longest time part: `i64::MAX` seconds and 9 fraction digits.
const MAX_NANOSECONDS: i128 = (i64::MAX as i128 + 1) * NANOS_PER_SECOND - 1;

impl Duration {
    /// Returns the length in months, which is negative for a negative duration.
    #[must_use]
    pub fn months(&self) -> i64 {
        self.months
    }

    /// Returns the whole seconds of the time part, which is negative for a negative duration.
    #[must_use]
    pub fn seconds(&self) -> i64 {
        self.time.as_secs()
    }

    /// Returns the nanoseconds after the whole seconds, with the sign of the duration.
    #[must_use]
    pub fn nanoseconds(&self) -> i32 {
        self.time.subsec_nanos()
    }

    /// Returns a duration of `minutes`, which is the length of a time zone offset.
    #[must_use]
    pub fn from_minutes(minutes: i16) -> Self {
        Self {
            months: 0,
            time: SignedDuration::from_mins(i64::from(minutes)),
        }
    }

    /// Returns the duration without its time part, the value of `xs:yearMonthDuration`.
    #[must_use]
    pub fn year_month_part(&self) -> Self {
        Self {
            months: self.months,
            time: SignedDuration::ZERO,
        }
    }

    /// Returns the duration without its months, the value of `xs:dayTimeDuration`.
    #[must_use]
    pub fn day_time_part(&self) -> Self {
        Self {
            months: 0,
            time: self.time,
        }
    }

    /// Returns `true` if the duration is zero long.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.months == 0 && self.time.is_zero()
    }

    /// Returns the order of XSD, or `None` if there is none.
    ///
    /// A duration is smaller than another one only if it is smaller after adding both to each
    /// of four reference dates. Whole cycles of 400 years are taken out first, so no calendar
    /// limit applies. The result is `Equal` exactly if `==` holds.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Option<Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        }

        let mut result = None;
        for (year, month) in REFERENCES {
            let reference = Date::new(year, month, 1).ok()?;
            let order = self.position(reference)?.cmp(&other.position(reference)?);
            if order == Ordering::Equal || result.is_some_and(|x| x != order) {
                return None;
            }
            result = Some(order);
        }

        result
    }

    /// Adds `rhs`, months and time separately.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::DurationRange`] if a part of the result is beyond the range,
    /// or if the two parts of the result would have different signs.
    pub fn checked_add(&self, rhs: &Self) -> Result<Self, OperationError> {
        let months = self.months.checked_add(rhs.months);
        let nanoseconds = self
            .total_nanoseconds()
            .checked_add(rhs.total_nanoseconds());

        Self::new(
            months.ok_or(OperationError::DurationRange)?,
            nanoseconds.ok_or(OperationError::DurationRange)?,
        )
    }

    /// Subtracts `rhs`, months and time separately.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::DurationRange`] as [`checked_add`](Self::checked_add).
    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, OperationError> {
        self.checked_add(&-rhs)
    }

    /// Multiplies both parts with `factor`. The months are rounded to the nearest month, half
    /// up, and the time to the nanosecond. A whole `factor` that fits an `i64` is exact.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::NotANumber`] for `NaN`, and
    /// [`OperationError::DurationRange`] if the result is beyond the range.
    pub fn checked_mul(&self, factor: f64) -> Result<Self, OperationError> {
        match whole(factor) {
            Some(factor) => self.multiply(factor),
            None => self.scale(factor, |x| x * factor),
        }
    }

    /// Divides both parts by `divisor`, rounded as [`checked_mul`](Self::checked_mul). A whole
    /// `divisor` that fits an `i64` is divided without `f64`.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::NotANumber`] for `NaN`, and
    /// [`OperationError::DurationRange`] if the result is beyond the range, also for a
    /// division by zero.
    pub fn checked_div(&self, divisor: f64) -> Result<Self, OperationError> {
        match whole(divisor) {
            Some(0) => Err(OperationError::DurationRange),
            Some(divisor) => self.divide(divisor),
            None => self.scale(divisor, |x| x / divisor),
        }
    }

    /// Returns the time part in nanoseconds.
    pub(super) fn total_nanoseconds(&self) -> i128 {
        self.time.as_nanos()
    }

    /// Builds a duration from its parts, if they are in range and have the same sign.
    pub(super) fn new(months: i64, nanoseconds: i128) -> Result<Self, OperationError> {
        if months == i64::MIN
            || nanoseconds.unsigned_abs() > MAX_NANOSECONDS.unsigned_abs()
            || (months < 0 && nanoseconds > 0)
            || (months > 0 && nanoseconds < 0)
        {
            return Err(OperationError::DurationRange);
        }

        Ok(Self {
            months,
            time: signed_duration(nanoseconds).ok_or(OperationError::DurationRange)?,
        })
    }

    /// The time of `reference` moved by this duration, as nanoseconds on a fixed time line.
    fn position(&self, reference: Date) -> Option<i128> {
        let nanoseconds = self.total_nanoseconds();
        let cycles = i128::from(self.months / CYCLE_MONTHS) + nanoseconds / CYCLE_NANOSECONDS;
        let months = Span::new().try_months(self.months % CYCLE_MONTHS).ok()?;
        let rest = nanoseconds % CYCLE_NANOSECONDS;
        let time = signed_duration(rest)?;
        let local = reference
            .at(0, 0, 0, 0)
            .checked_add(months)
            .ok()?
            .checked_add(time)
            .ok()?;

        Some(moment_nanos(local) + cycles * CYCLE_NANOSECONDS)
    }

    /// Multiplies by a whole number without leaving the integers.
    fn multiply(&self, factor: i64) -> Result<Self, OperationError> {
        let factor = i128::from(factor);
        let months = i64::try_from(i128::from(self.months) * factor)
            .map_err(|_| OperationError::DurationRange)?;
        let nanoseconds = self
            .total_nanoseconds()
            .checked_mul(factor)
            .ok_or(OperationError::DurationRange)?;

        Self::new(months, nanoseconds)
    }

    /// Divides by a whole number that is not zero, rounded as [`scale`](Self::scale) does.
    fn divide(&self, divisor: i64) -> Result<Self, OperationError> {
        let sign = i128::from(divisor.signum());
        let divisor = i128::from(divisor).abs();
        let months = (2 * i128::from(self.months) * sign + divisor).div_euclid(2 * divisor);
        let nanoseconds = self.total_nanoseconds() * sign;
        let nanoseconds = (2 * nanoseconds.abs() + divisor) / (2 * divisor) * nanoseconds.signum();

        Self::new(
            i64::try_from(months).map_err(|_| OperationError::DurationRange)?,
            nanoseconds,
        )
    }

    fn scale<F>(&self, factor: f64, operation: F) -> Result<Self, OperationError>
    where
        F: Fn(f64) -> f64,
    {
        if factor.is_nan() {
            return Err(OperationError::NotANumber);
        }

        let months = (operation(self.months.to_f64().unwrap_or_default()) + 0.5).floor();
        let nanoseconds = operation(self.total_nanoseconds().to_f64().unwrap_or_default()).round();

        Self::new(
            months.to_i64().ok_or(OperationError::DurationRange)?,
            nanoseconds.to_i128().ok_or(OperationError::DurationRange)?,
        )
    }
}

impl FromStr for Duration {
    type Err = DataTypeError;

    /// Reads the lexical form of `xs:duration`: an optional minus, `P`, and the parts
    /// `nY`, `nM`, `nD`, then `T` with `nH`, `nM` and `n.nS`, in this order, at least one of
    /// them. Parts may have any number of digits as long as the sum fits.
    ///
    /// # Errors
    ///
    /// Returns [`DataTypeError::Invalid`] for any other text, and
    /// [`DataTypeError::NotSupported`] for a duration beyond the range or with more than 9
    /// fraction digits of the seconds.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (negative, rest) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let rest = rest.strip_prefix('P').ok_or(DataTypeError::Invalid)?;
        let (date, time) = match rest.split_once('T') {
            Some((date, time)) => (date, Some(time)),
            None => (rest, None),
        };

        let [years, months, days] = components(date, *b"YMD")?;
        let [hours, minutes, seconds] = match time {
            Some(time) if !time.is_empty() => components(time, *b"HMS")?,
            Some(_) => return Err(DataTypeError::Invalid),
            None => [None; 3],
        };
        if [years, months, days, hours, minutes, seconds]
            .iter()
            .all(Option::is_none)
        {
            return Err(DataTypeError::Invalid);
        }

        let number = |x: Option<&str>| match x {
            Some(x) => x.parse::<u128>().map_err(|_| DataTypeError::NotSupported),
            None => Ok(0),
        };
        let (seconds, fraction) = seconds.map_or((None, ""), |x| {
            let (whole, fraction) = x.split_once('.').unwrap_or((x, ""));

            (Some(whole), fraction.trim_end_matches('0'))
        });
        if fraction.len() > 9 {
            return Err(DataTypeError::NotSupported);
        }

        let date = [number(years)?, number(months)?, number(days)?];
        let time = [number(hours)?, number(minutes)?, number(seconds)?];
        let fraction = number(Some(&format!("{fraction:0<9}")))?;
        let (months, nanoseconds) =
            totals(date, time, fraction).ok_or(DataTypeError::NotSupported)?;
        let (months, nanoseconds) = if negative {
            (-months, -nanoseconds)
        } else {
            (months, nanoseconds)
        };

        Duration::new(months, nanoseconds).map_err(|_| DataTypeError::NotSupported)
    }
}

impl Display for Duration {
    /// Writes the form of the cast to `xs:string`, for example `P1Y2M3DT4H5M6.5S`, and `PT0S`
    /// for zero.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        if self.is_zero() {
            return f.write_str("PT0S");
        }

        let negative = self.months < 0 || self.time.is_negative();
        let months = self.months.unsigned_abs();
        let nanoseconds = self.total_nanoseconds().unsigned_abs();
        let seconds = nanoseconds / 1_000_000_000;
        let fraction = nanoseconds % 1_000_000_000;

        let (mut date, mut time) = (String::new(), String::new());
        push_part(&mut date, u128::from(months / 12), 'Y');
        push_part(&mut date, u128::from(months % 12), 'M');
        push_part(&mut date, seconds / 86_400, 'D');
        push_part(&mut time, seconds / 3_600 % 24, 'H');
        push_part(&mut time, seconds / 60 % 60, 'M');
        if !seconds.is_multiple_of(60) || fraction != 0 {
            time.push_str(&(seconds % 60).to_string());
            if fraction != 0 {
                time.push_str(format!(".{fraction:09}").trim_end_matches('0'));
            }
            time.push('S');
        }

        let sign = if negative { "-" } else { "" };
        let separator = if time.is_empty() { "" } else { "T" };

        write!(f, "{sign}P{date}{separator}{time}")
    }
}

impl Neg for &Duration {
    type Output = Duration;

    fn neg(self) -> Duration {
        Duration {
            months: -self.months,
            time: -self.time,
        }
    }
}

/// The value of `factor` if it is a whole number that fits an `i64`.
fn whole(factor: f64) -> Option<i64> {
    if factor.fract() == 0.0 {
        factor.to_i64()
    } else {
        None
    }
}

fn push_part(text: &mut String, value: u128, designator: char) {
    if value != 0 {
        text.push_str(&value.to_string());
        text.push(designator);
    }
}

/// Adds the parts of a duration to the months and the nanoseconds, or returns `None` if one
/// of them is beyond the range of the type of its sum.
fn totals(date: [u128; 3], time: [u128; 3], fraction: u128) -> Option<(i64, i128)> {
    let [years, months, days] = date;
    let [hours, minutes, seconds] = time;

    let months = years.checked_mul(12)?.checked_add(months)?;
    let seconds = days
        .checked_mul(86_400)?
        .checked_add(hours.checked_mul(3_600)?)?
        .checked_add(minutes.checked_mul(60)?)?
        .checked_add(seconds)?;
    let nanoseconds = seconds.checked_mul(1_000_000_000)?.checked_add(fraction)?;

    Some((
        i64::try_from(months).ok()?,
        i128::try_from(nanoseconds).ok()?,
    ))
}

/// Splits `text` into the numbers in front of the designators, which have to come in the
/// order of `designators`. A number with a point is only valid before the last designator.
fn components<const N: usize>(
    text: &str,
    designators: [u8; N],
) -> Result<[Option<&str>; N], DataTypeError> {
    let mut result = [None; N];
    let mut next = 0;
    let mut rest = text;

    while !rest.is_empty() {
        let end = rest
            .find(|x: char| !x.is_ascii_digit() && x != '.')
            .ok_or(DataTypeError::Invalid)?;
        let (number, tail) = rest.split_at(end);
        let designator = tail.bytes().next().ok_or(DataTypeError::Invalid)?;
        let index = designators
            .get(next..)
            .and_then(|x| x.iter().position(|x| *x == designator))
            .ok_or(DataTypeError::Invalid)?
            + next;
        let is_seconds = index + 1 == N && designator == b'S';
        let digits = |x: &str| !x.is_empty() && x.bytes().all(|x| x.is_ascii_digit());
        let valid = match number.split_once('.') {
            Some((whole, fraction)) => is_seconds && digits(whole) && digits(fraction),
            None => digits(number),
        };
        if !valid {
            return Err(DataTypeError::Invalid);
        }

        result[index] = Some(number);
        next = index + 1;
        rest = tail.get(1..).ok_or(DataTypeError::Invalid)?;
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    use super::{DataTypeError, Duration, OperationError};

    #[test]
    fn reads_and_writes_the_lexical_form() {
        // text, written back
        let table = [
            ("P1Y2M3DT4H5M6.5S", "P1Y2M3DT4H5M6.5S"),
            ("P12M", "P1Y"),
            ("-P1Y", "-P1Y"),
            ("PT0S", "PT0S"),
            ("P0D", "PT0S"),
            ("-P0Y", "PT0S"),
            ("PT36H", "P1DT12H"),
            ("PT60S", "PT1M"),
            ("P0001Y", "P1Y"),
            ("PT1.50S", "PT1.5S"),
            ("PT0.000000001S", "PT0.000000001S"),
            ("-PT5S", "-PT5S"),
            ("P1DT0.5S", "P1DT0.5S"),
            ("PT0001H", "PT1H"),
        ];

        for (text, written) in table {
            assert_eq!(parse(text).to_string(), written, "{text}");
        }
    }

    #[test]
    fn rejects_text_that_is_no_duration() {
        let table = [
            "",
            "P",
            "PT",
            "-P",
            "P1YT",
            "P1Y2",
            "P1M1Y",
            "P1.5Y",
            "PT.5S",
            "PT5.S",
            "1Y",
            "P-1Y",
            "PT1H2D",
            "p1y",
            "P 1Y",
            "PT1S1M",
            "+P1Y",
            "P1Y ",
            " P1Y",
            "PT1,5S",
            "P1Y2M3DT",
            "P1_0Y",
            "P\u{ff11}Y",
        ];

        for text in table {
            assert_eq!(
                text.parse::<Duration>(),
                Err(DataTypeError::Invalid),
                "{text:?}"
            );
        }
    }

    #[test]
    fn limits_the_months_and_the_seconds() {
        let ok = [
            "P768614336404564650Y7M",
            "PT9223372036854775807S",
            "PT9223372036854775807.999999999S",
            "PT0.123456789S",
            "PT0.1234567890S",
            "-P768614336404564650Y7M",
        ];
        let beyond = [
            "P768614336404564650Y8M",
            "PT9223372036854775808S",
            "P106751991167301D",
            "PT0.1234567891S",
            &format!("P{}Y", "9".repeat(50)),
            &format!("PT{}S", "9".repeat(50)),
        ];

        for text in ok {
            assert!(text.parse::<Duration>().is_ok(), "{text}");
        }
        for text in beyond {
            assert_eq!(
                text.parse::<Duration>(),
                Err(DataTypeError::NotSupported),
                "{text}"
            );
        }
        assert_eq!(
            format!("P{}Y5", "9".repeat(50)).parse::<Duration>(),
            Err(DataTypeError::Invalid)
        );
    }

    #[test]
    fn gives_the_parts() {
        let duration = parse("-P1Y2MT1M0.5S");

        assert_eq!(duration.months(), -14);
        assert_eq!(duration.seconds(), -60);
        assert_eq!(duration.nanoseconds(), -500_000_000);
        assert!(!duration.is_zero());
        assert!(parse("P0Y").is_zero());
    }

    #[test]
    fn compares_equal_values_equal() {
        let table = [
            ("P1Y", "P12M"),
            ("PT24H", "P1D"),
            ("PT0S", "-P0M"),
            ("PT1.0S", "PT1S"),
        ];

        for (left, right) in table {
            let (left, right) = (parse(left), parse(right));

            assert_eq!(left, right);
            assert_eq!(left.compare(&right), Some(Ordering::Equal));
            assert_eq!(hash_of(&left), hash_of(&right));
        }
    }

    #[test]
    fn orders_as_the_specification_does() {
        // left, right, order
        let table = [
            ("P1Y", "P364D", Some(Ordering::Greater)),
            ("P1Y", "P365D", None),
            ("P1Y", "P366D", None),
            ("P1Y", "P367D", Some(Ordering::Less)),
            ("P1M", "P27D", Some(Ordering::Greater)),
            ("P1M", "P28D", None),
            ("P1M", "P30D", None),
            ("P1M", "P31D", None),
            ("P1M", "P32D", Some(Ordering::Less)),
            ("P2M", "P1M", Some(Ordering::Greater)),
            ("-P1M", "P1M", Some(Ordering::Less)),
            ("-P1Y", "-P364D", Some(Ordering::Less)),
            (
                "P768614336404564650Y",
                "P768614336404564649Y",
                Some(Ordering::Greater),
            ),
            (
                "PT9223372036854775807S",
                "P768614336404564650Y",
                Some(Ordering::Less),
            ),
            (
                "P768614336404564650Y",
                "PT9223372036854775807S",
                Some(Ordering::Greater),
            ),
            ("PT0.000000001S", "PT0S", Some(Ordering::Greater)),
        ];

        for (left, right, order) in table {
            let (a, b) = (parse(left), parse(right));

            assert_eq!(a.compare(&b), order, "{left} <=> {right}");
            assert_eq!(
                b.compare(&a),
                order.map(Ordering::reverse),
                "{right} <=> {left}"
            );
            assert!(!(a == b), "{left} == {right}");
        }
    }

    #[test]
    fn adds_and_subtracts_the_parts() {
        let table = [
            ("P2Y11M", "P3Y3M", "P6Y2M", "-P4M"),
            ("P2DT12H5M", "P5DT12H", "P8DT5M", "-P2DT23H55M"),
            ("PT0.7S", "PT0.5S", "PT1.2S", "PT0.2S"),
        ];

        for (left, right, sum, difference) in table {
            let (a, b) = (parse(left), parse(right));

            assert_eq!(a.checked_add(&b), Ok(parse(sum)), "{left} + {right}");
            assert_eq!(a.checked_sub(&b), Ok(parse(difference)), "{left} - {right}");
        }
    }

    #[test]
    fn refuses_a_result_out_of_range_or_with_mixed_signs() {
        let max_months = parse("P768614336404564650Y7M");
        let max_seconds = parse("PT9223372036854775807S");

        assert_eq!(
            max_months.checked_add(&parse("P1M")),
            Err(OperationError::DurationRange)
        );
        assert_eq!(
            max_seconds.checked_add(&parse("PT1S")),
            Err(OperationError::DurationRange)
        );
        assert_eq!(
            parse("P1Y").checked_sub(&parse("PT1S")),
            Err(OperationError::DurationRange)
        );
        assert_eq!(
            parse("-P1Y").checked_add(&parse("PT1S")),
            Err(OperationError::DurationRange)
        );
    }

    #[test]
    fn scales_with_the_examples_of_the_specification() {
        let products = [("P2Y11M", 2.3, "P6Y9M"), ("PT2H10M", 2.1, "PT4H33M")];
        let quotients = [
            ("P2Y11M", 1.5, "P1Y11M"),
            ("P1DT2H30M10.5S", 1.5, "PT17H40M7S"),
        ];

        for (text, factor, product) in products {
            assert_eq!(
                parse(text).checked_mul(factor),
                Ok(parse(product)),
                "{text} * {factor}"
            );
        }
        for (text, divisor, quotient) in quotients {
            assert_eq!(
                parse(text).checked_div(divisor),
                Ok(parse(quotient)),
                "{text} / {divisor}"
            );
        }
    }

    #[test]
    fn scales_at_the_edges() {
        let one_year = parse("P1Y");

        assert_eq!(one_year.checked_mul(0.0), Ok(parse("PT0S")));
        assert_eq!(one_year.checked_mul(-1.0), Ok(parse("-P1Y")));
        assert_eq!(one_year.checked_div(f64::INFINITY), Ok(parse("PT0S")));
        assert_eq!(
            one_year.checked_mul(f64::NAN),
            Err(OperationError::NotANumber)
        );
        assert_eq!(
            one_year.checked_div(f64::NAN),
            Err(OperationError::NotANumber)
        );
        assert_eq!(
            one_year.checked_mul(f64::INFINITY),
            Err(OperationError::DurationRange)
        );
        assert_eq!(
            one_year.checked_div(0.0),
            Err(OperationError::DurationRange)
        );
        assert_eq!(
            parse("PT0S").checked_div(0.0),
            Err(OperationError::DurationRange)
        );
        assert_eq!(
            one_year.checked_mul(1e300),
            Err(OperationError::DurationRange)
        );
        assert_eq!(parse("P1M").checked_mul(0.5), Ok(parse("P1M")));
        assert_eq!(parse("-P1M").checked_mul(0.5), Ok(parse("PT0S")));
    }

    #[test]
    fn scales_by_a_factor_beyond_the_range_of_the_time() {
        let tiny = parse("PT0.000000001S");

        for factor in [-(2f64.powi(127)), 2f64.powi(127)] {
            assert_eq!(
                tiny.checked_mul(factor),
                Err(OperationError::DurationRange),
                "{factor}"
            );
        }
    }

    #[test]
    fn scales_by_a_whole_number_without_rounding() {
        // text, factor, product, quotient
        let table = [
            (
                "P365DT1.000000001S",
                1.0,
                "P365DT1.000000001S",
                "P365DT1.000000001S",
            ),
            ("P10000DT0.001S", 1.0, "P10000DT0.001S", "P10000DT0.001S"),
            (
                "P768614336404564650Y7M",
                1.0,
                "P768614336404564650Y7M",
                "P768614336404564650Y7M",
            ),
            (
                "PT9223372036854775807S",
                1.0,
                "PT9223372036854775807S",
                "PT9223372036854775807S",
            ),
            (
                "P4503599627370497M",
                1.0,
                "P4503599627370497M",
                "P4503599627370497M",
            ),
            (
                "P1Y1DT0.000000003S",
                3.0,
                "P3Y3DT0.000000009S",
                "P4MT8H0.000000001S",
            ),
            ("P5M", -2.0, "-P10M", "-P2M"),
        ];

        for (text, factor, product, quotient) in table {
            assert_eq!(
                parse(text).checked_mul(factor),
                Ok(parse(product)),
                "{text} * {factor}"
            );
            assert_eq!(
                parse(text).checked_div(factor),
                Ok(parse(quotient)),
                "{text} / {factor}"
            );
        }
    }

    #[test]
    fn builds_a_duration_from_minutes_and_keeps_one_part() {
        for (minutes, text) in [
            (0, "PT0S"),
            (90, "PT1H30M"),
            (-840, "-PT14H"),
            (i16::MIN, "-P22DT18H8M"),
        ] {
            assert_eq!(Duration::from_minutes(minutes).to_string(), text);
        }

        let value = parse("P1Y2MT3.5S");

        assert_eq!(value.year_month_part(), parse("P1Y2M"));
        assert_eq!(value.day_time_part(), parse("PT3.5S"));
        assert_eq!(parse("-P1DT1S").year_month_part(), parse("PT0S"));
        assert_eq!(parse("-P1Y").day_time_part(), parse("PT0S"));
    }

    fn parse(text: &str) -> Duration {
        text.parse().expect("a valid duration")
    }

    fn hash_of(value: &Duration) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);

        hasher.finish()
    }
}
