use thiserror::Error;

/// Why a text is no value of a built-in type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum DataTypeError {
    /// The text is not a value of the type. This includes a number outside the range of a
    /// derived type such as `xs:byte`.
    #[error("the text is not a value of the type")]
    Invalid,

    /// The text is valid by the specification, but beyond a limit of this crate: more digits
    /// than an exact number keeps, or a year or a duration outside the supported range.
    #[error("the value is valid, but beyond the limits of this crate")]
    NotSupported,

    /// The prefix of a `QName` is not bound to a namespace.
    #[error("the prefix of the name is not bound to a namespace")]
    UnknownPrefix,
}

/// Why an operation on values has no result.
///
/// The variants correspond to the error codes of the `XPath` functions and operators, so a
/// caller can map them without parsing a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum OperationError {
    /// The result of an operation on numbers is beyond the supported range.
    #[error("the result of the operation is beyond the supported range")]
    NumberRange,

    /// A number was divided by zero.
    #[error("division by zero")]
    DivisionByZero,

    /// The result of an operation on a date or time is beyond the supported years.
    #[error("the result of the operation is beyond the supported years")]
    DateRange,

    /// The result of an operation on a duration is beyond the supported range.
    #[error("the result of the operation is beyond the supported range of durations")]
    DurationRange,

    /// The time zone is no valid offset.
    #[error("the time zone is not a valid offset")]
    InvalidTimeZone,

    /// A duration was scaled by `NaN`.
    #[error("a duration can not be scaled by NaN")]
    NotANumber,

    /// The operation is not defined for this kind of date or time.
    #[error("the operation is not defined for this kind of date or time")]
    WrongKind,
}
