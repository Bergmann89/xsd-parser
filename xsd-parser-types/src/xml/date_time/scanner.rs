use jiff::civil::DateTime as CivilDateTime;

use super::super::{DataTypeError, DateTimeKind};
use super::FILL_YEAR;

/// The parts of a date and time while they are read, with the fill values of the
/// specification for the ones the type does not have.
struct Fields {
    year: i16,
    leap: bool,
    month: i8,
    day: Option<i8>,
    hour: i8,
    minute: i8,
    second: i8,
    nanosecond: i32,
    end_of_day: bool,
}

impl Default for Fields {
    fn default() -> Self {
        Self {
            year: FILL_YEAR,
            leap: true,
            month: 12,
            day: None,
            hour: 0,
            minute: 0,
            second: 0,
            nanosecond: 0,
            end_of_day: false,
        }
    }
}

impl Fields {
    fn finish(&self, kind: DateTimeKind) -> Result<CivilDateTime, DataTypeError> {
        let day = self
            .day
            .unwrap_or_else(|| days_in_month(self.leap, self.month));
        let local = CivilDateTime::new(
            self.year,
            self.month,
            day,
            self.hour,
            self.minute,
            self.second,
            self.nanosecond,
        )
        .map_err(|_| DataTypeError::Invalid)?;

        if self.end_of_day && kind != DateTimeKind::Time {
            local.tomorrow().map_err(|_| DataTypeError::NotSupported)
        } else {
            Ok(local)
        }
    }
}

pub(super) struct Scanner<'a> {
    rest: &'a [u8],
    beyond: bool,
}

impl<'a> Scanner<'a> {
    /// Reads the lexical form of one of the eight date and time types.
    ///
    /// The value gets the missing parts as the specification fills them for comparing: the year
    /// 1972, December, the last day of the month and midnight. The whole text is checked before a
    /// limit is reported, so a wrong text is always [`DataTypeError::Invalid`].
    pub(super) fn read(
        kind: DateTimeKind,
        text: &str,
    ) -> Result<(CivilDateTime, Option<i16>), DataTypeError> {
        let mut scanner = Scanner::new(text);
        let mut fields = Fields::default();

        match kind {
            DateTimeKind::DateTime => {
                scanner.date(&mut fields)?;
                scanner.expect(b'T')?;
                scanner.time(&mut fields)?;
            }
            DateTimeKind::Date => scanner.date(&mut fields)?,
            DateTimeKind::Time => scanner.time(&mut fields)?,
            DateTimeKind::GYearMonth => {
                scanner.year(&mut fields)?;
                scanner.expect(b'-')?;
                scanner.month(&mut fields)?;
            }
            DateTimeKind::GYear => scanner.year(&mut fields)?,
            DateTimeKind::GMonthDay => {
                scanner.expect_all(b"--")?;
                scanner.month(&mut fields)?;
                scanner.expect(b'-')?;
                scanner.day(&mut fields)?;
            }
            DateTimeKind::GMonth => {
                scanner.expect_all(b"--")?;
                scanner.month(&mut fields)?;
            }
            DateTimeKind::GDay => {
                scanner.expect_all(b"---")?;
                scanner.day(&mut fields)?;
            }
        }

        let offset = scanner.offset()?;
        if !scanner.rest.is_empty() {
            return Err(DataTypeError::Invalid);
        }
        if scanner.beyond {
            return Err(DataTypeError::NotSupported);
        }

        fields.finish(kind).map(|x| (x, offset))
    }

    fn new(text: &'a str) -> Self {
        Self {
            rest: text.as_bytes(),
            beyond: false,
        }
    }

    fn eat(&mut self, byte: u8) -> bool {
        match self.rest.split_first() {
            Some((first, rest)) if *first == byte => {
                self.rest = rest;

                true
            }
            _ => false,
        }
    }

    fn expect(&mut self, byte: u8) -> Result<(), DataTypeError> {
        if self.eat(byte) {
            Ok(())
        } else {
            Err(DataTypeError::Invalid)
        }
    }

    fn expect_all(&mut self, bytes: &[u8]) -> Result<(), DataTypeError> {
        bytes.iter().try_for_each(|x| self.expect(*x))
    }

    fn digits(&mut self) -> &'a [u8] {
        let end = self.rest.iter().take_while(|x| x.is_ascii_digit()).count();
        let (digits, rest) = self.rest.split_at(end);
        self.rest = rest;

        digits
    }

    fn two_digits(&mut self) -> Result<i8, DataTypeError> {
        match self.rest {
            [a @ b'0'..=b'9', b @ b'0'..=b'9', rest @ ..] => {
                self.rest = rest;

                Ok(i8::try_from((a - b'0') * 10 + (b - b'0')).unwrap_or_default())
            }
            _ => Err(DataTypeError::Invalid),
        }
    }

    fn date(&mut self, fields: &mut Fields) -> Result<(), DataTypeError> {
        self.year(fields)?;
        self.expect(b'-')?;
        self.month(fields)?;
        self.expect(b'-')?;
        self.day(fields)
    }

    fn year(&mut self, fields: &mut Fields) -> Result<(), DataTypeError> {
        let negative = self.eat(b'-');
        let digits = self.digits();
        if digits.len() < 4 || (digits.len() > 4 && digits.first() == Some(&b'0')) {
            return Err(DataTypeError::Invalid);
        }

        let cycle = digits
            .iter()
            .fold(0u16, |x, digit| (x * 10 + u16::from(digit - b'0')) % 400);
        fields.leap = cycle % 4 == 0 && (cycle % 100 != 0 || cycle == 0);
        if digits.len() > 4 {
            self.beyond = true;

            return Ok(());
        }

        let year = digits
            .iter()
            .fold(0i16, |x, digit| x * 10 + i16::from(digit - b'0'));
        fields.year = if negative { -year } else { year };

        Ok(())
    }

    fn month(&mut self, fields: &mut Fields) -> Result<(), DataTypeError> {
        fields.month = self.two_digits()?;

        if (1..=12).contains(&fields.month) {
            Ok(())
        } else {
            Err(DataTypeError::Invalid)
        }
    }

    fn day(&mut self, fields: &mut Fields) -> Result<(), DataTypeError> {
        let day = self.two_digits()?;
        fields.day = Some(day);

        if (1..=days_in_month(fields.leap, fields.month)).contains(&day) {
            Ok(())
        } else {
            Err(DataTypeError::Invalid)
        }
    }

    fn time(&mut self, fields: &mut Fields) -> Result<(), DataTypeError> {
        fields.hour = self.two_digits()?;
        self.expect(b':')?;
        fields.minute = self.two_digits()?;
        self.expect(b':')?;
        fields.second = self.two_digits()?;

        let mut fraction = &[][..];
        if self.eat(b'.') {
            fraction = self.digits();
            if fraction.is_empty() {
                return Err(DataTypeError::Invalid);
            }
        }
        let fraction = trim_zeros(fraction);
        if fraction.len() > 9 {
            self.beyond = true;
        }
        fields.nanosecond = fraction
            .iter()
            .chain(std::iter::repeat(&b'0'))
            .take(9)
            .fold(0i32, |x, digit| x * 10 + i32::from(digit - b'0'));

        let end_of_day = fields.hour == 24
            && fields.minute == 0
            && fields.second == 0
            && fields.nanosecond == 0
            && fraction.is_empty();
        if end_of_day {
            fields.hour = 0;
            fields.end_of_day = true;

            return Ok(());
        }

        if fields.hour <= 23 && fields.minute <= 59 && fields.second <= 59 {
            Ok(())
        } else {
            Err(DataTypeError::Invalid)
        }
    }

    fn offset(&mut self) -> Result<Option<i16>, DataTypeError> {
        if self.eat(b'Z') {
            return Ok(Some(0));
        }

        let sign = match self.rest.first() {
            Some(b'+') => 1,
            Some(b'-') => -1,
            _ => return Ok(None),
        };
        self.rest = self.rest.get(1..).unwrap_or_default();

        let hours = self.two_digits()?;
        self.expect(b':')?;
        let minutes = self.two_digits()?;
        if (hours <= 13 && minutes <= 59) || (hours == 14 && minutes == 0) {
            Ok(Some(sign * (i16::from(hours) * 60 + i16::from(minutes))))
        } else {
            Err(DataTypeError::Invalid)
        }
    }
}

fn trim_zeros(digits: &[u8]) -> &[u8] {
    let end = digits.iter().rposition(|x| *x != b'0').map_or(0, |x| x + 1);

    digits.get(..end).unwrap_or_default()
}

fn days_in_month(leap: bool, month: i8) -> i8 {
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
