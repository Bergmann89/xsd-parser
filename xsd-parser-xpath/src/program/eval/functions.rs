//! The implementations of the built-in functions.

use std::borrow::Cow;
use std::marker::PhantomData;

use xsd_parser_types::xml::BuiltInType;

use crate::node::XNode;
use crate::program::ir::{ArithOp, BuiltIn, BuiltIn as B, CompareOp};
use crate::program::Pass;
use crate::value::{AtomicType, AtomicValue, EvalError, Item, Number, Sequence, XML_WHITESPACE};

use super::axis::NodeExt;
use super::temporal::{self, Zone};
use super::Focus;

impl BuiltIn {
    /// Calls the function with the evaluated `args`.
    pub(super) fn call<'a, TNode>(
        self,
        args: &[Sequence<TNode>],
        focus: &Focus<TNode>,
        pass: &Pass,
    ) -> Result<Sequence<TNode>, EvalError>
    where
        TNode: XNode<'a>,
    {
        Functions::call(self, args, focus, pass)
    }
}

/// The implementations of the built-in functions that work on sequences of `TNode`. A type of its
/// own, so the node bound is written once.
pub(super) struct Functions<TNode>(PhantomData<TNode>);

impl<'a, TNode> Functions<TNode>
where
    TNode: XNode<'a>,
{
    /// The string value of a single optional item, the empty string for the empty sequence.
    pub(super) fn text(value: &Sequence<TNode>) -> Result<String, EvalError> {
        Ok(value
            .single_atomic()?
            .map(|value| value.to_string())
            .unwrap_or_default())
    }

    /// Calls `function` with the evaluated `args`.
    fn call(
        function: BuiltIn,
        args: &[Sequence<TNode>],
        focus: &Focus<TNode>,
        pass: &Pass,
    ) -> Result<Sequence<TNode>, EvalError> {
        match function {
            B::Count => Self::integer(Self::arg(args, 0)?.len()),
            B::Sum => ArithOp::sum(&Self::summands(Self::arg(args, 0)?)?, pass).map(Sequence::from),
            B::Avg => Self::average(Self::arg(args, 0)?, pass),
            B::Min => Self::extreme(Self::arg(args, 0)?, CompareOp::Lt, pass),
            B::Max => Self::extreme(Self::arg(args, 0)?, CompareOp::Gt, pass),
            B::Abs | B::Round | B::Floor | B::Ceiling => {
                Self::rounding(function, Self::arg(args, 0)?)
            }
            B::StringLength => {
                let text = Self::text(&Self::context_or_arg(args, focus))?;

                Self::integer(text.chars().count())
            }
            B::StringToCodepoints => Ok(Self::text(Self::arg(args, 0)?)?
                .chars()
                .map(|c| Item::Atomic(AtomicValue::from(i64::from(u32::from(c)))))
                .collect()),
            B::NormalizeSpace => Self::normalize_space(&Self::context_or_arg(args, focus)),
            B::UpperCase => Ok(Sequence::from(
                Self::text(Self::arg(args, 0)?)?.to_uppercase(),
            )),
            B::LowerCase => Ok(Sequence::from(
                Self::text(Self::arg(args, 0)?)?.to_lowercase(),
            )),
            B::Contains => Self::both_texts(args, |text, part| text.contains(part)),
            B::StartsWith => Self::both_texts(args, |text, part| text.starts_with(part)),
            B::EndsWith => Self::both_texts(args, |text, part| text.ends_with(part)),
            B::Substring => Self::substring_of(args),
            B::SubstringBefore => Self::split_at_part(args, true),
            B::SubstringAfter => Self::split_at_part(args, false),
            B::Concat => Self::concat(args),
            B::StringJoin => Self::string_join(args),
            B::String => Self::string_of(&Self::context_or_arg(args, focus)),
            B::Number => Self::number(&Self::context_or_arg(args, focus)),
            B::Boolean => Ok(Sequence::from(
                Self::arg(args, 0)?.effective_boolean_value()?,
            )),
            B::Not => Ok(Sequence::from(
                !Self::arg(args, 0)?.effective_boolean_value()?,
            )),
            B::True => Ok(Sequence::from(true)),
            B::False => Ok(Sequence::from(false)),
            B::Exists => Ok(Sequence::from(!Self::arg(args, 0)?.is_empty())),
            B::Empty => Ok(Sequence::from(Self::arg(args, 0)?.is_empty())),
            B::Name => Ok(Sequence::from(
                Self::node_arg(args, focus)?.map_or_else(String::new, Self::prefixed_name),
            )),
            B::LocalName => Ok(Sequence::from(
                Self::node_arg(args, focus)?.map_or_else(String::new, Self::local_name),
            )),
            B::NamespaceUri => Ok(Sequence::from(
                Self::node_arg(args, focus)?
                    .and_then(XNode::name)
                    .and_then(|name| name.namespace)
                    .unwrap_or_default()
                    .to_owned(),
            )),
            B::Position => Self::integer(focus.position),
            B::Last => Self::integer(focus.size),
            B::DistinctValues => Ok(Self::distinct_values(Self::arg(args, 0)?, pass)),
            B::Data => Ok(Self::arg(args, 0)?
                .atomize()
                .into_iter()
                .map(Item::Atomic)
                .collect()),
            B::Root => Self::root(&Self::context_or_arg(args, focus)),
            B::Constructor(target) => match Self::arg(args, 0)?.single_atomic()? {
                Some(value) => value.cast(target).map(Sequence::from),
                None => Ok(Sequence::new()),
            },
            B::DateTimeOf => Self::optional(temporal::combine(
                Self::arg(args, 0)?.single_atomic()?,
                Self::arg(args, 1)?.single_atomic()?,
            )),
            B::Component(part, source) => Self::optional(temporal::component(
                part,
                source,
                Self::arg(args, 0)?.single_atomic()?,
            )),
            B::Adjust(kind) => {
                let zone = match args.get(1).map(Sequence::single_atomic).transpose()? {
                    None => Zone::Implicit,
                    Some(None) => Zone::Removed,
                    Some(Some(zone)) => Zone::Given(zone),
                };

                Self::optional(temporal::adjust(
                    kind,
                    Self::arg(args, 0)?.single_atomic()?,
                    zone,
                    pass,
                ))
            }
            B::Current(kind) => temporal::current(kind, pass).map(Sequence::from),
            B::ImplicitTimezone => {
                AtomicValue::of_offset(pass.implicit_offset()).map(Sequence::from)
            }
        }
    }

    fn optional(
        value: Result<Option<AtomicValue>, EvalError>,
    ) -> Result<Sequence<TNode>, EvalError> {
        Ok(value?.map(Sequence::from).unwrap_or_default())
    }

    fn normalize_space(value: &Sequence<TNode>) -> Result<Sequence<TNode>, EvalError> {
        let text = Self::text(value)?;
        let words: Vec<_> = text
            .split(XML_WHITESPACE)
            .filter(|word| !word.is_empty())
            .collect();

        Ok(Sequence::from(words.join(" ")))
    }

    fn substring_of(args: &[Sequence<TNode>]) -> Result<Sequence<TNode>, EvalError> {
        let start = Self::double_arg(Self::arg(args, 1)?)?;
        let length = args.get(2).map(Self::double_arg).transpose()?;

        Ok(Sequence::from(substring(
            &Self::text(Self::arg(args, 0)?)?,
            start,
            length,
        )))
    }

    /// `substring-before` (`before`) and `substring-after`, empty if the part is not found.
    fn split_at_part(args: &[Sequence<TNode>], before: bool) -> Result<Sequence<TNode>, EvalError> {
        let text = Self::text(Self::arg(args, 0)?)?;
        let part = Self::text(Self::arg(args, 1)?)?;

        let found = text
            .split_once(&part)
            .map(|(head, tail)| if before { head } else { tail });

        Ok(Sequence::from(found.unwrap_or_default().to_owned()))
    }

    fn concat(args: &[Sequence<TNode>]) -> Result<Sequence<TNode>, EvalError> {
        let mut result = String::new();
        for arg in args {
            result.push_str(&Self::text(arg)?);
        }

        Ok(Sequence::from(result))
    }

    fn string_join(args: &[Sequence<TNode>]) -> Result<Sequence<TNode>, EvalError> {
        let parts: Vec<_> = Self::arg(args, 0)?
            .atomize()
            .iter()
            .map(ToString::to_string)
            .collect();

        Ok(Sequence::from(
            parts.join(&Self::text(Self::arg(args, 1)?)?),
        ))
    }

    fn string_of(value: &Sequence<TNode>) -> Result<Sequence<TNode>, EvalError> {
        match value.items() {
            [] => Ok(Sequence::from(String::new())),
            [Item::Node(node)] => Ok(Sequence::from(node.string_value())),
            [Item::Atomic(value)] => Ok(Sequence::from(value.to_string())),
            _ => Err(EvalError::new("XPTY0004", "a single item was expected")),
        }
    }

    /// `number`: NaN for the empty sequence and for values that do not convert.
    fn number(value: &Sequence<TNode>) -> Result<Sequence<TNode>, EvalError> {
        let number = match value.single_atomic()? {
            Some(value) => value
                .cast(AtomicType::BuiltIn(BuiltInType::Double))
                .unwrap_or(AtomicValue::from(f64::NAN)),
            None => AtomicValue::from(f64::NAN),
        };

        Ok(Sequence::from(number))
    }

    fn root(value: &Sequence<TNode>) -> Result<Sequence<TNode>, EvalError> {
        match value.items() {
            [] => Ok(Sequence::new()),
            [Item::Node(node)] => Ok(Sequence::from(node.top())),
            _ => Err(EvalError::new("XPTY0004", "a single node was expected")),
        }
    }

    fn average(values: &Sequence<TNode>, pass: &Pass) -> Result<Sequence<TNode>, EvalError> {
        let values = Self::summands(values)?;
        if values.is_empty() {
            return Ok(Sequence::new());
        }

        ArithOp::mean(&ArithOp::sum(&values, pass)?, values.len(), pass).map(Sequence::from)
    }

    /// The minimum (`Lt`) or maximum (`Gt`) of numbers or of strings.
    fn extreme(
        values: &Sequence<TNode>,
        op: CompareOp,
        pass: &Pass,
    ) -> Result<Sequence<TNode>, EvalError> {
        let values: Vec<_> = values
            .atomize()
            .into_iter()
            .map(|value| match value {
                AtomicValue::Untyped(_) => value.cast(AtomicType::BuiltIn(BuiltInType::Double)),
                other => Ok(other),
            })
            .collect::<Result<_, _>>()?;

        Ok(op
            .extreme(values, pass)?
            .map(Sequence::from)
            .unwrap_or_default())
    }

    /// `abs`, `floor`, `ceiling` and `round`, keeping the numeric type of the argument. A type
    /// derived from `xs:integer` gives an `xs:integer`.
    fn rounding(function: BuiltIn, value: &Sequence<TNode>) -> Result<Sequence<TNode>, EvalError> {
        let Some(value) = Self::numeric_arg(value)? else {
            return Ok(Sequence::new());
        };

        let rounded = match value.number() {
            Some(Number::Integer(number)) => Some(AtomicValue::from(
                if function == B::Abs && number.is_negative() {
                    -number
                } else {
                    number.clone()
                },
            )),
            None => None,
            Some(Number::Decimal(number)) => Some(AtomicValue::from(match function {
                B::Abs => number.abs(),
                B::Floor => number.floor(),
                B::Ceiling => number.ceil(),
                _ => number.round(),
            })),
            Some(Number::Float(number)) => Some(AtomicValue::from(match function {
                B::Abs => number.abs(),
                B::Floor => number.floor(),
                B::Ceiling => number.ceil(),
                _ => round_float(number),
            })),
            Some(Number::Double(number)) => Some(AtomicValue::from(match function {
                B::Abs => number.abs(),
                B::Floor => number.floor(),
                B::Ceiling => number.ceil(),
                _ => round_double(number),
            })),
        };

        Ok(Sequence::from(rounded.unwrap_or(value)))
    }

    /// Keeps the first of each group of equal values. Untyped values compare as strings, NaN equals
    /// NaN and values of incomparable types are distinct.
    fn distinct_values(values: &Sequence<TNode>, pass: &Pass) -> Sequence<TNode> {
        // TRADEOFF: quadratic in the number of values, a hash on a canonical key would scale to
        // long lists.
        let mut distinct: Vec<AtomicValue> = Vec::new();
        for value in values.atomize() {
            if !distinct.iter().any(|seen| seen.same_value(&value, pass)) {
                distinct.push(value);
            }
        }

        distinct.into_iter().map(Item::Atomic).collect()
    }

    fn both_texts<TPredicate>(
        args: &[Sequence<TNode>],
        test: TPredicate,
    ) -> Result<Sequence<TNode>, EvalError>
    where
        TPredicate: Fn(&str, &str) -> bool,
    {
        let text = Self::text(Self::arg(args, 0)?)?;
        let part = Self::text(Self::arg(args, 1)?)?;

        Ok(Sequence::from(test(&text, &part)))
    }

    fn local_name(node: TNode) -> String {
        node.name()
            .map(|name| name.local.to_owned())
            .unwrap_or_default()
    }

    fn prefixed_name(node: TNode) -> String {
        match (node.name(), node.prefix()) {
            (Some(name), Some(prefix)) => format!("{prefix}:{}", name.local),
            (Some(name), None) => name.local.to_owned(),
            (None, _) => String::new(),
        }
    }

    fn integer(value: usize) -> Result<Sequence<TNode>, EvalError> {
        i64::try_from(value)
            .map(|value| Sequence::from(AtomicValue::from(value)))
            .map_err(|_| EvalError::numeric_overflow())
    }

    /// The single numeric item of `value`, `None` if empty. Untyped values are taken as doubles.
    fn numeric_arg(value: &Sequence<TNode>) -> Result<Option<AtomicValue>, EvalError> {
        match value.single_atomic()? {
            Some(value @ AtomicValue::Untyped(_)) => value
                .cast(AtomicType::BuiltIn(BuiltInType::Double))
                .map(Some),
            Some(value) if value.is_numeric() => Ok(Some(value)),
            Some(_) => Err(EvalError::new(
                "XPTY0004",
                "a numeric argument was expected",
            )),
            None => Ok(None),
        }
    }

    /// A numeric argument as `f64`, NaN for the empty sequence.
    fn double_arg(value: &Sequence<TNode>) -> Result<f64, EvalError> {
        match Self::numeric_arg(value)? {
            Some(value) => value.to_double().ok_or_else(EvalError::numeric_overflow),
            None => Ok(f64::NAN),
        }
    }

    /// The atomized values of `value` for `sum` and `avg`, see [`AtomicValue::into_summand`].
    fn summands(value: &Sequence<TNode>) -> Result<Vec<AtomicValue>, EvalError> {
        value
            .atomize()
            .into_iter()
            .map(AtomicValue::into_summand)
            .collect()
    }

    fn node_arg(
        args: &[Sequence<TNode>],
        focus: &Focus<TNode>,
    ) -> Result<Option<TNode>, EvalError> {
        match Self::context_or_arg(args, focus).items() {
            [] => Ok(None),
            [Item::Node(node)] => Ok(Some(*node)),
            _ => Err(EvalError::new("XPTY0004", "a single node was expected")),
        }
    }

    /// The first argument, or the context item for the zero-argument form.
    fn context_or_arg<'s>(
        args: &'s [Sequence<TNode>],
        focus: &Focus<TNode>,
    ) -> Cow<'s, Sequence<TNode>> {
        match args.first() {
            Some(arg) => Cow::Borrowed(arg),
            None => Cow::Owned(Sequence::from(vec![focus.item.clone()])),
        }
    }

    /// The argument at `index`. The compiler checks the arity, so a missing one is an error of the
    /// function table and reported as such.
    fn arg(args: &[Sequence<TNode>], index: usize) -> Result<&Sequence<TNode>, EvalError> {
        args.get(index)
            .ok_or_else(|| EvalError::new("XPST0017", "missing function argument"))
    }
}

/// Rounds half towards positive infinity like [`round_double`].
fn round_float(value: f32) -> f32 {
    if !value.is_finite() || value == 0.0 {
        return value;
    }

    let floor = value.floor();
    let rounded = if value - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    };

    if rounded == 0.0 && value < 0.0 {
        -0.0
    } else {
        rounded
    }
}

/// Rounds half towards positive infinity, as `XPath` 2.0 requires. `x - floor` is exact for
/// doubles, which avoids the error of `floor(x + 0.5)` for `0.49999999999999994`.
fn round_double(value: f64) -> f64 {
    if !value.is_finite() || value == 0.0 {
        return value;
    }

    let floor = value.floor();
    let rounded = if value - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    };

    if rounded == 0.0 && value < 0.0 {
        -0.0
    } else {
        rounded
    }
}

/// Characters of `text` whose 1-based position `p` satisfies `start <= p < start + length`,
/// with `start` and `length` rounded like `round`.
fn substring(text: &str, start: f64, length: Option<f64>) -> String {
    let start = round_double(start);
    let end = length.map_or(f64::INFINITY, |length| start + round_double(length));
    let mut position = 0.0_f64;

    text.chars()
        .filter(|_| {
            position += 1.0;

            position >= start && position < end
        })
        .collect()
}
