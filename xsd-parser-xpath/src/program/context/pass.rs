//! The date and time input of one pass over a document.

use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use xsd_parser_types::xml::{DateTime, DateTimeKind, Duration, OperationError};

use crate::value::EvalError;

/// The implicit time zone and the current date and time of one pass.
///
/// A pass is one evaluator or one [`DynamicContext`](super::DynamicContext) with the contexts
/// made from it. Every context of the pass shares one object, so every expression sees the same
/// time, which is read from the system clock when an expression first asks for it unless the
/// caller set it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Pass {
    /// The offset of the implicit time zone in minutes, UTC by default.
    implicit_offset: i16,
    /// The current date and time, set by the caller or read from the clock on first use.
    now: OnceLock<DateTime>,
}

impl Pass {
    /// Sets the implicit time zone to the offset `minutes` to UTC.
    ///
    /// # Errors
    ///
    /// Fails if the offset is beyond 14 hours.
    pub(crate) fn set_implicit_timezone(&mut self, minutes: i16) -> Result<(), OperationError> {
        zone_probe()?.adjust(Some(minutes))?;
        self.implicit_offset = minutes;

        Ok(())
    }

    /// Sets the current date and time. A value without a time zone is in the implicit one.
    ///
    /// # Errors
    ///
    /// Fails if `value` is no `xs:dateTime`.
    pub(crate) fn set_current_date_time(&mut self, value: DateTime) -> Result<(), OperationError> {
        if value.kind() != DateTimeKind::DateTime {
            return Err(OperationError::WrongKind);
        }

        self.now = OnceLock::from(value);

        Ok(())
    }

    /// The offset of the implicit time zone in minutes.
    pub(crate) fn implicit_offset(&self) -> i16 {
        self.implicit_offset
    }

    /// The current date and time in the implicit time zone.
    pub(crate) fn now(&self) -> Result<DateTime, EvalError> {
        let now = match self.now.get() {
            Some(now) => now,
            None => {
                let read = read_clock()?;

                self.now.get_or_init(|| read)
            }
        };

        now.adjust(Some(self.implicit_offset))
            .map_err(|_| out_of_range())
    }
}

/// The only read of the system clock.
fn read_clock() -> Result<DateTime, EvalError> {
    clock_date_time(SystemTime::now())
}

/// `clock` as `xs:dateTime` in UTC, `FODT0001` for a clock before 1970.
fn clock_date_time(clock: SystemTime) -> Result<DateTime, EvalError> {
    let since_epoch = clock
        .duration_since(UNIX_EPOCH)
        .map_err(|_| out_of_range())?;
    let elapsed = format!(
        "PT{}.{:09}S",
        since_epoch.as_secs(),
        since_epoch.subsec_nanos()
    );

    let epoch = DateTime::parse(DateTimeKind::DateTime, "1970-01-01T00:00:00Z")
        .map_err(|_| out_of_range())?;
    let elapsed = elapsed.parse::<Duration>().map_err(|_| out_of_range())?;

    epoch.checked_add(&elapsed).map_err(|_| out_of_range())
}

fn out_of_range() -> EvalError {
    EvalError::new("FODT0001", "the current time is out of range")
}

/// A value that accepts every time zone `adjust` accepts, to check an offset with.
fn zone_probe() -> Result<DateTime, OperationError> {
    DateTime::parse(DateTimeKind::Time, "00:00:00Z").map_err(|_| OperationError::WrongKind)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use super::clock_date_time;

    #[test]
    fn reads_a_clock_after_1970_as_utc() {
        let clock = UNIX_EPOCH + Duration::new(86_400, 500_000_000);

        assert_eq!(
            clock_date_time(clock).map(|x| x.to_string()),
            Ok("1970-01-02T00:00:00.5Z".to_owned())
        );
    }

    #[test]
    fn refuses_a_clock_before_1970() {
        let clock: SystemTime = UNIX_EPOCH - Duration::from_secs(1);

        assert_eq!(
            clock_date_time(clock).map_err(|error| error.code),
            Err("FODT0001")
        );
    }
}
