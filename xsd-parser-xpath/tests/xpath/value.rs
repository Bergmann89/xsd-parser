use std::fmt::Debug;
use std::str::FromStr;

use rust_decimal::Decimal;
use xsd_parser_xpath::{
    AtomicType as T, AtomicValue as V, DocumentBuilder, EvalError, Item, Sequence,
};

#[test]
fn casts_from_strings_trim_whitespace() {
    let s = |x: &str| V::UntypedAtomic(x.to_owned());
    assert_eq!(s(" 12 ").cast(T::Integer), Ok(V::Integer(12)));
    assert_eq!(s("\n 12.50 \t").cast(T::Decimal), Ok(dec("12.50")));
    assert_eq!(s(" 1 ").cast(T::Double), Ok(V::Double(1.0)));
    assert_eq!(s("1.").cast(T::Decimal), Ok(dec("1")));
    assert_eq!(s(".5").cast(T::Decimal), Ok(dec("0.5")));
    assert_eq!(s("-INF").cast(T::Double), Ok(V::Double(f64::NEG_INFINITY)));
    assert_eq!(s("1").cast(T::Boolean), Ok(V::Boolean(true)));
    assert_eq!(s("false").cast(T::Boolean), Ok(V::Boolean(false)));
}

#[test]
fn invalid_lexical_forms_are_forg0001() {
    let s = |x: &str| V::String(x.to_owned());
    assert_eq!(code(s("abc").cast(T::Decimal)), "FORG0001");
    assert_eq!(code(s("1e3").cast(T::Decimal)), "FORG0001");
    assert_eq!(code(s("inf").cast(T::Double)), "FORG0001");
    assert_eq!(code(s("+INF").cast(T::Double)), "FORG0001");
    assert_eq!(code(s("1.5").cast(T::Integer)), "FORG0001");
    assert_eq!(code(s("yes").cast(T::Boolean)), "FORG0001");
    assert_eq!(code(s("").cast(T::Integer)), "FORG0001");
}

#[test]
fn numeric_casts() {
    assert_eq!(V::Double(2.9).cast(T::Integer), Ok(V::Integer(2)));
    assert_eq!(V::Double(-2.9).cast(T::Integer), Ok(V::Integer(-2)));
    assert_eq!(code(V::Double(f64::NAN).cast(T::Integer)), "FOCA0002");
    assert_eq!(code(V::Double(1e300).cast(T::Integer)), "FOCA0003");
    assert_eq!(V::Double(0.1).cast(T::Decimal), Ok(dec("0.1")));
    assert_eq!(code(V::Double(f64::INFINITY).cast(T::Decimal)), "FOCA0002");
    assert_eq!(dec("2.7").cast(T::Integer), Ok(V::Integer(2)));
    assert_eq!(V::Integer(5).cast(T::Decimal), Ok(dec("5")));
    assert_eq!(V::Boolean(true).cast(T::Integer), Ok(V::Integer(1)));
    assert_eq!(V::Double(f64::NAN).cast(T::Boolean), Ok(V::Boolean(false)));
    assert_eq!(
        code(V::String("79228162514264337593543950336".into()).cast(T::Decimal)),
        "FOAR0002"
    );
}

#[test]
fn canonical_string_values() {
    assert_eq!(V::Double(1.0).to_string(), "1");
    assert_eq!(V::Double(0.5).to_string(), "0.5");
    assert_eq!(V::Double(1e7).to_string(), "1.0E7");
    assert_eq!(V::Double(1.5e-7).to_string(), "1.5E-7");
    assert_eq!(V::Double(-0.0).to_string(), "-0");
    assert_eq!(V::Double(f64::NAN).to_string(), "NaN");
    assert_eq!(V::Double(f64::INFINITY).to_string(), "INF");
    assert_eq!(dec("1.50").to_string(), "1.5");
    assert_eq!(dec("2.00").to_string(), "2");
    assert_eq!(dec("-0.0").to_string(), "0");
    assert_eq!(V::Boolean(true).to_string(), "true");
    assert_eq!(
        V::Double(12.5).cast(T::String),
        Ok(V::String("12.5".into()))
    );
}

#[test]
fn effective_boolean_value() {
    let ebv = |items: Vec<Item<'_>>| Sequence::from(items).effective_boolean_value();
    let a = Item::Atomic;
    assert_eq!(ebv(vec![]), Ok(false));
    assert_eq!(ebv(vec![a(V::String(String::new()))]), Ok(false));
    assert_eq!(ebv(vec![a(V::UntypedAtomic("0".into()))]), Ok(true));
    assert_eq!(ebv(vec![a(V::Integer(0))]), Ok(false));
    assert_eq!(ebv(vec![a(V::Double(f64::NAN))]), Ok(false));
    assert_eq!(ebv(vec![a(dec("0.0"))]), Ok(false));
    assert_eq!(
        code(ebv(vec![a(V::Integer(1)), a(V::Integer(2))])),
        "FORG0006"
    );
}

#[test]
fn nodes_atomize_to_untyped_and_are_true() {
    let mut builder = DocumentBuilder::new();
    builder.start_element("a", &[]).unwrap();
    builder.text("12").unwrap();
    builder.end_element().unwrap();
    let doc = builder.finish().unwrap();
    let a = doc.root_node().children().next().unwrap();
    let seq: Sequence<'_> = vec![Item::Node(a), Item::Node(a)].into();
    assert_eq!(seq.effective_boolean_value(), Ok(true));
    assert_eq!(
        seq.atomize(),
        [V::UntypedAtomic("12".into()), V::UntypedAtomic("12".into())]
    );
    assert_eq!(seq.nodes().collect::<Vec<_>>(), [a, a]);
}

fn dec(s: &str) -> V {
    V::Decimal(Decimal::from_str(s).unwrap())
}

fn code<X: Debug>(result: Result<X, EvalError>) -> &'static str {
    result.unwrap_err().code
}
