use std::cmp::Ordering;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::ops::{Add, AddAssign, Mul, Neg, Sub};
use std::str::FromStr;

use num_bigint::{BigInt, Sign};
use num_traits::{FromPrimitive, ToPrimitive};

use super::{DataTypeError, OperationError};

/// An `xs:integer` of up to [`Integer::MAX_DIGITS`] digits.
///
/// Values that fit 64 bits are stored inline, larger ones in a heap allocated big number. The
/// form is always normalized, so `==` and [`Hash`](std::hash::Hash) compare the value.
///
/// The operators do not fail: the result grows with the operands. The limit is no invariant of
/// the type, [`is_within_limit`](Self::is_within_limit) tells whether a result is still inside
/// it, and callers check it after every operation so no number grows further.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Integer(Repr);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Repr {
    Small(i64),
    Big(Box<BigInt>),
}

impl Integer {
    /// The number of digits a number may have when it is read from a text, without leading
    /// zeros. Reading a number takes quadratic time in its length, so the limit is fixed.
    pub const MAX_DIGITS: usize = 10_000;

    /// Returns `true` if the number is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        matches!(self.0, Repr::Small(0))
    }

    /// Returns `true` if the number is below zero.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        match &self.0 {
            Repr::Small(x) => *x < 0,
            Repr::Big(x) => x.sign() == Sign::Minus,
        }
    }

    /// Returns `true` if the number has at most [`MAX_DIGITS`](Self::MAX_DIGITS) digits.
    #[must_use]
    pub fn is_within_limit(&self) -> bool {
        match &self.0 {
            Repr::Small(_) => true,
            Repr::Big(x) => {
                let bits = x.bits();
                // 10^10000 lies between 2^33219 and 2^33220, so only these need the digits.
                bits <= 33_219
                    || (bits == 33_220 && x.magnitude().to_str_radix(10).len() <= Self::MAX_DIGITS)
            }
        }
    }

    /// Returns the number as `i64` if it fits.
    #[must_use]
    pub fn to_i64(&self) -> Option<i64> {
        match &self.0 {
            Repr::Small(x) => Some(*x),
            Repr::Big(_) => None,
        }
    }

    /// Returns the nearest `f64`, or an infinity if the number is beyond its range.
    #[must_use]
    pub fn to_f64(&self) -> f64 {
        match &self.0 {
            Repr::Small(x) => x.to_f64(),
            Repr::Big(x) => x.to_f64(),
        }
        .unwrap_or_default()
    }

    /// Divides by `rhs` and drops the fraction, so the result is rounded towards zero.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::DivisionByZero`] if `rhs` is zero.
    pub fn checked_div(&self, rhs: &Self) -> Result<Self, OperationError> {
        match (&self.0, &rhs.0) {
            (_, Repr::Small(0)) => Err(OperationError::DivisionByZero),
            (Repr::Small(a), Repr::Small(b)) if a.checked_div(*b).is_some() => {
                Ok(Self(Repr::Small(a / b)))
            }
            _ => Ok(Self::from_big(self.to_big() / rhs.to_big())),
        }
    }

    /// Returns the remainder of the division by `rhs`, with the sign of `self`.
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::DivisionByZero`] if `rhs` is zero.
    pub fn checked_rem(&self, rhs: &Self) -> Result<Self, OperationError> {
        match (&self.0, &rhs.0) {
            (_, Repr::Small(0)) => Err(OperationError::DivisionByZero),
            (Repr::Small(a), Repr::Small(b)) if a.checked_rem(*b).is_some() => {
                Ok(Self(Repr::Small(a % b)))
            }
            _ => Ok(Self::from_big(self.to_big() % rhs.to_big())),
        }
    }

    pub(super) fn to_i128(&self) -> Option<i128> {
        match &self.0 {
            Repr::Small(x) => Some(i128::from(*x)),
            Repr::Big(x) => x.to_i128(),
        }
    }

    fn from_big(value: BigInt) -> Self {
        match value.to_i64() {
            Some(x) => Self(Repr::Small(x)),
            None => Self(Repr::Big(Box::new(value))),
        }
    }

    fn to_big(&self) -> BigInt {
        match &self.0 {
            Repr::Small(x) => BigInt::from(*x),
            Repr::Big(x) => (**x).clone(),
        }
    }
}

impl FromStr for Integer {
    type Err = DataTypeError;

    /// Reads the lexical form of `xs:integer`: an optional sign and at least one digit.
    ///
    /// # Errors
    ///
    /// Returns [`DataTypeError::Invalid`] for any other text, and
    /// [`DataTypeError::NotSupported`] for more than [`Integer::MAX_DIGITS`] digits without
    /// leading zeros. The digits are counted before a number is built.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (negative, digits) = match text.strip_prefix('-') {
            Some(digits) => (true, digits),
            None => (false, text.strip_prefix('+').unwrap_or(text)),
        };
        if digits.is_empty() || !digits.bytes().all(|x| x.is_ascii_digit()) {
            return Err(DataTypeError::Invalid);
        }

        let digits = digits.trim_start_matches('0');
        if digits.len() > Self::MAX_DIGITS {
            return Err(DataTypeError::NotSupported);
        }
        if digits.len() < 19 {
            let value = digits.parse::<i64>().unwrap_or_default();

            return Ok(Self(Repr::Small(if negative { -value } else { value })));
        }

        let value = BigInt::parse_bytes(digits.as_bytes(), 10).ok_or(DataTypeError::Invalid)?;

        Ok(Self::from_big(if negative { -value } else { value }))
    }
}

impl Display for Integer {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match &self.0 {
            Repr::Small(x) => x.fmt(f),
            Repr::Big(x) => x.fmt(f),
        }
    }
}

impl Ord for Integer {
    fn cmp(&self, other: &Self) -> Ordering {
        match (&self.0, &other.0) {
            (Repr::Small(a), Repr::Small(b)) => a.cmp(b),
            (Repr::Big(a), Repr::Big(b)) => a.cmp(b),
            (Repr::Small(_), Repr::Big(b)) if b.sign() == Sign::Minus => Ordering::Greater,
            (Repr::Small(_), Repr::Big(_)) => Ordering::Less,
            (Repr::Big(_), Repr::Small(_)) => other.cmp(self).reverse(),
        }
    }
}

impl PartialOrd for Integer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Neg for &Integer {
    type Output = Integer;

    fn neg(self) -> Integer {
        match &self.0 {
            Repr::Small(x) => x.checked_neg().map_or_else(
                || Integer::from_big(-self.to_big()),
                |x| Integer(Repr::Small(x)),
            ),
            Repr::Big(x) => Integer::from_big(-&**x),
        }
    }
}

impl Neg for Integer {
    type Output = Integer;

    fn neg(self) -> Integer {
        -&self
    }
}

impl AddAssign<&Integer> for Integer {
    fn add_assign(&mut self, rhs: &Integer) {
        *self = &*self + rhs;
    }
}

macro_rules! impl_binary_operator {
    ($trait:ident, $method:ident, $checked:ident) => {
        impl $trait for &Integer {
            type Output = Integer;

            fn $method(self, rhs: &Integer) -> Integer {
                if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &rhs.0) {
                    if let Some(x) = a.$checked(*b) {
                        return Integer(Repr::Small(x));
                    }
                }

                Integer::from_big($trait::$method(self.to_big(), rhs.to_big()))
            }
        }

        impl $trait for Integer {
            type Output = Integer;

            fn $method(self, rhs: Integer) -> Integer {
                $trait::$method(&self, &rhs)
            }
        }
    };
}

impl_binary_operator!(Add, add, checked_add);
impl_binary_operator!(Sub, sub, checked_sub);
impl_binary_operator!(Mul, mul, checked_mul);

impl From<i64> for Integer {
    fn from(value: i64) -> Self {
        Self(Repr::Small(value))
    }
}

impl From<u64> for Integer {
    fn from(value: u64) -> Self {
        i64::try_from(value).map_or_else(|_| Self::from_big(BigInt::from(value)), Self::from)
    }
}

impl From<i128> for Integer {
    fn from(value: i128) -> Self {
        Self::from_big(BigInt::from(value))
    }
}

impl From<u128> for Integer {
    fn from(value: u128) -> Self {
        Self::from_big(BigInt::from(value))
    }
}

impl TryFrom<f64> for Integer {
    type Error = OperationError;

    /// Converts a finite double and drops its fraction, so the result is rounded towards zero.
    /// Every finite double has far fewer digits than [`Integer::MAX_DIGITS`].
    ///
    /// # Errors
    ///
    /// Returns [`OperationError::NumberRange`] for `NaN` and the infinities.
    fn try_from(value: f64) -> Result<Self, Self::Error> {
        BigInt::from_f64(value)
            .map(Self::from_big)
            .ok_or(OperationError::NumberRange)
    }
}

macro_rules! impl_from_narrow {
    ($($type:ty => $wide:ty),*) => {
        $(
            impl From<$type> for Integer {
                fn from(value: $type) -> Self {
                    Self::from(<$wide>::from(value))
                }
            }
        )*
    };
}

impl_from_narrow!(i8 => i64, i16 => i64, i32 => i64, u8 => i64, u16 => i64, u32 => i64);

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    use super::{DataTypeError, Integer, OperationError};

    #[test]
    fn reads_and_writes_the_lexical_form() {
        // text, written back
        let table = [
            ("0", "0"),
            ("-0", "0"),
            ("+5", "5"),
            ("007", "7"),
            ("-12", "-12"),
            ("9223372036854775807", "9223372036854775807"),
            ("9223372036854775808", "9223372036854775808"),
            ("-9223372036854775808", "-9223372036854775808"),
            ("-9223372036854775809", "-9223372036854775809"),
            ("00000000000000000000000000000000000001", "1"),
        ];

        for (text, written) in table {
            assert_eq!(parse(text).to_string(), written, "{text}");
        }
    }

    #[test]
    fn rejects_text_that_is_no_integer() {
        for text in [
            "", "+", "-", "--1", "1.0", " 1", "1 ", "1_000", "1e3", "0x10", "\u{ff11}",
        ] {
            assert_eq!(
                text.parse::<Integer>(),
                Err(DataTypeError::Invalid),
                "{text:?}"
            );
        }
    }

    #[test]
    fn limits_the_digits_without_leading_zeros() {
        let last = format!("1{}", "0".repeat(Integer::MAX_DIGITS - 1));
        let first_beyond = format!("1{}", "0".repeat(Integer::MAX_DIGITS));
        let padded = format!("-{}{last}", "0".repeat(20_000));

        assert_eq!(parse(&last).to_string(), last);
        assert_eq!(parse(&padded).to_string(), format!("-{last}"));
        assert_eq!(
            first_beyond.parse::<Integer>(),
            Err(DataTypeError::NotSupported)
        );
        assert_eq!(
            format!("{first_beyond}x").parse::<Integer>(),
            Err(DataTypeError::Invalid)
        );
    }

    #[test]
    fn keeps_the_form_normalized() {
        let above = parse("9223372036854775808");
        let back = &above - &Integer::from(1);

        assert_eq!(back, Integer::from(i64::MAX));
        assert_eq!(back.to_i64(), Some(i64::MAX));
        assert_eq!(hash_of(&back), hash_of(&Integer::from(i64::MAX)));
        assert_eq!(above.to_i64(), None);
        assert_eq!(parse("-9223372036854775808"), Integer::from(i64::MIN));
    }

    #[test]
    fn calculates_beyond_64_bits() {
        let max = Integer::from(i64::MAX);
        let min = Integer::from(i64::MIN);

        assert_eq!(
            (&max + &Integer::from(1)).to_string(),
            "9223372036854775808"
        );
        assert_eq!(
            (&min - &Integer::from(1)).to_string(),
            "-9223372036854775809"
        );
        assert_eq!(
            (&max * &max).to_string(),
            "85070591730234615847396907784232501249"
        );
        assert_eq!((-&min).to_string(), "9223372036854775808");
        assert_eq!((-(-&min)), min);

        let mut sum = Integer::from(0);
        sum += &max;
        sum += &max;
        assert_eq!(sum.to_string(), "18446744073709551614");
    }

    #[test]
    fn divides_towards_zero_and_refuses_zero() {
        // dividend, divisor, quotient, remainder
        let table = [
            ("7", "2", "3", "1"),
            ("-7", "2", "-3", "-1"),
            ("7", "-2", "-3", "1"),
            ("-9223372036854775808", "-1", "9223372036854775808", "0"),
            ("100000000000000000000", "3", "33333333333333333333", "1"),
        ];

        for (dividend, divisor, quotient, remainder) in table {
            let (dividend, divisor) = (parse(dividend), parse(divisor));

            assert_eq!(
                dividend.checked_div(&divisor),
                Ok(parse(quotient)),
                "{dividend} / {divisor}"
            );
            assert_eq!(
                dividend.checked_rem(&divisor),
                Ok(parse(remainder)),
                "{dividend} % {divisor}"
            );
        }

        let zero = Integer::from(0);
        assert_eq!(
            parse("5").checked_div(&zero),
            Err(OperationError::DivisionByZero)
        );
        assert_eq!(
            parse("5").checked_rem(&zero),
            Err(OperationError::DivisionByZero)
        );
    }

    #[test]
    fn orders_small_and_big_numbers() {
        let table = [
            "-100000000000000000000",
            "-9223372036854775808",
            "-1",
            "0",
            "1",
            "9223372036854775807",
            "9223372036854775808",
            "100000000000000000000",
        ];

        for (i, left) in table.iter().enumerate() {
            for (j, right) in table.iter().enumerate() {
                assert_eq!(
                    parse(left).cmp(&parse(right)),
                    i.cmp(&j),
                    "{left} <=> {right}"
                );
            }
        }
    }

    #[test]
    fn knows_when_it_is_beyond_the_limit() {
        let ten = Integer::from(10);
        let mut power = Integer::from(1);
        for _ in 0..Integer::MAX_DIGITS - 1 {
            power = &power * &ten;
        }
        let nines = &(&power * &ten) - &Integer::from(1);

        assert!(power.is_within_limit());
        assert!(nines.is_within_limit());
        assert!(!(&nines + &Integer::from(1)).is_within_limit());
        assert!(!(&power * &(&ten * &ten)).is_within_limit());
        assert!(!(-(&nines + &Integer::from(1))).is_within_limit());
    }

    #[test]
    fn converts_to_the_nearest_double() {
        let beyond = "0".repeat(400);
        let table = [
            ("-5".to_string(), -5.0f64),
            ("100000000000000000000".to_string(), 1e20),
            (format!("1{beyond}"), f64::INFINITY),
            (format!("-1{beyond}"), f64::NEG_INFINITY),
        ];

        for (text, expected) in table {
            assert_eq!(
                parse(&text).to_f64().to_bits(),
                expected.to_bits(),
                "{text}"
            );
        }
    }

    #[test]
    fn converts_from_rust_integers() {
        assert_eq!(Integer::from(u64::MAX).to_string(), "18446744073709551615");
        assert_eq!(
            Integer::from(i128::MIN).to_string(),
            "-170141183460469231731687303715884105728"
        );
        assert_eq!(
            Integer::from(u128::MAX).to_string(),
            "340282366920938463463374607431768211455"
        );
        assert_eq!(Integer::from(-5i8), Integer::from(-5i64));
        assert_eq!(Integer::from(7u32), Integer::from(7u64));
    }

    #[test]
    fn converts_from_doubles_towards_zero() {
        let table = [
            (2.9, "2"),
            (-2.9, "-2"),
            (-0.5, "0"),
            (0.0, "0"),
            (9_223_372_036_854_775_808.0, "9223372036854775808"),
            (1e30, "1000000000000000019884624838656"),
        ];

        for (value, expected) in table {
            assert_eq!(
                Integer::try_from(value).map(|x| x.to_string()),
                Ok(expected.to_owned()),
                "{value}"
            );
        }
        assert_eq!(
            Integer::try_from(f64::MAX).map(|x| x.to_string().len()),
            Ok(309)
        );
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                Integer::try_from(value),
                Err(OperationError::NumberRange),
                "{value}"
            );
        }
    }

    #[test]
    fn compares_equal_values_equal() {
        assert_eq!(parse("-0").cmp(&parse("0")), Ordering::Equal);
    }

    #[cfg(not(debug_assertions))]
    #[test]
    fn rejects_ten_megabytes_of_digits_quickly() {
        let text = "9".repeat(10 * 1024 * 1024);
        let start = std::time::Instant::now();
        let result = text.parse::<Integer>();

        assert_eq!(result, Err(DataTypeError::NotSupported));
        assert!(
            start.elapsed() < std::time::Duration::from_millis(100),
            "took {:?}",
            start.elapsed()
        );
    }

    fn parse(text: &str) -> Integer {
        text.parse().expect("a valid integer")
    }

    fn hash_of(value: &Integer) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);

        hasher.finish()
    }
}
