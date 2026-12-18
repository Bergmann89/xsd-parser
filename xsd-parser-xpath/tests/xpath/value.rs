use std::error::Error;
use std::fmt::Debug;

use roxmltree::Document;
use xsd_parser_types::xml::BuiltInType;
use xsd_parser_xpath::{AtomicType, AtomicValue, EvalError, Item, RoxNode, Sequence, XNode};

use crate::utils::dec;

#[test]
fn casts_from_strings_trim_whitespace() {
    assert_eq!(
        untyped(" 12 ").cast(AtomicType::BuiltIn(BuiltInType::Integer)),
        Ok(AtomicValue::from(12))
    );
    assert_eq!(
        untyped("\n 12.50 \t").cast(AtomicType::BuiltIn(BuiltInType::Decimal)),
        Ok(dec!("12.50"))
    );
    assert_eq!(
        untyped(" 1 ").cast(AtomicType::BuiltIn(BuiltInType::Double)),
        Ok(AtomicValue::from(1.0))
    );
    assert_eq!(
        untyped("1.").cast(AtomicType::BuiltIn(BuiltInType::Decimal)),
        Ok(dec!("1"))
    );
    assert_eq!(
        untyped(".5").cast(AtomicType::BuiltIn(BuiltInType::Decimal)),
        Ok(dec!("0.5"))
    );
    assert_eq!(
        untyped("-INF").cast(AtomicType::BuiltIn(BuiltInType::Double)),
        Ok(AtomicValue::from(f64::NEG_INFINITY))
    );
    assert_eq!(
        untyped("+INF").cast(AtomicType::BuiltIn(BuiltInType::Double)),
        Ok(AtomicValue::from(f64::INFINITY))
    );
    assert_eq!(
        untyped("1").cast(AtomicType::BuiltIn(BuiltInType::Boolean)),
        Ok(AtomicValue::from(true))
    );
    assert_eq!(
        untyped("false").cast(AtomicType::BuiltIn(BuiltInType::Boolean)),
        Ok(AtomicValue::from(false))
    );
}

#[test]
fn invalid_lexical_forms_are_forg0001() {
    assert_eq!(
        code(string("abc").cast(AtomicType::BuiltIn(BuiltInType::Decimal))),
        "FORG0001"
    );
    assert_eq!(
        code(string("1e3").cast(AtomicType::BuiltIn(BuiltInType::Decimal))),
        "FORG0001"
    );
    assert_eq!(
        code(string("inf").cast(AtomicType::BuiltIn(BuiltInType::Double))),
        "FORG0001"
    );
    assert_eq!(
        code(string("1.5").cast(AtomicType::BuiltIn(BuiltInType::Integer))),
        "FORG0001"
    );
    assert_eq!(
        code(string("yes").cast(AtomicType::BuiltIn(BuiltInType::Boolean))),
        "FORG0001"
    );
    assert_eq!(
        code(string("").cast(AtomicType::BuiltIn(BuiltInType::Integer))),
        "FORG0001"
    );
}

#[test]
fn numeric_casts() {
    assert_eq!(
        AtomicValue::from(2.9).cast(AtomicType::BuiltIn(BuiltInType::Integer)),
        Ok(AtomicValue::from(2))
    );
    assert_eq!(
        AtomicValue::from(-2.9).cast(AtomicType::BuiltIn(BuiltInType::Integer)),
        Ok(AtomicValue::from(-2))
    );
    assert_eq!(
        code(AtomicValue::from(f64::NAN).cast(AtomicType::BuiltIn(BuiltInType::Integer))),
        "FOCA0002"
    );
    let huge = AtomicValue::from(1e300)
        .cast(AtomicType::BuiltIn(BuiltInType::Integer))
        .expect("every finite double is an integer")
        .to_string();
    assert_eq!(huge.len(), 301);
    assert!(
        huge.starts_with("10000000000000000525047602552044"),
        "{huge}"
    );
    assert_eq!(
        AtomicValue::from(0.1).cast(AtomicType::BuiltIn(BuiltInType::Decimal)),
        Ok(dec!("0.1"))
    );
    assert_eq!(
        code(AtomicValue::from(f64::INFINITY).cast(AtomicType::BuiltIn(BuiltInType::Decimal))),
        "FOCA0002"
    );
    assert_eq!(
        dec!("2.7").cast(AtomicType::BuiltIn(BuiltInType::Integer)),
        Ok(AtomicValue::from(2))
    );
    assert_eq!(
        AtomicValue::from(5).cast(AtomicType::BuiltIn(BuiltInType::Decimal)),
        Ok(dec!("5"))
    );
    assert_eq!(
        AtomicValue::from(true).cast(AtomicType::BuiltIn(BuiltInType::Integer)),
        Ok(AtomicValue::from(1))
    );
    assert_eq!(
        AtomicValue::from(f64::NAN).cast(AtomicType::BuiltIn(BuiltInType::Boolean)),
        Ok(AtomicValue::from(false))
    );
    assert_eq!(
        code(
            AtomicValue::from("79228162514264337593543950336".to_owned())
                .cast(AtomicType::BuiltIn(BuiltInType::Decimal))
        ),
        "FOAR0002"
    );
}

#[test]
fn a_number_beyond_the_digits_of_a_decimal_is_foca0001() {
    let decimal = AtomicType::BuiltIn(BuiltInType::Decimal);
    let integer = untyped("79228162514264337593543950336")
        .cast(AtomicType::BuiltIn(BuiltInType::Integer))
        .expect("an integer of 29 digits");

    assert_eq!(code(integer.cast(decimal)), "FOCA0001");
    assert_eq!(code(AtomicValue::from(1e30).cast(decimal)), "FOCA0001");
}

#[test]
fn casts_to_types_the_evaluator_does_not_know_fail() {
    for (target, expected) in [
        (BuiltInType::Notation, "XPST0080"),
        (BuiltInType::AnyAtomicType, "XPST0080"),
        (BuiltInType::NmTokens, "XPST0051"),
    ] {
        for value in [
            AtomicValue::from(1),
            string("1"),
            untyped("1"),
            AtomicValue::from(true),
        ] {
            assert_eq!(
                code(value.cast(AtomicType::BuiltIn(target))),
                expected,
                "{value:?} as {target:?}"
            );
        }
    }
}

#[test]
fn canonical_string_values() {
    assert_eq!(AtomicValue::from(1.0).to_string(), "1");
    assert_eq!(AtomicValue::from(0.5).to_string(), "0.5");
    assert_eq!(AtomicValue::from(1e7).to_string(), "1.0E7");
    assert_eq!(AtomicValue::from(1.5e-7).to_string(), "1.5E-7");
    assert_eq!(AtomicValue::from(-0.0).to_string(), "-0");
    assert_eq!(AtomicValue::from(f64::NAN).to_string(), "NaN");
    assert_eq!(AtomicValue::from(f64::INFINITY).to_string(), "INF");
    assert_eq!(dec!("1.50").to_string(), "1.5");
    assert_eq!(dec!("2.00").to_string(), "2");
    assert_eq!(dec!("-0.0").to_string(), "0");
    assert_eq!(AtomicValue::from(true).to_string(), "true");
    assert_eq!(
        AtomicValue::from(12.5).cast(AtomicType::BuiltIn(BuiltInType::String)),
        Ok(AtomicValue::from("12.5".to_owned()))
    );
}

#[test]
fn effective_boolean_value() {
    let a = Item::Atomic;
    assert_eq!(boolean_value(vec![]), Ok(false));
    assert_eq!(
        boolean_value(vec![a(AtomicValue::from(String::new()))]),
        Ok(false)
    );
    assert_eq!(
        boolean_value(vec![a(AtomicValue::Untyped("0".to_owned()))]),
        Ok(true)
    );
    assert_eq!(boolean_value(vec![a(AtomicValue::from(0))]), Ok(false));
    assert_eq!(
        boolean_value(vec![a(AtomicValue::from(f64::NAN))]),
        Ok(false)
    );
    assert_eq!(boolean_value(vec![a(dec!("0.0"))]), Ok(false));
    assert_eq!(
        code(boolean_value(vec![
            a(AtomicValue::from(1)),
            a(AtomicValue::from(2))
        ])),
        "FORG0006"
    );
}

#[test]
fn nodes_atomize_to_untyped_and_are_true() -> Result<(), Box<dyn Error>> {
    let doc = Document::parse("<a>12</a>")?;
    let a = RoxNode::root(&doc).children().next().ok_or("no element")?;
    let seq: Sequence<RoxNode<'_, '_>> = vec![Item::Node(a), Item::Node(a)].into();
    assert_eq!(seq.effective_boolean_value(), Ok(true));
    assert_eq!(
        seq.atomize(),
        [
            AtomicValue::Untyped("12".to_owned()),
            AtomicValue::Untyped("12".to_owned())
        ]
    );
    assert_eq!(seq.nodes().collect::<Vec<_>>(), [a, a]);

    Ok(())
}

fn code<TValue>(result: Result<TValue, EvalError>) -> &'static str
where
    TValue: Debug,
{
    result.unwrap_err().code
}

fn untyped(text: &str) -> AtomicValue {
    AtomicValue::Untyped(text.to_owned())
}

fn string(text: &str) -> AtomicValue {
    AtomicValue::from(text.to_owned())
}

fn boolean_value(items: Vec<Item<RoxNode<'_, '_>>>) -> Result<bool, EvalError> {
    Sequence::from(items).effective_boolean_value()
}
