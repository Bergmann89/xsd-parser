//! Comparison and arithmetic on atomic values.

use std::borrow::Cow;
use std::cmp::Ordering;

use xsd_parser_types::xml::{BuiltInType, DateTimeKind, Decimal, Integer};

use crate::program::ir::{ArithOp, CompareOp};
use crate::program::Pass;
use crate::value::{compare_date_times, AtomicType, AtomicValue, EvalError, Number};

impl CompareOp {
    /// General comparison: true if any pair of `left` and `right` compares true. The pairs are
    /// visited in order and the search stops at the first match, so an error in a later pair is
    /// only raised when no earlier pair matched.
    pub(crate) fn general(
        self,
        left: &[AtomicValue],
        right: &[AtomicValue],
        pass: &Pass,
    ) -> Result<bool, EvalError> {
        for l in left {
            for r in right {
                let matched = match (l.text(), r.text()) {
                    (Some(l), Some(r)) => self.holds(Some(l.cmp(r))),
                    _ => {
                        let lhs = l.general_operand(r)?;
                        let rhs = r.general_operand(l)?;

                        self.atomic(&lhs, &rhs, pass)?
                    }
                };

                if matched {
                    return Ok(true);
                }
            }
        }

        Ok(false)
    }

    /// Value comparison of two single atomic values. Untyped values are compared as strings.
    pub(crate) fn value(
        self,
        left: &AtomicValue,
        right: &AtomicValue,
        pass: &Pass,
    ) -> Result<bool, EvalError> {
        match (left.text(), right.text()) {
            (Some(l), Some(r)) => Ok(self.holds(Some(l.cmp(r)))),
            _ => self.atomic(&left.untyped_as_string(), &right.untyped_as_string(), pass),
        }
    }

    /// The minimum (`Lt`) or maximum (`Gt`) of `values`, whose untyped items are already doubles,
    /// `None` for no values.
    pub(crate) fn extreme(
        self,
        values: Vec<AtomicValue>,
        pass: &Pass,
    ) -> Result<Option<AtomicValue>, EvalError> {
        let numeric = values.iter().all(AtomicValue::is_numeric);
        if !numeric && !is_ordered_family(&values) {
            return Err(EvalError::new(
                "FORG0006",
                "min and max need values that are all numbers, all strings or all dates, times or \
                 durations of one type",
            ));
        }

        let values = promote_numeric(values)?;
        if let Some(nan) = values.iter().find(|x| x.is_nan()) {
            return Ok(Some(nan.clone()));
        }

        let mut values = values.into_iter();
        let Some(mut best) = values.next() else {
            return Ok(None);
        };

        for value in values {
            if self.atomic(&value, &best, pass)? {
                best = value;
            }
        }

        Ok(Some(best))
    }

    /// Compares two atomic values of comparable types.
    pub(crate) fn atomic(
        self,
        left: &AtomicValue,
        right: &AtomicValue,
        pass: &Pass,
    ) -> Result<bool, EvalError> {
        let ordering = if let (Some(l), Some(r)) = (left.string(), right.string()) {
            Some(l.cmp(r))
        } else if let (Some(l), Some(r)) = (left.boolean(), right.boolean()) {
            Some(l.cmp(&r))
        } else if let (Some(l), Some(r)) = (left.number(), right.number()) {
            l.compare(r)
        } else if let Some(relation) = Relation::of(left, right, pass)? {
            return relation.holds(self, left, right);
        } else {
            return Err(EvalError::new(
                "XPTY0004",
                format!(
                    "cannot compare {} with {}",
                    left.atomic_type(),
                    right.atomic_type()
                ),
            ));
        };

        Ok(self.holds(ordering))
    }

    /// Whether `ordering` satisfies the operator; `None` (NaN) satisfies only `Ne`.
    fn holds(self, ordering: Option<Ordering>) -> bool {
        match self {
            CompareOp::Eq => ordering == Some(Ordering::Equal),
            CompareOp::Ne => ordering != Some(Ordering::Equal),
            CompareOp::Lt => ordering == Some(Ordering::Less),
            CompareOp::Le => matches!(ordering, Some(Ordering::Less | Ordering::Equal)),
            CompareOp::Gt => ordering == Some(Ordering::Greater),
            CompareOp::Ge => matches!(ordering, Some(Ordering::Greater | Ordering::Equal)),
        }
    }
}

impl ArithOp {
    /// The mean of `count` items whose sum is `sum`.
    pub(crate) fn mean(
        sum: &AtomicValue,
        count: usize,
        pass: &Pass,
    ) -> Result<AtomicValue, EvalError> {
        let count = i64::try_from(count).map_err(|_| EvalError::numeric_overflow())?;

        Self::Div.apply(sum, &AtomicValue::from(count), pass)
    }

    /// The sum of `values`, `0` for no values.
    pub(crate) fn sum(values: &[AtomicValue], pass: &Pass) -> Result<AtomicValue, EvalError> {
        let mut values = values.iter();
        let Some(first) = values.next() else {
            return Ok(AtomicValue::from(0));
        };

        let mut total = first.clone();
        for value in values {
            total = Self::accumulate(&total, value, pass)?;
        }

        Ok(total)
    }

    /// Adds an item to a running sum. Durations sum with their own type only.
    pub(crate) fn accumulate(
        total: &AtomicValue,
        value: &AtomicValue,
        pass: &Pass,
    ) -> Result<AtomicValue, EvalError> {
        let duration = total.duration().is_some() || value.duration().is_some();
        if duration && total.atomic_type() != value.atomic_type() {
            return Err(EvalError::new(
                "FORG0006",
                "durations only sum with durations of their own type",
            ));
        }

        Self::Add.apply(total, value, pass)
    }

    /// Applies the operator to two numeric values, or to dates, times and durations. The result
    /// of an operation on integers is checked against the limit of their digits, so no number
    /// grows beyond it.
    pub(crate) fn apply(
        self,
        left: &AtomicValue,
        right: &AtomicValue,
        pass: &Pass,
    ) -> Result<AtomicValue, EvalError> {
        if let Some(result) = self.temporal(left, right, pass)? {
            return Ok(result);
        }

        let left = left.numeric_operand()?;
        let right = right.numeric_operand()?;
        let (Some(l), Some(r)) = (left.number(), right.number()) else {
            return Err(EvalError::not_numeric());
        };

        match (l, r) {
            (Number::Integer(l), Number::Integer(r)) => self.integers(l, r),
            (Number::Double(_), _) | (_, Number::Double(_)) => {
                self.doubles(l.to_double(), r.to_double())
            }
            (Number::Float(_), _) | (_, Number::Float(_)) => {
                self.floats(l.to_float(), r.to_float())
            }
            _ => match (l.to_decimal(), r.to_decimal()) {
                (Some(l), Some(r)) => self.decimals(l, r),
                _ => Err(EvalError::arithmetic_overflow(
                    "operand is out of range for xs:decimal",
                )),
            },
        }
    }

    fn integers(self, left: &Integer, right: &Integer) -> Result<AtomicValue, EvalError> {
        let result = match self {
            ArithOp::Add => left + right,
            ArithOp::Sub => left - right,
            ArithOp::Mul => left * right,
            ArithOp::Div => {
                return match (
                    Number::Integer(left).to_decimal(),
                    Number::Integer(right).to_decimal(),
                ) {
                    (Some(left), Some(right)) => self.decimals(left, right),
                    _ => Err(EvalError::arithmetic_overflow(
                        "operand is out of range for xs:decimal",
                    )),
                };
            }
            ArithOp::IDiv => left
                .checked_div(right)
                .map_err(|_| EvalError::division_by_zero())?,
            ArithOp::Mod => left
                .checked_rem(right)
                .map_err(|_| EvalError::division_by_zero())?,
        };

        if result.is_within_limit() {
            Ok(AtomicValue::from(result))
        } else {
            Err(EvalError::arithmetic_overflow("integer overflow"))
        }
    }

    /// Applies the operator to two decimals, an overflow or a division by zero is an error.
    fn decimals(self, left: Decimal, right: Decimal) -> Result<AtomicValue, EvalError> {
        if right.is_zero() && matches!(self, ArithOp::Div | ArithOp::IDiv | ArithOp::Mod) {
            return Err(EvalError::division_by_zero());
        }

        let checked = match self {
            ArithOp::Add => left.checked_add(&right),
            ArithOp::Sub => left.checked_sub(&right),
            ArithOp::Mul => left.checked_mul(&right),
            ArithOp::Div => left.checked_div(&right),
            ArithOp::IDiv => {
                return left
                    .checked_div(&right)
                    .map(|quotient| AtomicValue::from(quotient.truncate()))
                    .map_err(|_| {
                        EvalError::arithmetic_overflow("integer division result is out of range")
                    });
            }
            ArithOp::Mod => left.checked_rem(&right),
        };

        checked
            .map(AtomicValue::from)
            .map_err(|_| EvalError::arithmetic_overflow("decimal overflow"))
    }

    /// Applies the operator to two floats, like [`doubles`](Self::doubles).
    fn floats(self, left: f32, right: f32) -> Result<AtomicValue, EvalError> {
        Ok(AtomicValue::from(match self {
            ArithOp::Add => left + right,
            ArithOp::Sub => left - right,
            ArithOp::Mul => left * right,
            ArithOp::Div => left / right,
            ArithOp::Mod => left % right,
            ArithOp::IDiv => {
                if right == 0.0 {
                    return Err(EvalError::division_by_zero());
                }

                if !left.is_finite() || right.is_nan() {
                    return Err(EvalError::arithmetic_overflow(
                        "integer division of NaN or infinity",
                    ));
                }

                return AtomicValue::from(left / right)
                    .cast(AtomicType::BuiltIn(BuiltInType::Integer))
                    .map_err(|_| {
                        EvalError::arithmetic_overflow("integer division result is out of range")
                    });
            }
        }))
    }

    /// Applies the operator to two doubles. Only `idiv` by zero is an error, the other operators follow
    /// IEEE 754.
    fn doubles(self, left: f64, right: f64) -> Result<AtomicValue, EvalError> {
        Ok(AtomicValue::from(match self {
            ArithOp::Add => left + right,
            ArithOp::Sub => left - right,
            ArithOp::Mul => left * right,
            ArithOp::Div => left / right,
            ArithOp::Mod => left % right,
            ArithOp::IDiv => {
                if right == 0.0 {
                    return Err(EvalError::division_by_zero());
                }

                if !left.is_finite() || right.is_nan() {
                    return Err(EvalError::arithmetic_overflow(
                        "integer division of NaN or infinity",
                    ));
                }

                return AtomicValue::from(left / right)
                    .cast(AtomicType::BuiltIn(BuiltInType::Integer))
                    .map_err(|_| {
                        EvalError::arithmetic_overflow("integer division result is out of range")
                    });
            }
        }))
    }
}

impl AtomicValue {
    /// Orders two numeric values, `None` if either is not numeric or one of them is NaN.
    pub(crate) fn numeric_cmp(&self, right: &AtomicValue) -> Option<Ordering> {
        self.number()?.compare(right.number()?)
    }

    /// Unary plus: the numeric value itself (untyped values are taken as doubles).
    pub(crate) fn plus(&self) -> Result<AtomicValue, EvalError> {
        self.numeric_operand().map(Cow::into_owned)
    }

    /// Arithmetic negation of a numeric value (untyped values are taken as doubles).
    pub(crate) fn negate(&self) -> Result<AtomicValue, EvalError> {
        match self.numeric_operand()?.number() {
            Some(Number::Integer(value)) => Ok(AtomicValue::from(-value)),
            Some(Number::Decimal(value)) => Ok(AtomicValue::from(-*value)),
            Some(Number::Float(value)) => Ok(AtomicValue::from(-value)),
            Some(Number::Double(value)) => Ok(AtomicValue::from(-value)),
            None => Err(EvalError::not_numeric()),
        }
    }

    /// The value as a double: exact for doubles, converted for integers and decimals.
    pub(crate) fn to_double(&self) -> Option<f64> {
        self.number().map(Number::to_double)
    }

    /// The value of an item for `sum` and `avg`: untyped values become doubles, numbers and the
    /// year-month and day-time durations stay, anything else is `FORG0006`.
    pub(crate) fn into_summand(self) -> Result<AtomicValue, EvalError> {
        match self {
            AtomicValue::Untyped(_) => self.cast(AtomicType::BuiltIn(BuiltInType::Double)),
            value if value.is_numeric() || value.is_calculated_duration() => Ok(value),
            _ => Err(EvalError::new(
                "FORG0006",
                "a number or a duration of one type was expected",
            )),
        }
    }

    /// Whether the value is a number that is NaN.
    pub(crate) fn is_nan(&self) -> bool {
        self.number().is_some_and(Number::is_nan)
    }

    /// Whether the values are equal for `distinct-values`: untyped values compare as strings and
    /// NaN equals NaN. Numbers of different types are compared as numbers, any other pair of
    /// typed values by their equality. A pair of an untyped value and a typed value that is not
    /// a string is distinct.
    pub(crate) fn same_value(&self, other: &AtomicValue, pass: &Pass) -> bool {
        if let (Some(l), Some(r)) = (self.text(), other.text()) {
            l == r
        } else if let (Some(l), Some(r)) = (self.number(), other.number()) {
            l.compare(r) == Some(Ordering::Equal) || (l.is_nan() && r.is_nan())
        } else if let (Some(l), Some(r)) = (self.date_time(), other.date_time()) {
            compare_date_times(l, r, pass.implicit_offset()) == Ok(Some(Ordering::Equal))
        } else if let (AtomicValue::Typed(l), AtomicValue::Typed(r)) = (self, other) {
            l == r
        } else {
            false
        }
    }

    fn untyped_as_string(&self) -> Cow<'_, AtomicValue> {
        match self {
            AtomicValue::Untyped(text) => Cow::Owned(AtomicValue::from(text.clone())),
            other => Cow::Borrowed(other),
        }
    }

    /// Untyped values are taken as doubles, strings and booleans are rejected.
    pub(super) fn numeric_operand(&self) -> Result<Cow<'_, AtomicValue>, EvalError> {
        match self {
            AtomicValue::Untyped(_) => self
                .cast(AtomicType::BuiltIn(BuiltInType::Double))
                .map(Cow::Owned),
            other if other.is_numeric() => Ok(Cow::Borrowed(other)),
            _ => Err(EvalError::not_numeric()),
        }
    }

    /// Converts an untyped operand of a general comparison to the type of the other operand: a
    /// string for strings and untyped values, a double for numbers, the type itself otherwise.
    fn general_operand(&self, other: &AtomicValue) -> Result<Cow<'_, AtomicValue>, EvalError> {
        let AtomicValue::Untyped(text) = self else {
            return Ok(Cow::Borrowed(self));
        };

        Ok(Cow::Owned(if other.text().is_some() {
            AtomicValue::from(text.clone())
        } else if other.is_numeric() {
            self.cast(AtomicType::BuiltIn(BuiltInType::Double))?
        } else {
            self.cast(other.atomic_type())?
        }))
    }
}

/// How two values of a type that is not a string, a boolean or a number relate.
enum Relation {
    /// The type has an order, which is `None` for two values that have none.
    Ordered(Option<Ordering>),
    /// The type has `eq` and `ne` only.
    Equality(bool),
}

impl Relation {
    /// The relation of two dates, times or durations, `None` for any other pair.
    fn of(left: &AtomicValue, right: &AtomicValue, pass: &Pass) -> Result<Option<Self>, EvalError> {
        if let (Some(l), Some(r)) = (left.date_time(), right.date_time()) {
            let order = compare_date_times(l, r, pass.implicit_offset())?;

            return Ok(Some(if has_order(l.kind()) {
                Self::Ordered(order)
            } else {
                Self::Equality(order == Some(Ordering::Equal))
            }));
        }

        if let (Some(l), Some(r)) = (left.name_or_binary(), right.name_or_binary()) {
            return Ok(
                (left.atomic_type() == right.atomic_type()).then_some(Self::Equality(l == r))
            );
        }

        let (Some(l), Some(r)) = (left.duration(), right.duration()) else {
            return Ok(None);
        };

        let ordered = [BuiltInType::YearMonthDuration, BuiltInType::DayTimeDuration]
            .into_iter()
            .map(AtomicType::BuiltIn)
            .any(|type_| left.atomic_type() == type_ && right.atomic_type() == type_);

        Ok(Some(if ordered {
            Self::Ordered(l.compare(r))
        } else {
            Self::Equality(l == r)
        }))
    }

    /// Whether `op` holds for the values, which are those of the relation.
    fn holds(
        &self,
        op: CompareOp,
        left: &AtomicValue,
        right: &AtomicValue,
    ) -> Result<bool, EvalError> {
        match (self, op) {
            (Self::Ordered(order), op) => Ok(op.holds(*order)),
            (Self::Equality(equal), CompareOp::Eq) => Ok(*equal),
            (Self::Equality(equal), CompareOp::Ne) => Ok(!*equal),
            (Self::Equality(_), _) => Err(EvalError::new(
                "XPTY0004",
                format!(
                    "{} and {} have no order, only eq and ne",
                    left.atomic_type(),
                    right.atomic_type()
                ),
            )),
        }
    }
}

/// Whether the values of a date or time type are ordered, as opposed to having `eq` and `ne` only.
fn has_order(kind: DateTimeKind) -> bool {
    matches!(
        kind,
        DateTimeKind::DateTime | DateTimeKind::Date | DateTimeKind::Time
    )
}

/// Whether `values` are all strings or all dates, times or durations of one type that has an
/// order.
fn is_ordered_family(values: &[AtomicValue]) -> bool {
    let ordered = |value: &AtomicValue| {
        let date = value.date_time().is_some_and(|date| has_order(date.kind()));

        (date || value.is_calculated_duration()).then(|| value.atomic_type())
    };

    values.iter().all(|value| value.string().is_some())
        || values
            .first()
            .and_then(ordered)
            .is_some_and(|first| values.iter().all(|value| ordered(value) == Some(first)))
}

/// Converts numbers to their common type: `xs:double` if any is one, else `xs:float`, else
/// `xs:decimal` if any is one. Strings are returned unchanged.
fn promote_numeric(values: Vec<AtomicValue>) -> Result<Vec<AtomicValue>, EvalError> {
    let Some(target) = [
        BuiltInType::Double,
        BuiltInType::Float,
        BuiltInType::Decimal,
    ]
    .into_iter()
    .map(AtomicType::BuiltIn)
    .find(|&target| values.iter().any(|value| value.atomic_type() == target)) else {
        return Ok(values);
    };

    values.into_iter().map(|value| value.cast(target)).collect()
}
