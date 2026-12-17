use std::cmp::Ordering;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::ops::Neg;
use std::str::FromStr;

use num_traits::{FromPrimitive, ToPrimitive};
use rust_decimal::{Decimal as Inner, RoundingStrategy};

use crate::facets::split_decimal;

use super::{DataTypeError, Integer, OperationError};

/// An `xs:decimal` with a fixed number of digits.
///
/// A value has at most [`Decimal::MAX_FRACTION_DIGITS`] fraction digits, and without the
/// point it is below 2^96, after the leading zeros and the trailing zeros of the fraction are
/// removed. `==`, `Hash` and the order compare the value, so `1.0` equals `1.00`.
///
/// Reading a text is exact. The result of a calculation is rounded to the digits a value
/// keeps, so `1` divided by `3` has 28 fraction digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Decimal(Inner);

impl Decimal {
    /// The number of fraction digits a value may have.
    pub const MAX_FRACTION_DIGITS: usize = 28;

    /// Returns `true` if the value has no fraction.
    #[must_use]
    pub fn is_integral(&self) -> bool {
        self.0.fract().is_zero()
    }

    /// Returns `true` if the value is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    /// Returns the value as an [`Integer`] if it has no fraction.
    #[must_use]
    pub fn to_integer(&self) -> Option<Integer> {
        if self.is_integral() {
            self.0.to_i128().map(Integer::from)
        } else {
            None
        }
    }

    /// Returns the absolute value.
    #[must_use]
    pub fn abs(&self) -> Self {
        Self(self.0.abs())
    }

    /// Rounds towards negative infinity.
    #[must_use]
    pub fn floor(&self) -> Self {
        Self(self.0.floor())
    }

    /// Rounds towards positive infinity.
    #[must_use]
    pub fn ceil(&self) -> Self {
        Self(self.0.ceil())
    }

    /// Rounds to the nearest whole number, a value halfway between two is rounded towards
    /// positive infinity.
    #[must_use]
    pub fn round(&self) -> Self {
        let strategy = if self.0.is_sign_negative() {
            RoundingStrategy::MidpointTowardZero
        } else {
            RoundingStrategy::MidpointAwayFromZero
        };

        Self(self.0.round_dp_with_strategy(0, strategy))
    }

    /// Drops the fraction, so the result is rounded towards zero.
    #[must_use]
    pub fn truncate(&self) -> Integer {
        Integer::from(self.0.trunc().to_i128().unwrap_or_default())
    }

    /// Returns the nearest `f64`.
    #[must_use]
    pub fn to_f64(&self) -> f64 {
        self.to_string().parse().unwrap_or_default()
    }

    /// Adds `rhs`.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::NumberRange`] if the result is beyond the range.
    pub fn checked_add(&self, rhs: &Self) -> Result<Self, OperationError> {
        self.0
            .checked_add(rhs.0)
            .map(Self)
            .ok_or(OperationError::NumberRange)
    }

    /// Subtracts `rhs`.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::NumberRange`] if the result is beyond the range.
    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, OperationError> {
        self.0
            .checked_sub(rhs.0)
            .map(Self)
            .ok_or(OperationError::NumberRange)
    }

    /// Multiplies with `rhs`.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::NumberRange`] if the result is beyond the range.
    pub fn checked_mul(&self, rhs: &Self) -> Result<Self, OperationError> {
        self.0
            .checked_mul(rhs.0)
            .map(Self)
            .ok_or(OperationError::NumberRange)
    }

    /// Divides by `rhs`.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::DivisionByZero`] if `rhs` is zero, and
    /// [`OperationError::NumberRange`] if the result is beyond the range.
    pub fn checked_div(&self, rhs: &Self) -> Result<Self, OperationError> {
        if rhs.is_zero() {
            return Err(OperationError::DivisionByZero);
        }

        self.0
            .checked_div(rhs.0)
            .map(Self)
            .ok_or(OperationError::NumberRange)
    }

    /// Returns the remainder of the division by `rhs`, with the sign of `self`.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::DivisionByZero`] if `rhs` is zero, and
    /// [`OperationError::NumberRange`] if the result is beyond the range.
    pub fn checked_rem(&self, rhs: &Self) -> Result<Self, OperationError> {
        if rhs.is_zero() {
            return Err(OperationError::DivisionByZero);
        }

        self.0
            .checked_rem(rhs.0)
            .map(Self)
            .ok_or(OperationError::NumberRange)
    }

    /// Compares the value with an integer exactly, also if the integer is beyond the range of
    /// a decimal.
    #[must_use]
    pub fn cmp_integer(&self, other: &Integer) -> Ordering {
        match Self::try_from(other) {
            Ok(other) => self.cmp(&other),
            Err(_) if other.is_negative() => Ordering::Greater,
            Err(_) => Ordering::Less,
        }
    }
}

impl FromStr for Decimal {
    type Err = DataTypeError;

    /// Reads the lexical form of `xs:decimal`: an optional sign, digits and an optional point
    /// with more digits, where one of the two parts may be empty but not both.
    ///
    /// # Errors
    ///
    /// Returns [`DataTypeError::Invalid`] for any other text, and
    /// [`DataTypeError::NotSupported`] for a value with more digits than [`Decimal`] keeps.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (integer, fraction) = split_decimal(text).ok_or(DataTypeError::Invalid)?;
        let negative = text.starts_with('-');

        let integer = integer.trim_start_matches('0');
        if fraction.len() > Self::MAX_FRACTION_DIGITS || integer.len() + fraction.len() > 29 {
            return Err(DataTypeError::NotSupported);
        }

        let digits = integer.bytes().chain(fraction.bytes());
        let value = digits.fold(0i128, |value, x| value * 10 + i128::from(x - b'0'));
        let value = if negative { -value } else { value };
        let scale = u32::try_from(fraction.len()).map_err(|_| DataTypeError::NotSupported)?;

        Inner::try_from_i128_with_scale(value, scale)
            .map(Self)
            .map_err(|_| DataTypeError::NotSupported)
    }
}

impl Display for Decimal {
    /// Writes the shortest form: `5` and not `5.0`, no point for an integral value.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        self.0.normalize().fmt(f)
    }
}

impl Neg for Decimal {
    type Output = Decimal;

    fn neg(self) -> Decimal {
        Self(-self.0)
    }
}

impl From<i64> for Decimal {
    fn from(value: i64) -> Self {
        Self(Inner::from(value))
    }
}

impl TryFrom<&Integer> for Decimal {
    type Error = OperationError;

    fn try_from(value: &Integer) -> Result<Self, Self::Error> {
        let value = value.to_i128().ok_or(OperationError::NumberRange)?;

        Inner::try_from_i128_with_scale(value, 0)
            .map(Self)
            .map_err(|_| OperationError::NumberRange)
    }
}

impl TryFrom<f64> for Decimal {
    type Error = OperationError;

    /// Converts a finite double.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::NumberRange`] for `NaN`, an infinity and a value beyond the
    /// range of a decimal.
    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Inner::from_f64(value)
            .map(Self)
            .ok_or(OperationError::NumberRange)
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    use super::{DataTypeError, Decimal, Integer, OperationError};

    #[test]
    fn reads_and_writes_the_lexical_form() {
        // text, written back
        let table = [
            ("0", "0"),
            ("0.0", "0"),
            ("-0", "0"),
            ("-0.00", "0"),
            ("1.50", "1.5"),
            ("5.0", "5"),
            (".5", "0.5"),
            ("1.", "1"),
            ("+1", "1"),
            ("007", "7"),
            ("100", "100"),
            ("-12.340", "-12.34"),
            (
                "0.0000000000000000000000000001",
                "0.0000000000000000000000000001",
            ),
            ("1.50000000000000000000000000000000000", "1.5"),
            (
                "79228162514264337593543950335",
                "79228162514264337593543950335",
            ),
            (
                "-79228162514264337593543950335",
                "-79228162514264337593543950335",
            ),
            (
                "7922816251426433759354395033.5",
                "7922816251426433759354395033.5",
            ),
        ];

        for (text, written) in table {
            assert_eq!(parse(text).to_string(), written, "{text}");
        }
    }

    #[test]
    fn rejects_text_that_is_no_decimal() {
        for text in [
            "", ".", "+", "-", "--1", "1e3", "1.2.3", "1 ", " 1", "INF", "NaN", "1,5", "0x1",
        ] {
            assert_eq!(
                text.parse::<Decimal>(),
                Err(DataTypeError::Invalid),
                "{text:?}"
            );
        }
    }

    #[test]
    fn limits_the_digits_of_the_value() {
        let beyond = [
            "0.00000000000000000000000000001",
            "79228162514264337593543950336",
            "-79228162514264337593543950336",
            "7922816251426433759354395033.6",
            "100000000000000000000000000000",
            "1.00000000000000000000000000001",
            "0.00000000000000000000000000000000000001",
        ];

        for text in beyond {
            assert_eq!(
                text.parse::<Decimal>(),
                Err(DataTypeError::NotSupported),
                "{text}"
            );
        }
        assert_eq!(parse(&format!("{}1", "0".repeat(1000))).to_string(), "1");
    }

    #[test]
    fn compares_the_value() {
        let (one, other) = (parse("1.0"), parse("1.00"));

        assert_eq!(one, other);
        assert_eq!(hash_of(&one), hash_of(&other));
        assert_eq!(parse("-0"), parse("0.000"));
        assert_eq!(hash_of(&parse("-0")), hash_of(&parse("0.000")));
        assert!(parse("-1.5") < parse("-1.25"));
        assert!(parse("10") > parse("9.99"));
    }

    #[test]
    fn converts_integral_values_to_integers() {
        assert_eq!(parse("5.0").to_integer(), Some(Integer::from(5)));
        assert_eq!(parse("-5").to_integer(), Some(Integer::from(-5)));
        assert_eq!(parse("5.5").to_integer(), None);
        assert_eq!(
            parse("79228162514264337593543950335")
                .to_integer()
                .map(|x| x.to_string()),
            Some("79228162514264337593543950335".into())
        );
    }

    #[test]
    fn compares_with_integers_beyond_its_range() {
        let huge: Integer = "100000000000000000000000000000000"
            .parse()
            .expect("an integer");
        let negative = -&huge;

        assert_eq!(
            parse("79228162514264337593543950335").cmp_integer(&huge),
            Ordering::Less
        );
        assert_eq!(
            parse("-79228162514264337593543950335").cmp_integer(&negative),
            Ordering::Greater
        );
        assert_eq!(
            parse("5.5").cmp_integer(&Integer::from(5)),
            Ordering::Greater
        );
        assert_eq!(parse("5.0").cmp_integer(&Integer::from(5)), Ordering::Equal);
        assert_eq!(
            parse("-5.5").cmp_integer(&Integer::from(-5)),
            Ordering::Less
        );
        assert_eq!(
            parse("1000000000000000000000").cmp_integer(
                &parse("1000000000000000000000")
                    .to_integer()
                    .expect("integral")
            ),
            Ordering::Equal
        );
    }

    #[test]
    fn calculates_and_rounds_to_the_digits_it_keeps() {
        let (a, b) = (parse("0.1"), parse("0.2"));

        assert_eq!(a.checked_add(&b), Ok(parse("0.3")));
        assert_eq!(a.checked_sub(&b), Ok(parse("-0.1")));
        assert_eq!(a.checked_mul(&b), Ok(parse("0.02")));
        assert_eq!(parse("7").checked_div(&parse("2")), Ok(parse("3.5")));
        assert_eq!(
            parse("1").checked_div(&parse("3")),
            Ok(parse("0.3333333333333333333333333333"))
        );
        assert_eq!(parse("-7.5").checked_rem(&parse("2")), Ok(parse("-1.5")));
    }

    #[test]
    fn reports_overflow_and_division_by_zero() {
        let max = parse("79228162514264337593543950335");
        let zero = parse("0");

        assert_eq!(
            max.checked_add(&parse("1")),
            Err(OperationError::NumberRange)
        );
        assert_eq!(
            max.checked_mul(&parse("2")),
            Err(OperationError::NumberRange)
        );
        assert_eq!(
            parse("1").checked_div(&zero),
            Err(OperationError::DivisionByZero)
        );
        assert_eq!(
            parse("1").checked_rem(&zero),
            Err(OperationError::DivisionByZero)
        );
    }

    #[test]
    fn converts_from_integers() {
        let table = [
            ("5", Ok("5")),
            ("-9223372036854775809", Ok("-9223372036854775809")),
            (
                "79228162514264337593543950335",
                Ok("79228162514264337593543950335"),
            ),
            (
                "79228162514264337593543950336",
                Err(OperationError::NumberRange),
            ),
        ];

        for (text, expected) in table {
            let integer: Integer = text.parse().expect("an integer");

            assert_eq!(
                Decimal::try_from(&integer).map(|x| x.to_string()),
                expected.map(String::from),
                "{text}"
            );
        }
        assert_eq!(Decimal::from(-3).to_string(), "-3");
    }

    #[test]
    fn rounds_to_whole_numbers() {
        // value, abs, floor, ceil, round, truncate
        let table = [
            ("2.5", "2.5", "2", "3", "3", "2"),
            ("-2.5", "2.5", "-3", "-2", "-2", "-2"),
            ("2.4", "2.4", "2", "3", "2", "2"),
            ("-2.6", "2.6", "-3", "-2", "-3", "-2"),
            ("0.5", "0.5", "0", "1", "1", "0"),
            ("-0.5", "0.5", "-1", "0", "0", "0"),
            ("7", "7", "7", "7", "7", "7"),
        ];

        for (text, abs, floor, ceil, round, truncate) in table {
            let value = parse(text);

            assert_eq!(value.abs(), parse(abs), "abs {text}");
            assert_eq!(value.floor(), parse(floor), "floor {text}");
            assert_eq!(value.ceil(), parse(ceil), "ceil {text}");
            assert_eq!(value.round(), parse(round), "round {text}");
            assert_eq!(value.truncate().to_string(), truncate, "truncate {text}");
        }
        assert_eq!(
            parse("-79228162514264337593543950335.0")
                .truncate()
                .to_string(),
            "-79228162514264337593543950335"
        );
    }

    #[test]
    fn negates_and_converts_from_doubles() {
        assert_eq!(-parse("1.5"), parse("-1.5"));
        assert_eq!(-parse("0"), parse("0"));
        assert_eq!(Decimal::try_from(0.1), Ok(parse("0.1")));
        assert_eq!(Decimal::try_from(-2.5), Ok(parse("-2.5")));
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e300] {
            assert_eq!(
                Decimal::try_from(value),
                Err(OperationError::NumberRange),
                "{value}"
            );
        }
    }

    #[test]
    fn converts_to_the_nearest_double() {
        assert_eq!(parse("1.5").to_f64().to_bits(), 1.5f64.to_bits());
        assert_eq!(parse("-0.25").to_f64().to_bits(), (-0.25f64).to_bits());

        for text in [
            "0.12345678901234567",
            ".18243633234898319",
            "-70973316759050975257201.98194",
            "18456536894409527002563.84",
        ] {
            let nearest: f64 = text.parse().expect("a valid double");

            assert_eq!(parse(text).to_f64().to_bits(), nearest.to_bits(), "{text}");
        }
    }

    fn parse(text: &str) -> Decimal {
        text.parse().expect("a valid decimal")
    }

    fn hash_of(value: &Decimal) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);

        hasher.finish()
    }
}
