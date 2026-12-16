use std::error::Error;
use std::fmt::Debug;

use roxmltree::Document;
use xsd_parser_xpath::{AtomicType, AtomicValue, EvalError, Item, RoxNode, Sequence, XNode};

use crate::utils::dec;

#[test]
fn casts_from_strings_trim_whitespace() {
    assert_eq!(
        untyped(" 12 ").cast(AtomicType::Integer),
        Ok(AtomicValue::Integer(12))
    );
    assert_eq!(
        untyped("\n 12.50 \t").cast(AtomicType::Decimal),
        Ok(dec!("12.50"))
    );
    assert_eq!(
        untyped(" 1 ").cast(AtomicType::Double),
        Ok(AtomicValue::Double(1.0))
    );
    assert_eq!(untyped("1.").cast(AtomicType::Decimal), Ok(dec!("1")));
    assert_eq!(untyped(".5").cast(AtomicType::Decimal), Ok(dec!("0.5")));
    assert_eq!(
        untyped("-INF").cast(AtomicType::Double),
        Ok(AtomicValue::Double(f64::NEG_INFINITY))
    );
    assert_eq!(
        untyped("1").cast(AtomicType::Boolean),
        Ok(AtomicValue::Boolean(true))
    );
    assert_eq!(
        untyped("false").cast(AtomicType::Boolean),
        Ok(AtomicValue::Boolean(false))
    );
}

#[test]
fn invalid_lexical_forms_are_forg0001() {
    assert_eq!(code(string("abc").cast(AtomicType::Decimal)), "FORG0001");
    assert_eq!(code(string("1e3").cast(AtomicType::Decimal)), "FORG0001");
    assert_eq!(code(string("inf").cast(AtomicType::Double)), "FORG0001");
    assert_eq!(code(string("+INF").cast(AtomicType::Double)), "FORG0001");
    assert_eq!(code(string("1.5").cast(AtomicType::Integer)), "FORG0001");
    assert_eq!(code(string("yes").cast(AtomicType::Boolean)), "FORG0001");
    assert_eq!(code(string("").cast(AtomicType::Integer)), "FORG0001");
}

#[test]
fn numeric_casts() {
    assert_eq!(
        AtomicValue::Double(2.9).cast(AtomicType::Integer),
        Ok(AtomicValue::Integer(2))
    );
    assert_eq!(
        AtomicValue::Double(-2.9).cast(AtomicType::Integer),
        Ok(AtomicValue::Integer(-2))
    );
    assert_eq!(
        code(AtomicValue::Double(f64::NAN).cast(AtomicType::Integer)),
        "FOCA0002"
    );
    assert_eq!(
        code(AtomicValue::Double(1e300).cast(AtomicType::Integer)),
        "FOCA0003"
    );
    assert_eq!(
        AtomicValue::Double(0.1).cast(AtomicType::Decimal),
        Ok(dec!("0.1"))
    );
    assert_eq!(
        code(AtomicValue::Double(f64::INFINITY).cast(AtomicType::Decimal)),
        "FOCA0002"
    );
    assert_eq!(
        dec!("2.7").cast(AtomicType::Integer),
        Ok(AtomicValue::Integer(2))
    );
    assert_eq!(
        AtomicValue::Integer(5).cast(AtomicType::Decimal),
        Ok(dec!("5"))
    );
    assert_eq!(
        AtomicValue::Boolean(true).cast(AtomicType::Integer),
        Ok(AtomicValue::Integer(1))
    );
    assert_eq!(
        AtomicValue::Double(f64::NAN).cast(AtomicType::Boolean),
        Ok(AtomicValue::Boolean(false))
    );
    assert_eq!(
        code(AtomicValue::String("79228162514264337593543950336".into()).cast(AtomicType::Decimal)),
        "FOAR0002"
    );
}

#[test]
fn canonical_string_values() {
    assert_eq!(AtomicValue::Double(1.0).to_string(), "1");
    assert_eq!(AtomicValue::Double(0.5).to_string(), "0.5");
    assert_eq!(AtomicValue::Double(1e7).to_string(), "1.0E7");
    assert_eq!(AtomicValue::Double(1.5e-7).to_string(), "1.5E-7");
    assert_eq!(AtomicValue::Double(-0.0).to_string(), "-0");
    assert_eq!(AtomicValue::Double(f64::NAN).to_string(), "NaN");
    assert_eq!(AtomicValue::Double(f64::INFINITY).to_string(), "INF");
    assert_eq!(dec!("1.50").to_string(), "1.5");
    assert_eq!(dec!("2.00").to_string(), "2");
    assert_eq!(dec!("-0.0").to_string(), "0");
    assert_eq!(AtomicValue::Boolean(true).to_string(), "true");
    assert_eq!(
        AtomicValue::Double(12.5).cast(AtomicType::String),
        Ok(AtomicValue::String("12.5".into()))
    );
}

#[test]
fn effective_boolean_value() {
    let a = Item::Atomic;
    assert_eq!(boolean_value(vec![]), Ok(false));
    assert_eq!(
        boolean_value(vec![a(AtomicValue::String(String::new()))]),
        Ok(false)
    );
    assert_eq!(
        boolean_value(vec![a(AtomicValue::UntypedAtomic("0".into()))]),
        Ok(true)
    );
    assert_eq!(boolean_value(vec![a(AtomicValue::Integer(0))]), Ok(false));
    assert_eq!(
        boolean_value(vec![a(AtomicValue::Double(f64::NAN))]),
        Ok(false)
    );
    assert_eq!(boolean_value(vec![a(dec!("0.0"))]), Ok(false));
    assert_eq!(
        code(boolean_value(vec![
            a(AtomicValue::Integer(1)),
            a(AtomicValue::Integer(2))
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
            AtomicValue::UntypedAtomic("12".into()),
            AtomicValue::UntypedAtomic("12".into())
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
    AtomicValue::UntypedAtomic(text.to_owned())
}

fn string(text: &str) -> AtomicValue {
    AtomicValue::String(text.to_owned())
}

fn boolean_value(items: Vec<Item<RoxNode<'_, '_>>>) -> Result<bool, EvalError> {
    Sequence::from(items).effective_boolean_value()
}
