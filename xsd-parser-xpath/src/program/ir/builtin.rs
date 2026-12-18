//! The table of built-in functions.

use xsd_parser_types::xml::DateTimeKind;

use crate::node::{QName, FN_NAMESPACE};
use crate::value::AtomicType;

use self::BuiltIn as B;

/// A built-in function; the implementations live next to the evaluator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuiltIn {
    /// `fn:count`
    Count,
    /// `fn:sum`
    Sum,
    /// `fn:avg`
    Avg,
    /// `fn:min`
    Min,
    /// `fn:max`
    Max,
    /// `fn:abs`
    Abs,
    /// `fn:round`
    Round,
    /// `fn:floor`
    Floor,
    /// `fn:ceiling`
    Ceiling,
    /// `fn:string-length`
    StringLength,
    /// `fn:string-to-codepoints`
    StringToCodepoints,
    /// `fn:normalize-space`
    NormalizeSpace,
    /// `fn:upper-case`
    UpperCase,
    /// `fn:lower-case`
    LowerCase,
    /// `fn:contains`
    Contains,
    /// `fn:starts-with`
    StartsWith,
    /// `fn:ends-with`
    EndsWith,
    /// `fn:substring`
    Substring,
    /// `fn:substring-before`
    SubstringBefore,
    /// `fn:substring-after`
    SubstringAfter,
    /// `fn:concat`
    Concat,
    /// `fn:string-join`
    StringJoin,
    /// `fn:string`
    String,
    /// `fn:number`
    Number,
    /// `fn:boolean`
    Boolean,
    /// `fn:not`
    Not,
    /// `fn:true`
    True,
    /// `fn:false`
    False,
    /// `fn:exists`
    Exists,
    /// `fn:empty`
    Empty,
    /// `fn:name`
    Name,
    /// `fn:local-name`
    LocalName,
    /// `fn:namespace-uri`
    NamespaceUri,
    /// `fn:position`
    Position,
    /// `fn:last`
    Last,
    /// `fn:distinct-values`
    DistinctValues,
    /// `fn:data`
    Data,
    /// `fn:root`
    Root,
    /// The constructor function of an atomic type, e.g. `xs:integer(..)`.
    Constructor(AtomicType),
    /// `fn:dateTime`
    DateTimeOf,
    /// A component extraction function such as `fn:year-from-dateTime`.
    Component(Part, Source),
    /// `fn:adjust-dateTime-to-timezone` and its relatives for dates and times.
    Adjust(DateTimeKind),
    /// `fn:current-dateTime` and its relatives for dates and times.
    Current(DateTimeKind),
    /// `fn:implicit-timezone`
    ImplicitTimezone,
}

/// The component a component extraction function returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Year,
    Month,
    Day,
    Hour,
    Minute,
    Second,
    Timezone,
}

/// The type a component extraction function takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Source {
    DateTime,
    Date,
    Time,
    Duration,
}

impl BuiltIn {
    /// The built-in function `name` with `arity` arguments, if there is one.
    pub(crate) fn lookup(name: &QName, arity: usize) -> Option<Self> {
        if let Some(target) = AtomicType::from_qname(name) {
            return (arity == 1).then_some(Self::Constructor(target));
        }

        if name.namespace.as_deref() != Some(FN_NAMESPACE) {
            return None;
        }

        let (function, min, max) = match name.local.as_str() {
            "count" => (B::Count, 1, 1),
            "sum" => (B::Sum, 1, 1),
            "avg" => (B::Avg, 1, 1),
            "min" => (B::Min, 1, 1),
            "max" => (B::Max, 1, 1),
            "abs" => (B::Abs, 1, 1),
            "round" => (B::Round, 1, 1),
            "floor" => (B::Floor, 1, 1),
            "ceiling" => (B::Ceiling, 1, 1),
            "string-length" => (B::StringLength, 0, 1),
            "string-to-codepoints" => (B::StringToCodepoints, 1, 1),
            "normalize-space" => (B::NormalizeSpace, 0, 1),
            "upper-case" => (B::UpperCase, 1, 1),
            "lower-case" => (B::LowerCase, 1, 1),
            "contains" => (B::Contains, 2, 2),
            "starts-with" => (B::StartsWith, 2, 2),
            "ends-with" => (B::EndsWith, 2, 2),
            "substring" => (B::Substring, 2, 3),
            "substring-before" => (B::SubstringBefore, 2, 2),
            "substring-after" => (B::SubstringAfter, 2, 2),
            "concat" => (B::Concat, 2, usize::MAX),
            "string-join" => (B::StringJoin, 2, 2),
            "string" => (B::String, 0, 1),
            "number" => (B::Number, 0, 1),
            "boolean" => (B::Boolean, 1, 1),
            "not" => (B::Not, 1, 1),
            "true" => (B::True, 0, 0),
            "false" => (B::False, 0, 0),
            "exists" => (B::Exists, 1, 1),
            "empty" => (B::Empty, 1, 1),
            "name" => (B::Name, 0, 1),
            "local-name" => (B::LocalName, 0, 1),
            "namespace-uri" => (B::NamespaceUri, 0, 1),
            "position" => (B::Position, 0, 0),
            "last" => (B::Last, 0, 0),
            "distinct-values" => (B::DistinctValues, 1, 1),
            "data" => (B::Data, 1, 1),
            "root" => (B::Root, 0, 1),
            "dateTime" => (B::DateTimeOf, 2, 2),
            "adjust-dateTime-to-timezone" => (B::Adjust(DateTimeKind::DateTime), 1, 2),
            "adjust-date-to-timezone" => (B::Adjust(DateTimeKind::Date), 1, 2),
            "adjust-time-to-timezone" => (B::Adjust(DateTimeKind::Time), 1, 2),
            "current-dateTime" => (B::Current(DateTimeKind::DateTime), 0, 0),
            "current-date" => (B::Current(DateTimeKind::Date), 0, 0),
            "current-time" => (B::Current(DateTimeKind::Time), 0, 0),
            "implicit-timezone" => (B::ImplicitTimezone, 0, 0),
            name => return Self::component(name).filter(|_| arity == 1),
        };

        (min..=max).contains(&arity).then_some(function)
    }

    /// The component extraction function `name`, such as `year-from-dateTime`.
    fn component(name: &str) -> Option<Self> {
        let (part, source) = match name {
            "year-from-dateTime" => (Part::Year, Source::DateTime),
            "month-from-dateTime" => (Part::Month, Source::DateTime),
            "day-from-dateTime" => (Part::Day, Source::DateTime),
            "hours-from-dateTime" => (Part::Hour, Source::DateTime),
            "minutes-from-dateTime" => (Part::Minute, Source::DateTime),
            "seconds-from-dateTime" => (Part::Second, Source::DateTime),
            "timezone-from-dateTime" => (Part::Timezone, Source::DateTime),
            "year-from-date" => (Part::Year, Source::Date),
            "month-from-date" => (Part::Month, Source::Date),
            "day-from-date" => (Part::Day, Source::Date),
            "timezone-from-date" => (Part::Timezone, Source::Date),
            "hours-from-time" => (Part::Hour, Source::Time),
            "minutes-from-time" => (Part::Minute, Source::Time),
            "seconds-from-time" => (Part::Second, Source::Time),
            "timezone-from-time" => (Part::Timezone, Source::Time),
            "years-from-duration" => (Part::Year, Source::Duration),
            "months-from-duration" => (Part::Month, Source::Duration),
            "days-from-duration" => (Part::Day, Source::Duration),
            "hours-from-duration" => (Part::Hour, Source::Duration),
            "minutes-from-duration" => (Part::Minute, Source::Duration),
            "seconds-from-duration" => (Part::Second, Source::Duration),
            _ => return None,
        };

        Some(Self::Component(part, source))
    }

    /// Whether the function atomizes its arguments: a node argument counts by its string value.
    /// The others test the existence of nodes, or take none.
    pub(crate) fn atomizes_arguments(self) -> bool {
        match self {
            B::Count
            | B::Boolean
            | B::Not
            | B::Exists
            | B::Empty
            | B::Name
            | B::LocalName
            | B::NamespaceUri
            | B::True
            | B::False
            | B::Position
            | B::Last
            | B::Root
            | B::Current(_)
            | B::ImplicitTimezone => false,
            B::Sum
            | B::Avg
            | B::Min
            | B::Max
            | B::Abs
            | B::Round
            | B::Floor
            | B::Ceiling
            | B::StringLength
            | B::StringToCodepoints
            | B::NormalizeSpace
            | B::UpperCase
            | B::LowerCase
            | B::Contains
            | B::StartsWith
            | B::EndsWith
            | B::Substring
            | B::SubstringBefore
            | B::SubstringAfter
            | B::Concat
            | B::StringJoin
            | B::String
            | B::Number
            | B::DistinctValues
            | B::Data
            | B::Constructor(_)
            | B::DateTimeOf
            | B::Component(..)
            | B::Adjust(_) => true,
        }
    }
}
