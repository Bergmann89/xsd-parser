//! The table of built-in functions.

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
            _ => return None,
        };

        (min..=max).contains(&arity).then_some(function)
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
            | B::Root => false,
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
            | B::Constructor(_) => true,
        }
    }
}
