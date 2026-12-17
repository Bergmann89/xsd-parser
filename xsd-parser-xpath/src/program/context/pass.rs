//! The date and time input of one pass over a document.

use xsd_parser_types::xml::{DateTime, DateTimeKind, OperationError};

/// The implicit time zone of one pass.
///
/// A pass is one evaluator or one [`DynamicContext`](super::DynamicContext) with the contexts
/// made from it. Every context of the pass shares one object.
#[derive(Debug, Clone, Default)]
pub(crate) struct Pass {
    /// The offset of the implicit time zone in minutes, UTC by default.
    implicit_offset: i16,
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

    /// The offset of the implicit time zone in minutes.
    pub(crate) fn implicit_offset(&self) -> i16 {
        self.implicit_offset
    }
}

/// A value that accepts every time zone `adjust` accepts, to check an offset with.
fn zone_probe() -> Result<DateTime, OperationError> {
    DateTime::parse(DateTimeKind::Time, "00:00:00Z").map_err(|_| OperationError::WrongKind)
}
