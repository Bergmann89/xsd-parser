//! The implementations of the built-in functions.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::marker::PhantomData;

use rust_decimal::{Decimal, RoundingStrategy};

use crate::node::XNode;
use crate::program::ir::{ArithOp, BuiltIn, BuiltIn as B, CompareOp};
use crate::value::{AtomicType, AtomicValue, EvalError, Item, Sequence};

use super::axis::NodeExt;
use super::Focus;

impl BuiltIn {
    /// Calls the function with the evaluated `args`.
    pub(super) fn call<'a, N>(
        self,
        args: &[Sequence<N>],
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError>
    where
        N: XNode<'a>,
    {
        Functions::call(self, args, focus)
    }
}

/// The implementations of the built-in functions that work on sequences of `N`. A type of its
/// own, so the node bound is written once.
pub(super) struct Functions<N>(PhantomData<N>);

impl<'a, N> Functions<N>
where
    N: XNode<'a>,
{
    /// Calls `function` with the evaluated `args`.
    fn call(
        function: BuiltIn,
        args: &[Sequence<N>],
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        match function {
            B::Count => Self::integer(Self::arg(args, 0)?.len()),
            B::Sum => total(&Self::numeric_values(Self::arg(args, 0)?)?).map(Sequence::from),
            B::Avg => Self::average(Self::arg(args, 0)?),
            B::Min => Self::extreme(Self::arg(args, 0)?, CompareOp::Lt),
            B::Max => Self::extreme(Self::arg(args, 0)?, CompareOp::Gt),
            B::Abs | B::Round | B::Floor | B::Ceiling => {
                Self::rounding(function, Self::arg(args, 0)?)
            }
            B::StringLength => {
                let text = Self::text(&Self::context_or_arg(args, focus))?;

                Self::integer(text.chars().count())
            }
            B::StringToCodepoints => Ok(Self::text(Self::arg(args, 0)?)?
                .chars()
                .map(|c| Item::Atomic(AtomicValue::Integer(i64::from(u32::from(c)))))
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
            B::DistinctValues => Ok(Self::distinct_values(Self::arg(args, 0)?)),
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
        }
    }

    fn normalize_space(value: &Sequence<N>) -> Result<Sequence<N>, EvalError> {
        let text = Self::text(value)?;
        let words: Vec<_> = text
            .split(XML_WHITESPACE)
            .filter(|word| !word.is_empty())
            .collect();

        Ok(Sequence::from(words.join(" ")))
    }

    fn substring_of(args: &[Sequence<N>]) -> Result<Sequence<N>, EvalError> {
        let start = Self::double_arg(Self::arg(args, 1)?)?;
        let length = args.get(2).map(Self::double_arg).transpose()?;

        Ok(Sequence::from(substring(
            &Self::text(Self::arg(args, 0)?)?,
            start,
            length,
        )))
    }

    /// `substring-before` (`before`) and `substring-after`, empty if the part is not found.
    fn split_at_part(args: &[Sequence<N>], before: bool) -> Result<Sequence<N>, EvalError> {
        let (text, part) = (
            Self::text(Self::arg(args, 0)?)?,
            Self::text(Self::arg(args, 1)?)?,
        );
        let found = text
            .split_once(&part)
            .map(|(head, tail)| if before { head } else { tail });

        Ok(Sequence::from(found.unwrap_or_default().to_owned()))
    }

    fn concat(args: &[Sequence<N>]) -> Result<Sequence<N>, EvalError> {
        let mut result = String::new();
        for arg in args {
            result.push_str(&Self::text(arg)?);
        }

        Ok(Sequence::from(result))
    }

    fn string_join(args: &[Sequence<N>]) -> Result<Sequence<N>, EvalError> {
        let parts: Vec<_> = Self::arg(args, 0)?
            .atomize()
            .iter()
            .map(ToString::to_string)
            .collect();

        Ok(Sequence::from(
            parts.join(&Self::text(Self::arg(args, 1)?)?),
        ))
    }

    fn string_of(value: &Sequence<N>) -> Result<Sequence<N>, EvalError> {
        match value.items() {
            [] => Ok(Sequence::from(String::new())),
            [Item::Node(node)] => Ok(Sequence::from(node.string_value())),
            [Item::Atomic(value)] => Ok(Sequence::from(value.to_string())),
            _ => Err(EvalError::new("XPTY0004", "a single item was expected")),
        }
    }

    /// `number`: NaN for the empty sequence and for values that do not convert.
    fn number(value: &Sequence<N>) -> Result<Sequence<N>, EvalError> {
        let number = match value.single_atomic()? {
            Some(value) => value
                .cast(AtomicType::Double)
                .unwrap_or(AtomicValue::Double(f64::NAN)),
            None => AtomicValue::Double(f64::NAN),
        };

        Ok(Sequence::from(number))
    }

    fn root(value: &Sequence<N>) -> Result<Sequence<N>, EvalError> {
        match value.items() {
            [] => Ok(Sequence::new()),
            [Item::Node(node)] => Ok(Sequence::from(node.top())),
            _ => Err(EvalError::new("XPTY0004", "a single node was expected")),
        }
    }

    fn average(values: &Sequence<N>) -> Result<Sequence<N>, EvalError> {
        let values = Self::numeric_values(values)?;
        if values.is_empty() {
            return Ok(Sequence::new());
        }
        let count = i64::try_from(values.len()).map_err(|_| EvalError::numeric_overflow())?;

        ArithOp::Div
            .apply(&total(&values)?, &AtomicValue::Integer(count))
            .map(Sequence::from)
    }

    /// The minimum (`Lt`) or maximum (`Gt`) of numbers or of strings.
    fn extreme(values: &Sequence<N>, op: CompareOp) -> Result<Sequence<N>, EvalError> {
        let values: Vec<_> = values
            .atomize()
            .into_iter()
            .map(|value| match value {
                AtomicValue::UntypedAtomic(_) => value.cast(AtomicType::Double),
                other => Ok(other),
            })
            .collect::<Result<_, _>>()?;

        Ok(extreme_of(values, op)?
            .map(Sequence::from)
            .unwrap_or_default())
    }

    /// `abs`, `floor`, `ceiling` and `round`, keeping the numeric type of the argument.
    fn rounding(function: BuiltIn, value: &Sequence<N>) -> Result<Sequence<N>, EvalError> {
        let Some(value) = Self::numeric_arg(value)? else {
            return Ok(Sequence::new());
        };
        let result = match (function, value) {
            (B::Abs, AtomicValue::Integer(value)) => AtomicValue::Integer(
                value
                    .checked_abs()
                    .ok_or_else(EvalError::numeric_overflow)?,
            ),
            (_, value @ AtomicValue::Integer(_)) => value,
            (B::Abs, AtomicValue::Decimal(value)) => AtomicValue::Decimal(value.abs()),
            (B::Floor, AtomicValue::Decimal(value)) => AtomicValue::Decimal(value.floor()),
            (B::Ceiling, AtomicValue::Decimal(value)) => AtomicValue::Decimal(value.ceil()),
            (_, AtomicValue::Decimal(value)) => AtomicValue::Decimal(round_decimal(value)),
            (B::Abs, AtomicValue::Double(value)) => AtomicValue::Double(value.abs()),
            (B::Floor, AtomicValue::Double(value)) => AtomicValue::Double(value.floor()),
            (B::Ceiling, AtomicValue::Double(value)) => AtomicValue::Double(value.ceil()),
            (_, AtomicValue::Double(value)) => AtomicValue::Double(round_double(value)),
            (_, value) => value,
        };

        Ok(Sequence::from(result))
    }

    /// Keeps the first of each group of equal values. Untyped values compare as strings, NaN equals
    /// NaN and values of incomparable types are distinct.
    fn distinct_values(values: &Sequence<N>) -> Sequence<N> {
        // Quadratic in the number of values; a hash on a canonical key would scale to long lists.
        let mut distinct: Vec<AtomicValue> = Vec::new();
        for value in values.atomize() {
            if !distinct.iter().any(|seen| same_value(seen, &value)) {
                distinct.push(value);
            }
        }

        distinct.into_iter().map(Item::Atomic).collect()
    }

    fn both_texts<F>(args: &[Sequence<N>], test: F) -> Result<Sequence<N>, EvalError>
    where
        F: Fn(&str, &str) -> bool,
    {
        let (text, part) = (
            Self::text(Self::arg(args, 0)?)?,
            Self::text(Self::arg(args, 1)?)?,
        );

        Ok(Sequence::from(test(&text, &part)))
    }

    fn local_name(node: N) -> String {
        node.name()
            .map(|name| name.local.to_owned())
            .unwrap_or_default()
    }

    fn prefixed_name(node: N) -> String {
        match (node.name(), node.prefix()) {
            (Some(name), Some(prefix)) => format!("{prefix}:{}", name.local),
            (Some(name), None) => name.local.to_owned(),
            (None, _) => String::new(),
        }
    }

    fn integer(value: usize) -> Result<Sequence<N>, EvalError> {
        i64::try_from(value)
            .map(|value| Sequence::from(AtomicValue::Integer(value)))
            .map_err(|_| EvalError::numeric_overflow())
    }

    /// The string value of a single optional item, the empty string for the empty sequence.
    pub(super) fn text(value: &Sequence<N>) -> Result<String, EvalError> {
        Ok(value
            .single_atomic()?
            .map(|value| value.to_string())
            .unwrap_or_default())
    }

    /// The single numeric item of `value`, `None` if empty. Untyped values are taken as doubles.
    fn numeric_arg(value: &Sequence<N>) -> Result<Option<AtomicValue>, EvalError> {
        match value.single_atomic()? {
            Some(value @ AtomicValue::UntypedAtomic(_)) => value.cast(AtomicType::Double).map(Some),
            Some(value) if value.is_numeric() => Ok(Some(value)),
            Some(_) => Err(EvalError::new(
                "XPTY0004",
                "a numeric argument was expected",
            )),
            None => Ok(None),
        }
    }

    /// A numeric argument as `f64`, NaN for the empty sequence.
    fn double_arg(value: &Sequence<N>) -> Result<f64, EvalError> {
        match Self::numeric_arg(value)? {
            Some(value) => value.to_double().ok_or_else(EvalError::numeric_overflow),
            None => Ok(f64::NAN),
        }
    }

    /// The atomized values of `value` for `sum` and `avg`, see [`numeric_value`].
    fn numeric_values(value: &Sequence<N>) -> Result<Vec<AtomicValue>, EvalError> {
        value.atomize().into_iter().map(numeric_value).collect()
    }

    fn node_arg(args: &[Sequence<N>], focus: &Focus<N>) -> Result<Option<N>, EvalError> {
        match Self::context_or_arg(args, focus).items() {
            [] => Ok(None),
            [Item::Node(node)] => Ok(Some(*node)),
            _ => Err(EvalError::new("XPTY0004", "a single node was expected")),
        }
    }

    /// The first argument, or the context item for the zero-argument form.
    fn context_or_arg<'s>(args: &'s [Sequence<N>], focus: &Focus<N>) -> Cow<'s, Sequence<N>> {
        match args.first() {
            Some(arg) => Cow::Borrowed(arg),
            None => Cow::Owned(Sequence::from(vec![focus.item.clone()])),
        }
    }

    /// The argument at `index`. The compiler checks the arity, so a missing one is an error of the
    /// function table and reported as such.
    fn arg(args: &[Sequence<N>], index: usize) -> Result<&Sequence<N>, EvalError> {
        args.get(index)
            .ok_or_else(|| EvalError::new("XPST0017", "missing function argument"))
    }
}

/// The numeric value of one item for `sum` and `avg`: untyped values become doubles and
/// anything else that is not numeric is `FORG0006`.
pub(crate) fn numeric_value(value: AtomicValue) -> Result<AtomicValue, EvalError> {
    match value {
        AtomicValue::UntypedAtomic(_) => value.cast(AtomicType::Double),
        value if value.is_numeric() => Ok(value),
        _ => Err(EvalError::new("FORG0006", "a numeric value was expected")),
    }
}

/// The minimum (`Lt`) or maximum (`Gt`) of `values`, whose untyped items are already doubles,
/// `None` for no values.
pub(crate) fn extreme_of(
    values: Vec<AtomicValue>,
    op: CompareOp,
) -> Result<Option<AtomicValue>, EvalError> {
    let numeric = values.iter().all(AtomicValue::is_numeric);
    if !numeric
        && !values
            .iter()
            .all(|value| matches!(value, AtomicValue::String(_)))
    {
        return Err(EvalError::new(
            "FORG0006",
            "min and max need values that are all numbers or all strings",
        ));
    }
    if numeric && values.iter().any(is_nan) {
        return Ok(Some(AtomicValue::Double(f64::NAN)));
    }
    let values = promote_numeric(values)?;

    let mut values = values.into_iter();
    let Some(mut best) = values.next() else {
        return Ok(None);
    };
    for value in values {
        if op.atomic(&value, &best)? {
            best = value;
        }
    }

    Ok(Some(best))
}

/// `sum` of already validated numeric values, `0` for no values.
fn total(values: &[AtomicValue]) -> Result<AtomicValue, EvalError> {
    let mut values = values.iter();
    let Some(first) = values.next() else {
        return Ok(AtomicValue::Integer(0));
    };
    let mut total = first.clone();
    for value in values {
        total = ArithOp::Add.apply(&total, value)?;
    }

    Ok(total)
}

/// Converts numbers to their common type: `xs:double` if any is one, else `xs:decimal` if any is
/// one. Strings are returned unchanged.
fn promote_numeric(values: Vec<AtomicValue>) -> Result<Vec<AtomicValue>, EvalError> {
    let has = |ty| values.iter().any(|value| value.atomic_type() == ty);
    let target = if has(AtomicType::Double) {
        AtomicType::Double
    } else if has(AtomicType::Decimal) {
        AtomicType::Decimal
    } else {
        return Ok(values);
    };

    values.into_iter().map(|value| value.cast(target)).collect()
}

/// Rounds half towards positive infinity, as `XPath` 2.0 requires. `x - floor` is exact for
/// doubles, which avoids the error of `floor(x + 0.5)` for `0.49999999999999994`.
#[allow(
    clippy::float_cmp,
    reason = "comparing with zero is exact, and a zero result keeps the sign of the input"
)]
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

fn round_decimal(value: Decimal) -> Decimal {
    let strategy = if value.is_sign_negative() {
        RoundingStrategy::MidpointTowardZero
    } else {
        RoundingStrategy::MidpointAwayFromZero
    };

    value.round_dp_with_strategy(0, strategy)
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

pub(crate) fn same_value(left: &AtomicValue, right: &AtomicValue) -> bool {
    match (left, right) {
        (
            AtomicValue::String(l) | AtomicValue::UntypedAtomic(l),
            AtomicValue::String(r) | AtomicValue::UntypedAtomic(r),
        ) => l == r,
        (AtomicValue::Boolean(l), AtomicValue::Boolean(r)) => l == r,
        (l, r) if l.is_numeric() && r.is_numeric() => {
            l.numeric_cmp(r) == Some(Ordering::Equal) || (is_nan(l) && is_nan(r))
        }
        _ => false,
    }
}

pub(crate) fn is_nan(value: &AtomicValue) -> bool {
    value.to_double().is_some_and(f64::is_nan)
}

/// The characters XML treats as whitespace.
const XML_WHITESPACE: [char; 4] = [' ', '\t', '\r', '\n'];
