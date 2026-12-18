//! The table of the casts between the primitive types.

use xsd_parser_types::xml::BuiltInType;

use super::AtomicType;

use self::Cast::{Always as Y, Maybe as M, Never as N};

/// What a cast from one primitive type to another does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cast {
    /// Every value can be cast.
    Always,
    /// Some values can be cast and some cannot.
    Maybe,
    /// No value can be cast: a type error.
    Never,
}

/// The types of the rows and columns of [`CASTS`]: the primitive types, `xs:integer` and the
/// two durations that derive from `xs:duration`, and `xs:untypedAtomic`.
pub(crate) const PRIMITIVES: [AtomicType; 22] = [
    AtomicType::UntypedAtomic,
    AtomicType::BuiltIn(BuiltInType::String),
    AtomicType::BuiltIn(BuiltInType::Float),
    AtomicType::BuiltIn(BuiltInType::Double),
    AtomicType::BuiltIn(BuiltInType::Decimal),
    AtomicType::BuiltIn(BuiltInType::Integer),
    AtomicType::BuiltIn(BuiltInType::Duration),
    AtomicType::BuiltIn(BuiltInType::YearMonthDuration),
    AtomicType::BuiltIn(BuiltInType::DayTimeDuration),
    AtomicType::BuiltIn(BuiltInType::DateTime),
    AtomicType::BuiltIn(BuiltInType::Time),
    AtomicType::BuiltIn(BuiltInType::Date),
    AtomicType::BuiltIn(BuiltInType::GYearMonth),
    AtomicType::BuiltIn(BuiltInType::GYear),
    AtomicType::BuiltIn(BuiltInType::GMonthDay),
    AtomicType::BuiltIn(BuiltInType::GDay),
    AtomicType::BuiltIn(BuiltInType::GMonth),
    AtomicType::BuiltIn(BuiltInType::Boolean),
    AtomicType::BuiltIn(BuiltInType::Base64Binary),
    AtomicType::BuiltIn(BuiltInType::HexBinary),
    AtomicType::BuiltIn(BuiltInType::AnyUri),
    AtomicType::BuiltIn(BuiltInType::QName),
];

/// The casts between the types of [`PRIMITIVES`], by row (source) and column (target), as the
/// specification lists them. `xs:NOTATION` is no cast target, so it has no row and no column.
#[rustfmt::skip]
pub(crate) const CASTS: [[Cast; 22]; 22] = [
    //  uA str flt dbl dec int dur yMD dTD dT  tim dat gYM gYr gMD gDy gMo bol b64 hxB uri QN
    [Y, Y, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M, N], // uA
    [Y, Y, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M, M], // str
    [Y, Y, Y, Y, M, M, N, N, N, N, N, N, N, N, N, N, N, Y, N, N, N, N], // flt
    [Y, Y, Y, Y, M, M, N, N, N, N, N, N, N, N, N, N, N, Y, N, N, N, N], // dbl
    [Y, Y, Y, Y, Y, Y, N, N, N, N, N, N, N, N, N, N, N, Y, N, N, N, N], // dec
    [Y, Y, Y, Y, Y, Y, N, N, N, N, N, N, N, N, N, N, N, Y, N, N, N, N], // int
    [Y, Y, N, N, N, N, Y, Y, Y, N, N, N, N, N, N, N, N, N, N, N, N, N], // dur
    [Y, Y, N, N, N, N, Y, Y, Y, N, N, N, N, N, N, N, N, N, N, N, N, N], // yMD
    [Y, Y, N, N, N, N, Y, Y, Y, N, N, N, N, N, N, N, N, N, N, N, N, N], // dTD
    [Y, Y, N, N, N, N, N, N, N, Y, Y, Y, Y, Y, Y, Y, Y, N, N, N, N, N], // dT
    [Y, Y, N, N, N, N, N, N, N, N, Y, N, N, N, N, N, N, N, N, N, N, N], // tim
    [Y, Y, N, N, N, N, N, N, N, Y, N, Y, Y, Y, Y, Y, Y, N, N, N, N, N], // dat
    [Y, Y, N, N, N, N, N, N, N, N, N, N, Y, N, N, N, N, N, N, N, N, N], // gYM
    [Y, Y, N, N, N, N, N, N, N, N, N, N, N, Y, N, N, N, N, N, N, N, N], // gYr
    [Y, Y, N, N, N, N, N, N, N, N, N, N, N, N, Y, N, N, N, N, N, N, N], // gMD
    [Y, Y, N, N, N, N, N, N, N, N, N, N, N, N, N, Y, N, N, N, N, N, N], // gDay
    [Y, Y, N, N, N, N, N, N, N, N, N, N, N, N, N, N, Y, N, N, N, N, N], // gMon
    [Y, Y, Y, Y, Y, Y, N, N, N, N, N, N, N, N, N, N, N, Y, N, N, N, N], // bool
    [Y, Y, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, Y, Y, N, N], // b64
    [Y, Y, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, Y, Y, N, N], // hxB
    [Y, Y, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, Y, N], // uri
    [Y, Y, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, N, Y], // QN
];

/// The type of [`PRIMITIVES`] that `type_` is or derives from, `None` for a type that has no
/// atomic values or that is no cast target: `xs:NOTATION`, `xs:anyAtomicType` and the lists.
pub(crate) fn primitive_of(type_: AtomicType) -> Option<AtomicType> {
    match type_ {
        AtomicType::UntypedAtomic => Some(type_),
        AtomicType::BuiltIn(built_in) => {
            let mut current = Some(built_in);
            while let Some(candidate) = current {
                if PRIMITIVES.contains(&AtomicType::BuiltIn(candidate)) {
                    return Some(AtomicType::BuiltIn(candidate));
                }

                current = candidate.base();
            }

            None
        }
    }
}

/// What a cast from `source` to `target` does, `None` if either type is no type of the table.
pub(crate) fn cast_of(source: AtomicType, target: AtomicType) -> Option<Cast> {
    let row = PRIMITIVES
        .iter()
        .position(|&x| Some(x) == primitive_of(source))?;
    let column = PRIMITIVES
        .iter()
        .position(|&x| Some(x) == primitive_of(target))?;

    CASTS.get(row)?.get(column).copied()
}

#[cfg(test)]
mod tests {
    use xsd_parser_types::xml::TypedValue;

    use super::*;

    use crate::value::AtomicValue;

    const GOOD: [(BuiltInType, &str); 20] = [
        (BuiltInType::Float, "1.5"),
        (BuiltInType::Double, "1.5"),
        (BuiltInType::Decimal, "1.5"),
        (BuiltInType::Integer, "1"),
        (BuiltInType::Duration, "P1Y"),
        (BuiltInType::YearMonthDuration, "P1Y"),
        (BuiltInType::DayTimeDuration, "P1D"),
        (BuiltInType::DateTime, "2024-03-01T10:00:00Z"),
        (BuiltInType::Time, "10:00:00Z"),
        (BuiltInType::Date, "2024-03-01Z"),
        (BuiltInType::GYearMonth, "2024-03"),
        (BuiltInType::GYear, "2024"),
        (BuiltInType::GMonthDay, "--03-01"),
        (BuiltInType::GDay, "---01"),
        (BuiltInType::GMonth, "--03"),
        (BuiltInType::Boolean, "true"),
        (BuiltInType::Base64Binary, "AQID"),
        (BuiltInType::HexBinary, "010203"),
        (BuiltInType::AnyUri, "http://x"),
        (BuiltInType::QName, "x"),
    ];

    #[test]
    fn every_cell_of_the_table_does_what_it_says() {
        for (row, &source) in PRIMITIVES.iter().enumerate() {
            for (column, &target) in PRIMITIVES.iter().enumerate() {
                let cell = CASTS[row][column];
                let value = sample(source);
                let name = format!("{source} to {target}");

                match cell {
                    Cast::Never => {
                        assert_eq!(code(value.cast(target)), "XPTY0004", "{name}");
                    }
                    Cast::Always => {
                        assert_eq!(
                            value.cast(target).map(|x| x.atomic_type()),
                            Ok(target),
                            "{name}"
                        );
                    }
                    Cast::Maybe => assert_maybe(source, target, &name),
                }
            }
        }
    }

    #[test]
    fn infinity_and_nan_cast_wherever_a_number_always_casts() {
        let floats = [f32::INFINITY, f32::NEG_INFINITY, f32::NAN].map(AtomicValue::from);
        let doubles = [f64::INFINITY, f64::NEG_INFINITY, f64::NAN].map(AtomicValue::from);

        for value in floats.into_iter().chain(doubles) {
            let source = value.atomic_type();
            let Some(row) = PRIMITIVES.iter().position(|&x| x == source) else {
                continue;
            };

            for (column, &target) in PRIMITIVES.iter().enumerate() {
                if matches!(CASTS[row][column], Cast::Always) {
                    assert_eq!(
                        value.cast(target).map(|x| x.atomic_type()),
                        Ok(target),
                        "{value} from {source} to {target}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_derived_type_casts_as_its_primitive_type() {
        let derived = [
            (BuiltInType::Byte, BuiltInType::Integer),
            (BuiltInType::UnsignedLong, BuiltInType::Integer),
            (BuiltInType::Token, BuiltInType::String),
            (BuiltInType::NcName, BuiltInType::String),
            (BuiltInType::DateTimeStamp, BuiltInType::DateTime),
            (
                BuiltInType::YearMonthDuration,
                BuiltInType::YearMonthDuration,
            ),
        ];

        for (type_, primitive) in derived {
            assert_eq!(
                primitive_of(AtomicType::BuiltIn(type_)),
                Some(AtomicType::BuiltIn(primitive)),
                "{type_:?}"
            );
        }
        for type_ in [
            BuiltInType::Notation,
            BuiltInType::AnyAtomicType,
            BuiltInType::AnySimpleType,
            BuiltInType::NmTokens,
            BuiltInType::IdRefs,
            BuiltInType::Entities,
        ] {
            assert_eq!(primitive_of(AtomicType::BuiltIn(type_)), None, "{type_:?}");
            assert_eq!(
                AtomicType::from_qname(&crate::node::QName::new(
                    crate::node::XS_NAMESPACE,
                    type_.name()
                )),
                None,
                "{type_:?}"
            );
        }
    }

    fn assert_maybe(source: AtomicType, target: AtomicType, name: &str) {
        let AtomicType::BuiltIn(built_in) = target else {
            return;
        };
        let good = GOOD
            .iter()
            .find(|(type_, _)| *type_ == built_in)
            .map(|x| x.1);
        let text = |text: &str| match source {
            AtomicType::UntypedAtomic => AtomicValue::Untyped(text.to_owned()),
            AtomicType::BuiltIn(_) => AtomicValue::from(text.to_owned()),
        };

        if matches!(
            source,
            AtomicType::UntypedAtomic | AtomicType::BuiltIn(BuiltInType::String)
        ) {
            let good = good.map(|good| text(good).cast(target).map(|x| x.atomic_type()));
            assert_eq!(good, Some(Ok(target)), "{name}");

            let bad = match built_in {
                BuiltInType::AnyUri => None,
                BuiltInType::QName => Some("p:x"),
                BuiltInType::Base64Binary => Some("!"),
                _ => Some("x"),
            };
            if let Some(bad) = bad {
                assert_eq!(code(text(bad).cast(target)), "FORG0001", "{name}");
            }
        } else {
            assert_eq!(
                sample(source).cast(target).map(|x| x.atomic_type()),
                Ok(target),
                "{name}"
            );

            let nan = match source {
                AtomicType::BuiltIn(BuiltInType::Float) => AtomicValue::from(f32::NAN),
                _ => AtomicValue::from(f64::NAN),
            };
            assert_eq!(code(nan.cast(target)), "FOCA0002", "{name}");
        }
    }

    fn sample(source: AtomicType) -> AtomicValue {
        let AtomicType::BuiltIn(built_in) = source else {
            return AtomicValue::Untyped("1".to_owned());
        };
        let text = GOOD
            .iter()
            .find(|(type_, _)| *type_ == built_in)
            .map_or("text", |x| x.1);
        let value = TypedValue::parse(built_in, text, |_| None);

        AtomicValue::Typed(value.expect("a valid sample"))
    }

    fn code(result: Result<AtomicValue, crate::value::EvalError>) -> &'static str {
        result.expect_err("the cast fails").code
    }
}
