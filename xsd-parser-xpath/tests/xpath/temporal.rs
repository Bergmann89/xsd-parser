//! Dates, times and durations: the types, the casts, the comparisons and the lookups by them,
//! each on the tree and while streaming with and without accumulators, with the implicit time
//! zone -05:00.

use roxmltree::Document;
use xsd_parser_types::xml::{DateTime, DateTimeKind, OperationError};
use xsd_parser_xpath::{CompileError, DynamicContext, Expr, Program, RoxNode, StaticContext};

use crate::utils::{everywhere, unset_clock, Runs};

const XML: &str = r#"<r><a d="2024-03-01" n="1">x</a><a d="2024-03-05" n="2">y</a><a d="2024-02-01+01:00" n="3">z</a><a d=" 2024-03-01 " n="4">x</a><t>10:00:00</t><t>09:30:00</t><p>P1D</p><p>PT36H</p><p>PT24H</p></r>"#;

/// The values of `$expr` as text, or its error code.
macro_rules! texts {
    ($expr:expr) => {
        everywhere!(XML, $expr)
            .map(|values| values.iter().map(ToString::to_string).collect::<Vec<_>>())
    };
}

/// The one value of `$expr` as text.
macro_rules! text {
    ($expr:expr) => {
        texts!($expr).map(|mut values| values.remove(0))
    };
}

/// A successful `texts!` of one value.
macro_rules! ok {
    ($text:expr) => {
        Result::<String, &'static str>::Ok($text.to_owned())
    };
}

#[test]
fn the_implicit_time_zone_is_utc_unless_configured() {
    let table = [
        ("implicit-timezone()", "PT0S"),
        ("xs:date('2024-03-01') = xs:date('2024-03-01Z')", "true"),
        (
            "xs:date('2024-03-01') > xs:date('2024-03-01+01:00')",
            "true",
        ),
        (
            "xs:date('2024-03-01') = xs:date('2024-03-01+01:00')",
            "false",
        ),
    ];

    for (expr, expected) in table {
        let runs = Runs::unconfigured(XML, expr);
        let texts = |values: &crate::utils::Values| {
            values
                .clone()
                .map(|x| x.iter().map(ToString::to_string).collect::<Vec<_>>())
        };

        assert_eq!(texts(&runs.tree), Ok(vec![expected.to_owned()]), "{expr}");
        assert_eq!(texts(&runs.stream), texts(&runs.tree), "{expr}: streaming");
        assert_eq!(
            texts(&runs.accumulated),
            texts(&runs.tree),
            "{expr}: accumulators"
        );
    }
}

#[test]
fn every_type_has_a_constructor() {
    for (expr, expected) in [
        (
            "xs:dateTime('2024-03-01T10:00:00+02:00')",
            "2024-03-01T10:00:00+02:00",
        ),
        (
            "xs:dateTime(' 2024-03-01T10:00:00.50Z ')",
            "2024-03-01T10:00:00.5Z",
        ),
        ("xs:dateTime('1999-12-31T24:00:00')", "2000-01-01T00:00:00"),
        ("xs:date('2024-03-01Z')", "2024-03-01Z"),
        ("xs:date('-0001-12-31')", "-0001-12-31"),
        ("xs:time('10:00:00.50')", "10:00:00.5"),
        ("xs:time('24:00:00')", "00:00:00"),
        ("xs:gYearMonth('2024-03')", "2024-03"),
        ("xs:gYear('2024-05:00')", "2024-05:00"),
        ("xs:gMonthDay('--03-01')", "--03-01"),
        ("xs:gMonth('--03Z')", "--03Z"),
        ("xs:gDay('---01')", "---01"),
        ("xs:duration('P1Y2M3DT4H5M6S')", "P1Y2M3DT4H5M6S"),
        ("xs:duration('P14M')", "P1Y2M"),
        ("xs:duration('-PT90M')", "-PT1H30M"),
        ("xs:yearMonthDuration('P14M')", "P1Y2M"),
        ("xs:yearMonthDuration('-P0M')", "P0M"),
        ("xs:dayTimeDuration('PT90M')", "PT1H30M"),
        ("xs:dayTimeDuration('PT0S')", "PT0S"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    assert_eq!(texts!("xs:date(())"), Ok(vec![]));
    assert_eq!(texts!("xs:duration(())"), Ok(vec![]));
}

#[test]
fn constructors_and_casts_reject_what_is_no_value() {
    for (expr, code) in [
        ("xs:date('2024-02-30')", "FORG0001"),
        ("xs:date('2024-13-01')", "FORG0001"),
        ("xs:date('24-03-01')", "FORG0001"),
        ("xs:dateTime('2024-03-01 10:00:00')", "FORG0001"),
        ("xs:time('10:00')", "FORG0001"),
        ("xs:time('10:00:00+14:30')", "FORG0001"),
        ("xs:gDay('---32')", "FORG0001"),
        ("xs:duration('P')", "FORG0001"),
        ("xs:duration('PT')", "FORG0001"),
        ("xs:yearMonthDuration('P1D')", "FORG0001"),
        ("xs:dayTimeDuration('P1Y')", "FORG0001"),
        ("'x' cast as xs:date", "FORG0001"),
        ("/r/a[1] cast as xs:duration", "FORG0001"),
        ("xs:date('10000-01-01')", "FODT0001"),
        ("xs:dateTime('-10000-01-01T00:00:00')", "FODT0001"),
        ("xs:gYear('10000')", "FODT0001"),
        ("xs:dateTime('9999-12-31T24:00:00')", "FODT0001"),
        ("xs:yearMonthDuration('P9223372036854775808M')", "FODT0002"),
        ("xs:duration('PT9223372036854775808S')", "FODT0002"),
        ("xs:time('00:00:00.1234567891')", "FOCA0006"),
        ("xs:duration('PT0.1234567891S')", "FOCA0006"),
        ("xs:dateTime('2024-03-01T00:00:00.1234567891')", "FOCA0006"),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }
}

#[test]
fn castable_follows_the_cast() {
    for (expr, expected) in [
        ("'2024-02-29' castable as xs:date", "true"),
        ("'2024-02-30' castable as xs:date", "false"),
        ("'10000-01-01' castable as xs:date", "false"),
        (
            "'P9223372036854775808M' castable as xs:yearMonthDuration",
            "false",
        ),
        ("'00:00:00.1234567891' castable as xs:time", "false"),
        ("'P1Y' castable as xs:duration", "true"),
        ("xs:date('2024-03-01') castable as xs:dateTime", "true"),
        ("xs:date('2024-03-01') castable as xs:time", "false"),
        ("1 castable as xs:date", "false"),
        ("() castable as xs:date?", "true"),
        ("() castable as xs:date", "false"),
        (
            "(xs:date('2024-03-01'), xs:date('2024-03-02')) castable as xs:date",
            "false",
        ),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn dates_and_times_cast_into_each_other() {
    let date_time = "xs:dateTime('2024-03-01T10:00:00.5+02:00')";
    let date = "xs:date('2024-03-01Z')";

    for (from, to, expected) in [
        (date_time, "xs:date", "2024-03-01+02:00"),
        (date_time, "xs:time", "10:00:00.5+02:00"),
        (date_time, "xs:gYearMonth", "2024-03+02:00"),
        (date_time, "xs:gYear", "2024+02:00"),
        (date_time, "xs:gMonthDay", "--03-01+02:00"),
        (date_time, "xs:gMonth", "--03+02:00"),
        (date_time, "xs:gDay", "---01+02:00"),
        (date_time, "xs:dateTime", "2024-03-01T10:00:00.5+02:00"),
        (date, "xs:dateTime", "2024-03-01T00:00:00Z"),
        (date, "xs:gYearMonth", "2024-03Z"),
        (date, "xs:gYear", "2024Z"),
        (date, "xs:gMonthDay", "--03-01Z"),
        (date, "xs:gMonth", "--03Z"),
        (date, "xs:gDay", "---01Z"),
        ("xs:date('-0044-03-15')", "xs:gYear", "-0044"),
        ("xs:time('10:00:00')", "xs:time", "10:00:00"),
        ("xs:gYear('2024')", "xs:gYear", "2024"),
    ] {
        let expr = format!("{from} cast as {to}");

        assert_eq!(text!(&expr), ok!(expected), "{expr}");
    }

    for (from, to) in [
        ("xs:date('2024-03-01')", "xs:time"),
        ("xs:time('10:00:00')", "xs:dateTime"),
        ("xs:time('10:00:00')", "xs:date"),
        ("xs:gYear('2024')", "xs:date"),
        ("xs:gYearMonth('2024-03')", "xs:gYear"),
        ("xs:gDay('---01')", "xs:gMonth"),
        ("xs:date('2024-03-01')", "xs:integer"),
        ("xs:date('2024-03-01')", "xs:decimal"),
        ("xs:date('2024-03-01')", "xs:double"),
        ("xs:date('2024-03-01')", "xs:boolean"),
        ("xs:date('2024-03-01')", "xs:duration"),
        ("1", "xs:date"),
        ("1.5", "xs:time"),
        ("1e0", "xs:gYear"),
        ("true()", "xs:dateTime"),
        ("xs:duration('P1D')", "xs:date"),
        ("xs:dayTimeDuration('P1D')", "xs:integer"),
    ] {
        let expr = format!("{from} cast as {to}");

        assert_eq!(texts!(&expr), Err("XPTY0004"), "{expr}");
    }
}

#[test]
fn values_cast_to_strings_and_untyped() {
    for (expr, expected) in [
        (
            "xs:date('2024-03-01+02:00') cast as xs:string",
            "2024-03-01+02:00",
        ),
        (
            "xs:dateTime('2024-03-01T10:00:00+00:00') cast as xs:string",
            "2024-03-01T10:00:00Z",
        ),
        ("xs:duration('PT1H') cast as xs:untypedAtomic", "PT1H"),
        ("string(xs:time('10:00:00Z'))", "10:00:00Z"),
        (
            "concat(xs:gYear('2024'), '-', xs:yearMonthDuration('P1Y'))",
            "2024-P1Y",
        ),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn durations_cast_into_each_other() {
    for (expr, expected) in [
        (
            "xs:duration('-P1Y2M3DT4H') cast as xs:yearMonthDuration",
            "-P1Y2M",
        ),
        (
            "xs:duration('-P1Y2M3DT4H') cast as xs:dayTimeDuration",
            "-P3DT4H",
        ),
        (
            "xs:duration('P1Y2M3DT4H') cast as xs:duration",
            "P1Y2M3DT4H",
        ),
        ("xs:yearMonthDuration('P1Y2M') cast as xs:duration", "P1Y2M"),
        ("xs:dayTimeDuration('P3DT4H') cast as xs:duration", "P3DT4H"),
        (
            "xs:dayTimeDuration('P3DT4H') cast as xs:yearMonthDuration",
            "P0M",
        ),
        (
            "xs:yearMonthDuration('P1Y') cast as xs:dayTimeDuration",
            "PT0S",
        ),
        (
            "xs:duration('PT0.000000001S') cast as xs:dayTimeDuration",
            "PT0.000000001S",
        ),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn instance_of_follows_the_type_tree() {
    for (expr, expected) in [
        ("xs:date('2024-03-01') instance of xs:date", "true"),
        ("xs:date('2024-03-01') instance of xs:dateTime", "false"),
        (
            "xs:dateTime('2024-03-01T00:00:00') instance of xs:date",
            "false",
        ),
        ("xs:gYear('2024') instance of xs:gYearMonth", "false"),
        ("xs:time('10:00:00') instance of xs:anyAtomicType", "true"),
        (
            "xs:yearMonthDuration('P1Y') instance of xs:duration",
            "true",
        ),
        ("xs:dayTimeDuration('P1D') instance of xs:duration", "true"),
        ("xs:duration('P1D') instance of xs:dayTimeDuration", "false"),
        (
            "xs:yearMonthDuration('P1Y') instance of xs:dayTimeDuration",
            "false",
        ),
        (
            "(xs:date('2024-03-01'), xs:date('2024-03-02')) instance of xs:date+",
            "true",
        ),
        ("() instance of xs:date?", "true"),
        ("/r/a[1]/@d instance of xs:date", "false"),
        ("/r/a[1]/@d instance of xs:untypedAtomic", "false"),
        ("data(/r/a[1]/@d) instance of xs:untypedAtomic", "true"),
        ("xs:date('2024-03-01') instance of xs:string", "false"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn dates_and_times_compare_with_the_implicit_time_zone() {
    for (expr, expected) in [
        (
            "xs:dateTime('2002-04-02T12:00:00-01:00') eq xs:dateTime('2002-04-02T17:00:00+04:00')",
            "true",
        ),
        (
            "xs:dateTime('2002-04-02T12:00:00') eq xs:dateTime('2002-04-02T23:00:00+06:00')",
            "true",
        ),
        (
            "xs:dateTime('2002-04-02T12:00:00') eq xs:dateTime('2002-04-02T17:00:00')",
            "false",
        ),
        (
            "xs:dateTime('2002-04-02T12:00:00') eq xs:dateTime('2002-04-02T12:00:00')",
            "true",
        ),
        (
            "xs:dateTime('2002-04-02T23:00:00-04:00') eq xs:dateTime('2002-04-03T02:00:00-01:00')",
            "true",
        ),
        (
            "xs:dateTime('1999-12-31T24:00:00') eq xs:dateTime('2000-01-01T00:00:00')",
            "true",
        ),
        (
            "xs:dateTime('2005-04-04T24:00:00') eq xs:dateTime('2005-04-04T00:00:00')",
            "false",
        ),
        (
            "xs:dateTime('2002-04-02T12:00:00') lt xs:dateTime('2002-04-02T12:00:01')",
            "true",
        ),
        (
            "xs:dateTime('2002-04-02T12:00:00Z') ge xs:dateTime('2002-04-02T07:00:00')",
            "true",
        ),
        (
            "xs:date('2004-12-25Z') eq xs:date('2004-12-25+07:00')",
            "false",
        ),
        (
            "xs:date('2004-12-25-12:00') eq xs:date('2004-12-26+12:00')",
            "true",
        ),
        (
            "xs:date('2004-12-25Z') lt xs:date('2004-12-25-05:00')",
            "true",
        ),
        (
            "xs:date('2004-12-25-12:00') lt xs:date('2004-12-26+12:00')",
            "false",
        ),
        (
            "xs:date('2004-12-25Z') gt xs:date('2004-12-25+07:00')",
            "true",
        ),
        (
            "xs:date('2004-12-25-12:00') gt xs:date('2004-12-26+12:00')",
            "false",
        ),
        (
            "xs:date('2004-12-25') eq xs:date('2004-12-25-05:00')",
            "true",
        ),
        ("xs:date('2004-12-25') ne xs:date('2004-12-26')", "true"),
        (
            "xs:time('08:00:00+09:00') eq xs:time('17:00:00-06:00')",
            "false",
        ),
        (
            "xs:time('21:30:00+10:30') eq xs:time('06:00:00-05:00')",
            "true",
        ),
        (
            "xs:time('24:00:00+01:00') eq xs:time('00:00:00+01:00')",
            "true",
        ),
        ("xs:time('12:00:00') lt xs:time('23:00:00+06:00')", "false"),
        ("xs:time('11:00:00') lt xs:time('17:00:00Z')", "true"),
        ("xs:time('23:59:59') lt xs:time('24:00:00')", "false"),
        (
            "xs:time('08:00:00+09:00') gt xs:time('17:00:00-06:00')",
            "false",
        ),
        ("xs:time('10:00:00') le xs:time('10:00:00')", "true"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn the_g_types_and_durations_have_eq_and_ne_only() {
    for (expr, expected) in [
        (
            "xs:gYearMonth('1976-02') eq xs:gYearMonth('1976-03Z')",
            "false",
        ),
        (
            "xs:gYearMonth('1976-03') eq xs:gYearMonth('1976-03Z')",
            "false",
        ),
        (
            "xs:gYearMonth('1976-03') eq xs:gYearMonth('1976-03-05:00')",
            "true",
        ),
        ("xs:gYear('1976') ne xs:gYear('1977')", "true"),
        (
            "xs:gMonthDay('--12-25') eq xs:gMonthDay('--12-25-05:00')",
            "true",
        ),
        ("xs:gMonth('--12') ne xs:gMonth('--12Z')", "true"),
        ("xs:gDay('---25') eq xs:gDay('---25')", "true"),
        ("xs:duration('P1Y') eq xs:duration('P12M')", "true"),
        ("xs:duration('PT24H') eq xs:duration('P1D')", "true"),
        ("xs:duration('P1Y') eq xs:duration('P365D')", "false"),
        (
            "xs:yearMonthDuration('P0Y') eq xs:dayTimeDuration('P0D')",
            "true",
        ),
        (
            "xs:yearMonthDuration('P1Y') eq xs:dayTimeDuration('P365D')",
            "false",
        ),
        (
            "xs:yearMonthDuration('P2Y') eq xs:yearMonthDuration('P24M')",
            "true",
        ),
        (
            "xs:dayTimeDuration('P10D') eq xs:dayTimeDuration('PT240H')",
            "true",
        ),
        (
            "xs:duration('P2Y0M0DT0H0M0S') eq xs:yearMonthDuration('P24M')",
            "true",
        ),
        (
            "xs:duration('P0Y0M10D') eq xs:dayTimeDuration('PT240H')",
            "true",
        ),
        ("xs:duration('P1M') ne xs:duration('P30D')", "true"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    for expr in [
        "xs:gYear('1976') lt xs:gYear('1977')",
        "xs:gMonthDay('--12-25') ge xs:gMonthDay('--12-25')",
        "xs:duration('P1Y') lt xs:duration('P2Y')",
        "xs:duration('P1Y') gt xs:yearMonthDuration('P1M')",
        "xs:yearMonthDuration('P1Y') lt xs:dayTimeDuration('P1D')",
    ] {
        assert_eq!(texts!(expr), Err("XPTY0004"), "{expr}");
    }
}

#[test]
fn the_two_ordered_durations_have_every_comparison() {
    for (expr, expected) in [
        (
            "xs:yearMonthDuration('P1Y') lt xs:yearMonthDuration('P13M')",
            "true",
        ),
        (
            "xs:yearMonthDuration('P1Y') ge xs:yearMonthDuration('P12M')",
            "true",
        ),
        (
            "xs:yearMonthDuration('-P1M') lt xs:yearMonthDuration('P0M')",
            "true",
        ),
        (
            "xs:dayTimeDuration('PT1H') lt xs:dayTimeDuration('PT61M')",
            "true",
        ),
        (
            "xs:dayTimeDuration('P1D') gt xs:dayTimeDuration('PT23H')",
            "true",
        ),
        (
            "xs:dayTimeDuration('P1D') le xs:dayTimeDuration('PT24H')",
            "true",
        ),
        (
            "xs:dayTimeDuration('-PT1S') gt xs:dayTimeDuration('PT0S')",
            "false",
        ),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn values_of_different_types_do_not_compare() {
    for expr in [
        "xs:date('2024-03-01') eq xs:dateTime('2024-03-01T00:00:00')",
        "xs:date('2024-03-01') = xs:gYear('2024')",
        "xs:time('10:00:00') lt xs:dateTime('2024-03-01T00:00:00')",
        "xs:date('2024-03-01') = 1",
        "xs:date('2024-03-01') = 'x'",
        "xs:duration('P1D') eq 1",
        "xs:duration('P1D') = xs:date('2024-03-01')",
        "xs:dayTimeDuration('P1D') lt 1",
    ] {
        assert_eq!(texts!(expr), Err("XPTY0004"), "{expr}");
    }
}

#[test]
fn nodes_compare_with_dates_as_that_type() {
    for (expr, expected) in [
        ("/r/a[1]/@d = xs:date('2024-03-01')", "true"),
        ("xs:date('2024-03-01') = /r/a/@d", "true"),
        ("/r/a[4]/@d = xs:date('2024-03-01')", "true"),
        ("/r/a[2]/@d = xs:date('2024-03-01')", "false"),
        ("/r/a[2]/@d > xs:date('2024-03-01')", "true"),
        ("/r/a[3]/@d = xs:date('2024-02-01+01:00')", "true"),
        ("count(/r/a[@d = xs:date('2024-03-01')])", "2"),
        ("/r/t[1] = xs:time('15:00:00Z')", "true"),
        ("/r/t[1] > /r/t[2]", "true"),
        ("/r/t[2] > xs:time('10:00:00')", "false"),
        ("/r/p[1] = xs:dayTimeDuration('PT24H')", "true"),
        ("/r/p[2] > xs:dayTimeDuration('P1D')", "true"),
        ("/r/p = xs:dayTimeDuration('PT36H')", "true"),
        ("/r/a[1]/@d eq /r/a[1]/@d", "true"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    for (expr, code) in [
        ("/r/a[1] = xs:date('2024-03-01')", "FORG0001"),
        ("/r/a[1]/@n = xs:date('2024-03-01')", "FORG0001"),
        ("/r/a[1]/@d eq xs:date('2024-03-01')", "XPTY0004"),
        ("/r/p = xs:yearMonthDuration('P1Y')", "FORG0001"),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }
}

#[test]
fn dates_and_times_calculate_with_durations() {
    for (expr, expected) in [
        (
            "xs:dateTime('2000-10-30T06:12:00') - xs:dateTime('1999-11-28T09:00:00Z')",
            "P337DT2H12M",
        ),
        ("xs:date('2000-10-30') - xs:date('1999-11-28')", "P337D"),
        (
            "xs:date('2000-10-30+05:00') - xs:date('1999-11-28Z')",
            "P336DT19H",
        ),
        (
            "xs:date('2000-10-15-05:00') - xs:date('2000-10-10+02:00')",
            "P5DT7H",
        ),
        ("xs:time('11:12:00Z') - xs:time('04:00:00')", "PT2H12M"),
        (
            "xs:time('11:00:00-05:00') - xs:time('21:30:00+05:30')",
            "PT0S",
        ),
        (
            "xs:time('17:00:00-06:00') - xs:time('08:00:00+09:00')",
            "P1D",
        ),
        ("xs:time('24:00:00') - xs:time('23:59:59')", "-PT23H59M59S"),
        (
            "xs:dateTime('2000-10-30T11:12:00') + xs:yearMonthDuration('P1Y2M')",
            "2001-12-30T11:12:00",
        ),
        (
            "xs:dateTime('2000-10-30T11:12:00') + xs:dayTimeDuration('P3DT1H15M')",
            "2000-11-02T12:27:00",
        ),
        (
            "xs:dateTime('2000-10-30T11:12:00') - xs:yearMonthDuration('P1Y2M')",
            "1999-08-30T11:12:00",
        ),
        (
            "xs:dateTime('2000-10-30T11:12:00') - xs:dayTimeDuration('P3DT1H15M')",
            "2000-10-27T09:57:00",
        ),
        (
            "xs:yearMonthDuration('P1Y2M') + xs:dateTime('2000-10-30T11:12:00Z')",
            "2001-12-30T11:12:00Z",
        ),
        (
            "xs:date('2000-10-30') + xs:yearMonthDuration('P1Y2M')",
            "2001-12-30",
        ),
        (
            "xs:date('2004-10-30Z') + xs:dayTimeDuration('P2DT2H30M0S')",
            "2004-11-01Z",
        ),
        (
            "xs:date('2000-10-30') - xs:yearMonthDuration('P1Y2M')",
            "1999-08-30",
        ),
        (
            "xs:date('2000-02-29Z') - xs:yearMonthDuration('P1Y')",
            "1999-02-28Z",
        ),
        (
            "xs:date('2000-10-31-05:00') - xs:yearMonthDuration('P1Y1M')",
            "1999-09-30-05:00",
        ),
        (
            "xs:date('2000-10-30') - xs:dayTimeDuration('P3DT1H15M')",
            "2000-10-26",
        ),
        (
            "xs:time('11:12:00') + xs:dayTimeDuration('P3DT1H15M')",
            "12:27:00",
        ),
        (
            "xs:time('23:12:00+03:00') + xs:dayTimeDuration('P1DT3H15M')",
            "02:27:00+03:00",
        ),
        (
            "xs:time('11:12:00') - xs:dayTimeDuration('P3DT1H15M')",
            "09:57:00",
        ),
        (
            "xs:time('08:20:00-05:00') - xs:dayTimeDuration('P23DT10H10M')",
            "22:10:00-05:00",
        ),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn durations_calculate_with_durations_and_numbers() {
    for (expr, expected) in [
        (
            "xs:yearMonthDuration('P2Y11M') + xs:yearMonthDuration('P3Y3M')",
            "P6Y2M",
        ),
        (
            "xs:yearMonthDuration('P2Y11M') - xs:yearMonthDuration('P3Y3M')",
            "-P4M",
        ),
        ("xs:yearMonthDuration('P2Y11M') * 2.3", "P6Y9M"),
        ("2.3 * xs:yearMonthDuration('P2Y11M')", "P6Y9M"),
        ("xs:yearMonthDuration('P2Y11M') div 1.5", "P1Y11M"),
        (
            "xs:yearMonthDuration('P3Y4M') div xs:yearMonthDuration('-P1Y4M')",
            "-2.5",
        ),
        (
            "xs:dayTimeDuration('P2DT12H5M') + xs:dayTimeDuration('P5DT12H')",
            "P8DT5M",
        ),
        (
            "xs:dayTimeDuration('P2DT12H') - xs:dayTimeDuration('P1DT10H30M')",
            "P1DT1H30M",
        ),
        ("xs:dayTimeDuration('PT2H10M') * 2.1", "PT4H33M"),
        ("xs:dayTimeDuration('P1DT2H30M10.5S') div 1.5", "PT17H40M7S"),
        ("xs:dayTimeDuration('P1D') * 0", "PT0S"),
        ("xs:dayTimeDuration('P1D') div xs:double('INF')", "PT0S"),
        (
            "xs:dayTimeDuration('P2DT53M11S') div xs:dayTimeDuration('P1DT10H') > 1.4378349",
            "true",
        ),
        (
            "xs:dayTimeDuration('P2DT53M11S') div xs:dayTimeDuration('P1DT10H') < 1.437835",
            "true",
        ),
        ("/r/p[1]/xs:dayTimeDuration(.) * /r/a[2]/@n", "P2D"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn calculations_without_an_operator_are_type_errors() {
    for expr in [
        "xs:date('2024-03-01') + xs:date('2024-03-01')",
        "xs:date('2024-03-01') - xs:dateTime('2024-03-01T00:00:00')",
        "xs:dateTime('2024-03-01T00:00:00') * 2",
        "xs:date('2024-03-01') + 1",
        "xs:time('10:00:00') + xs:yearMonthDuration('P1M')",
        "xs:gYear('2024') + xs:dayTimeDuration('P1D')",
        "xs:gYear('2024') - xs:gYear('2023')",
        "xs:date('2024-03-01') + xs:duration('P1D')",
        "xs:duration('P1D') + xs:duration('P1D')",
        "xs:yearMonthDuration('P1Y') + xs:dayTimeDuration('P1D')",
        "xs:dayTimeDuration('P1D') * xs:dayTimeDuration('P1D')",
        "xs:dayTimeDuration('P1D') idiv 2",
        "xs:dayTimeDuration('P1D') mod 2",
        "xs:dayTimeDuration('P1D') mod xs:dayTimeDuration('P1D')",
        "xs:dayTimeDuration('P1D') - xs:date('2024-03-01')",
        "1 - xs:dayTimeDuration('P1D')",
        "2 div xs:dayTimeDuration('P1D')",
        "xs:dayTimeDuration('P1D') * 'x'",
        "xs:dayTimeDuration('P1D') * true()",
        "-xs:dayTimeDuration('P1D')",
        "+xs:dayTimeDuration('P1D')",
        "xs:duration('P1D') * 2",
    ] {
        assert_eq!(texts!(expr), Err("XPTY0004"), "{expr}");
    }
}

#[test]
fn calculations_that_leave_the_range_have_error_codes() {
    for (expr, code) in [
        ("xs:date('9999-12-31') + xs:dayTimeDuration('P1D')", "FODT0001"),
        (
            "xs:dateTime('9999-12-31T23:59:59Z') + xs:yearMonthDuration('P1Y')",
            "FODT0001",
        ),
        ("xs:date('-9999-01-01') - xs:yearMonthDuration('P1Y')", "FODT0001"),
        ("xs:dayTimeDuration('P1D') * 1e30", "FODT0002"),
        ("xs:yearMonthDuration('P1Y') * xs:double('INF')", "FODT0002"),
        ("xs:dayTimeDuration('P1D') div 0", "FODT0002"),
        ("xs:yearMonthDuration('P1Y') div 0.0e0", "FODT0002"),
        ("xs:dayTimeDuration('P1D') * xs:double('NaN')", "FOCA0005"),
        ("xs:yearMonthDuration('P1Y') div xs:double('NaN')", "FOCA0005"),
        (
            "xs:dayTimeDuration('P1D') div xs:dayTimeDuration('PT0S')",
            "FOAR0001",
        ),
        (
            "xs:yearMonthDuration('P1Y') div xs:yearMonthDuration('P0M')",
            "FOAR0001",
        ),
        (
            "xs:dayTimeDuration('P100000000000000000D') + xs:dayTimeDuration('P100000000000000000D')",
            "FODT0002",
        ),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }
}

#[test]
fn sum_and_avg_calculate_with_durations() {
    for (expr, expected) in [
        ("sum(/r/p/xs:dayTimeDuration(.))", "P3DT12H"),
        ("avg(/r/p/xs:dayTimeDuration(.))", "P1DT4H"),
        ("sum(xs:yearMonthDuration('P1Y'))", "P1Y"),
        (
            "avg((xs:yearMonthDuration('P20Y'), xs:yearMonthDuration('P10M')))",
            "P10Y5M",
        ),
        (
            "sum((xs:dayTimeDuration('P1D'), xs:dayTimeDuration('-PT1H')))",
            "PT23H",
        ),
        ("min(/r/p/xs:dayTimeDuration(.))", "P1D"),
        ("max(/r/p/xs:dayTimeDuration(.))", "P1DT12H"),
        (
            "max((xs:yearMonthDuration('P1Y'), xs:yearMonthDuration('P13M')))",
            "P1Y1M",
        ),
        (
            "min((xs:yearMonthDuration('P1Y'), xs:yearMonthDuration('-P1M')))",
            "-P1M",
        ),
        ("sum(())", "0"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    assert_eq!(texts!("avg(())"), Ok(vec![]));
    for expr in [
        "sum((xs:yearMonthDuration('P1Y'), xs:dayTimeDuration('P1D')))",
        "sum((xs:dayTimeDuration('P1D'), 1))",
        "sum((1, xs:dayTimeDuration('P1D')))",
        "avg((xs:yearMonthDuration('P20Y'), 3, 4, 5))",
        "sum(xs:duration('P1D'))",
        "avg(xs:duration('P1D'))",
        "sum(xs:date('2024-03-01'))",
        "min((xs:yearMonthDuration('P1Y'), xs:dayTimeDuration('P1D')))",
        "max((xs:dayTimeDuration('P1D'), 1))",
        "max((xs:duration('P1D'), xs:duration('P2D')))",
    ] {
        assert_eq!(texts!(expr), Err("FORG0006"), "{expr}");
    }
}

#[test]
fn durations_of_nodes_stream_through_the_aggregates() {
    for (expr, expected) in [
        ("sum(/r/p/xs:dayTimeDuration(.))", "P3DT12H"),
        ("avg(/r/p/xs:dayTimeDuration(.))", "P1DT4H"),
        ("min(/r/p/xs:dayTimeDuration(.))", "P1D"),
        ("max(/r/p/xs:dayTimeDuration(.))", "P1DT12H"),
    ] {
        let runs = Runs::of(XML, expr);

        assert_eq!(runs.accumulated, runs.tree, "{expr}");
        assert_eq!(runs.stream, runs.tree, "{expr}");
        assert_eq!(text!(expr), ok!(expected), "{expr}");
        assert!(runs.streamed, "{expr}");
    }

    let mixed = Runs::of(XML, "sum((/r/p[1]/xs:dayTimeDuration(.), 1))");
    assert_eq!(mixed.accumulated, mixed.tree);
    assert_eq!(mixed.tree, Err("FORG0006"));
}

#[test]
fn min_and_max_order_dates_and_times() {
    for (expr, expected) in [
        (
            "min((xs:date('2024-03-05'), xs:date('2024-03-01'), xs:date('2024-03-03')))",
            "2024-03-01",
        ),
        (
            "max((xs:date('2024-03-05'), xs:date('2024-03-01')))",
            "2024-03-05",
        ),
        (
            "min((xs:dateTime('2024-03-01T10:00:00Z'), xs:dateTime('2024-03-01T09:00:00-02:00')))",
            "2024-03-01T10:00:00Z",
        ),
        (
            "max((xs:time('10:00:00'), xs:time('09:00:00Z')))",
            "10:00:00",
        ),
        (
            "max((xs:date('2024-03-01'), xs:date('2024-03-01Z')))",
            "2024-03-01",
        ),
        ("min(/r/a/@d/xs:date(.))", "2024-02-01+01:00"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    assert_eq!(texts!("min(())"), Ok(vec![]));
    for expr in [
        "min((xs:date('2024-03-01'), xs:dateTime('2024-03-01T00:00:00')))",
        "max((xs:date('2024-03-01'), 1))",
        "min((xs:gYear('2024'), xs:gYear('2025')))",
        "min((xs:duration('P1Y'), xs:duration('P2Y')))",
    ] {
        assert_eq!(texts!(expr), Err("FORG0006"), "{expr}");
    }
}

#[test]
fn aggregates_over_dates_stream() {
    let runs = Runs::of(XML, "max(/r/a/@d/xs:date(.))");
    assert!(runs.streamed);
    assert_eq!(runs.accumulated, runs.tree);
    assert_eq!(
        runs.tree.map(|values| values[0].to_string()),
        ok!("2024-03-05")
    );

    let runs = Runs::of(XML, "count(distinct-values(/r/a/@d/xs:date(.)))");
    assert!(runs.streamed);
    assert_eq!(runs.accumulated, runs.tree);
}

#[test]
fn distinct_values_keep_one_of_each_date() {
    for (expr, expected) in [
        ("count(distinct-values((xs:date('2024-03-01'), xs:date('2024-03-01'), xs:date('2024-03-02'))))", "2"),
        ("count(distinct-values((xs:date('2024-03-01'), xs:date('2024-03-01-05:00'))))", "1"),
        ("count(distinct-values((xs:date('2024-03-01'), xs:date('2024-03-01Z'))))", "2"),
        ("count(distinct-values((xs:time('10:00:00Z'), xs:time('05:00:00-05:00'))))", "1"),
        ("count(distinct-values((xs:gYear('2024'), xs:gYear('2024'), xs:gYearMonth('2024-01'))))", "2"),
        ("count(distinct-values((xs:date('2024-03-01'), xs:dateTime('2024-03-01T00:00:00'))))", "2"),
        ("count(distinct-values((xs:duration('P1Y'), xs:duration('P12M'), xs:duration('P365D'))))", "2"),
        ("count(distinct-values((xs:yearMonthDuration('P0M'), xs:dayTimeDuration('PT0S'))))", "1"),
        ("count(distinct-values((xs:date('2024-03-01'), '2024-03-01')))", "2"),
        ("count(distinct-values((xs:date('2024-03-01'), 1)))", "2"),
        ("count(distinct-values(/r/a/@d))", "4"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

const LOOKUP_XML: &str = r#"<r><a d="2024-03-01" n="1"/><a d="2024-03-01" n="2"/><a d=" 2024-03-02 " n="4"/><a d="2024-03-02+05:00" n="8"/></r>"#;

#[test]
fn a_lookup_of_a_node_by_a_date_casts_the_node_and_keeps_its_nodes() {
    let rows: [(&str, Result<&str, &'static str>); 8] = [
        ("xs:date('2024-03-01')", Ok("3")),
        ("xs:date('2024-03-01-05:00')", Ok("3")),
        ("xs:date('2024-03-02')", Ok("4")),
        ("xs:date('2024-03-02+05:00')", Ok("8")),
        ("xs:date('2024-03-03')", Ok("0")),
        ("(xs:date('2024-03-01'), xs:date('2024-03-02'))", Ok("3 4")),
        ("xs:dateTime('2024-03-01T00:00:00')", Err("FORG0001")),
        ("xs:dayTimeDuration('P1D')", Err("FORG0001")),
    ];

    for (source, expected) in rows {
        let expr = format!("for $x in {source} return sum(/r/a[@d = $x]/@n)");
        let runs = Runs::of(LOOKUP_XML, &expr);

        assert_eq!(runs.stream, runs.tree, "{expr}");
        assert_eq!(runs.accumulated, runs.tree, "{expr}");
        assert_eq!(
            runs.tree
                .as_ref()
                .map(|values| values.iter().map(ToString::to_string).collect::<Vec<_>>())
                .map_err(|code| *code),
            expected.map(|text| text.split(' ').map(str::to_owned).collect::<Vec<_>>()),
            "{expr}"
        );
        assert!(!runs.streamed, "{expr}");
    }
}

#[test]
fn a_lookup_by_a_value_with_an_index_still_streams() {
    for source in ["'2024-03-01'", "(1, 2)", "/r/a[3]/@d"] {
        let expr = format!("for $x in {source} return sum(/r/a[@d = $x]/@n)");
        let runs = Runs::of(LOOKUP_XML, &expr);

        assert_eq!(runs.accumulated, runs.tree, "{expr}");
        assert_eq!(runs.stream, runs.tree, "{expr}");
        assert!(runs.streamed, "{expr}");
    }
}

#[test]
fn a_lookup_by_a_key_cast_to_a_date_has_no_index() {
    let by_literal = "sum(/r/a[xs:date(@d) = xs:date('2024-03-02')]/@n)";
    let by_variable = "for $x in xs:date('2024-03-02') return sum(/r/a[xs:date(@d) = $x]/@n)";

    let runs = Runs::of(LOOKUP_XML, by_literal);
    assert_eq!(runs.accumulated, runs.tree);
    assert_eq!(runs.stream, runs.tree);
    assert_eq!(runs.tree.map(|values| values[0].to_string()), ok!("4"));
    assert!(runs.streamed);

    let runs = Runs::of(LOOKUP_XML, by_variable);
    assert_eq!(runs.accumulated, runs.tree);
    assert_eq!(runs.stream, runs.tree);
    assert_eq!(runs.tree.map(|values| values[0].to_string()), ok!("4"));
    assert!(!runs.streamed);
}

#[test]
fn the_implicit_time_zone_is_a_setting_of_the_pass() {
    let doc = roxmltree::Document::parse("<r/>").unwrap();
    let context = || DynamicContext::new(RoxNode::root(&doc));

    assert!(context().implicit_timezone(840).is_ok());
    assert!(context().implicit_timezone(-840).is_ok());
    assert_eq!(
        context().implicit_timezone(841).map(|_| ()),
        Err(OperationError::InvalidTimeZone)
    );
    assert_eq!(
        context().implicit_timezone(-841).map(|_| ()),
        Err(OperationError::InvalidTimeZone)
    );
}

#[test]
fn a_lookup_by_a_calculated_date_has_no_index() {
    for (source, expected) in [
        ("xs:date('2024-02-29') + xs:dayTimeDuration('P1D')", "3"),
        (
            "xs:date('2024-03-01') + xs:yearMonthDuration('P0M') + xs:dayTimeDuration('P1D')",
            "4",
        ),
        (
            "xs:date('2024-03-02+05:00') - xs:dayTimeDuration('PT0S')",
            "8",
        ),
        ("xs:date('2024-04-01') - xs:yearMonthDuration('P1M')", "3"),
        ("xs:date('2024-04-01') + xs:dayTimeDuration('P1D')", "0"),
    ] {
        let expr = format!("for $x in {source} return sum(/r/a[@d = $x]/@n)");
        let runs = Runs::of(LOOKUP_XML, &expr);

        assert_eq!(runs.stream, runs.tree, "{expr}");
        assert_eq!(runs.accumulated, runs.tree, "{expr}");
        assert_eq!(
            runs.tree
                .map(|values| values.iter().map(ToString::to_string).collect::<Vec<_>>()),
            Ok(vec![expected.to_owned()]),
            "{expr}"
        );
        assert!(!runs.streamed, "{expr}");
    }
}

#[test]
fn a_date_and_a_time_make_a_date_time() {
    for (expr, expected) in [
        (
            "dateTime(xs:date('1999-12-31'), xs:time('12:00:00'))",
            "1999-12-31T12:00:00",
        ),
        (
            "dateTime(xs:date('1999-12-31'), xs:time('24:00:00'))",
            "1999-12-31T00:00:00",
        ),
        (
            "dateTime(xs:date('1999-12-31+01:00'), xs:time('12:00:00'))",
            "1999-12-31T12:00:00+01:00",
        ),
        (
            "dateTime(xs:date('1999-12-31'), xs:time('12:00:00-05:00'))",
            "1999-12-31T12:00:00-05:00",
        ),
        (
            "dateTime(xs:date('1999-12-31Z'), xs:time('12:00:00.5Z'))",
            "1999-12-31T12:00:00.5Z",
        ),
        ("dateTime(/r/a[1]/@d, /r/t[1])", "2024-03-01T10:00:00"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    for expr in [
        "dateTime((), xs:time('12:00:00'))",
        "dateTime(xs:date('1999-12-31'), ())",
        "dateTime((), ())",
    ] {
        assert_eq!(texts!(expr), Ok(vec![]), "{expr}");
    }

    for (expr, code) in [
        (
            "dateTime(xs:date('1999-12-31+01:00'), xs:time('12:00:00Z'))",
            "FORG0008",
        ),
        ("dateTime('1999-12-31', xs:time('12:00:00'))", "XPTY0004"),
        (
            "dateTime(xs:date('1999-12-31'), xs:dateTime('2000-01-01T12:00:00'))",
            "XPTY0004",
        ),
        (
            "dateTime(xs:dateTime('1999-12-31T00:00:00'), xs:time('12:00:00'))",
            "XPTY0004",
        ),
        ("dateTime(/r/a[3], /r/t[1])", "FORG0001"),
        ("dateTime(/r/a/@d, /r/t[1])", "XPTY0004"),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }
}

#[test]
fn components_are_extracted_from_the_value_as_written() {
    for (expr, expected) in [
        ("year-from-dateTime(xs:dateTime('1999-05-31T13:20:00-05:00'))", "1999"),
        ("year-from-dateTime(xs:dateTime('1999-05-31T21:30:00-05:00'))", "1999"),
        ("year-from-dateTime(xs:dateTime('1999-12-31T19:20:00'))", "1999"),
        ("year-from-dateTime(xs:dateTime('1999-12-31T24:00:00'))", "2000"),
        ("year-from-dateTime(xs:dateTime('-0044-03-15T00:00:00'))", "-44"),
        ("month-from-dateTime(xs:dateTime('1999-05-31T13:20:00-05:00'))", "5"),
        ("month-from-dateTime(xs:dateTime('1999-12-31T19:20:00-05:00'))", "12"),
        (
            "month-from-dateTime(adjust-dateTime-to-timezone(xs:dateTime('1999-12-31T19:20:00-05:00'), xs:dayTimeDuration('PT0S')))",
            "1",
        ),
        ("day-from-dateTime(xs:dateTime('1999-05-31T13:20:00-05:00'))", "31"),
        ("day-from-dateTime(xs:dateTime('1999-12-31T20:00:00-05:00'))", "31"),
        (
            "day-from-dateTime(adjust-dateTime-to-timezone(xs:dateTime('1999-12-31T19:20:00-05:00'), xs:dayTimeDuration('PT0S')))",
            "1",
        ),
        ("hours-from-dateTime(xs:dateTime('1999-05-31T08:20:00-05:00'))", "8"),
        ("hours-from-dateTime(xs:dateTime('1999-12-31T21:20:00-05:00'))", "21"),
        (
            "hours-from-dateTime(adjust-dateTime-to-timezone(xs:dateTime('1999-12-31T21:20:00-05:00'), xs:dayTimeDuration('PT0S')))",
            "2",
        ),
        ("hours-from-dateTime(xs:dateTime('1999-12-31T12:00:00'))", "12"),
        ("hours-from-dateTime(xs:dateTime('1999-12-31T24:00:00'))", "0"),
        ("minutes-from-dateTime(xs:dateTime('1999-05-31T13:20:00-05:00'))", "20"),
        ("minutes-from-dateTime(xs:dateTime('1999-05-31T13:30:00+05:30'))", "30"),
        ("seconds-from-dateTime(xs:dateTime('1999-05-31T13:20:00-05:00'))", "0"),
        ("seconds-from-dateTime(xs:dateTime('1999-05-31T13:20:01.25Z'))", "1.25"),
        ("timezone-from-dateTime(xs:dateTime('1999-05-31T13:20:00-05:00'))", "-PT5H"),
        ("timezone-from-dateTime(xs:dateTime('2000-06-12T13:20:00Z'))", "PT0S"),
        ("timezone-from-dateTime(xs:dateTime('2000-06-12T13:20:00+05:30'))", "PT5H30M"),
        ("year-from-date(xs:date('1999-05-31'))", "1999"),
        ("year-from-date(xs:date('2000-01-01+05:00'))", "2000"),
        ("month-from-date(xs:date('1999-05-31-05:00'))", "5"),
        ("day-from-date(xs:date('1999-05-31Z'))", "31"),
        ("timezone-from-date(xs:date('1999-05-31-05:00'))", "-PT5H"),
        ("hours-from-time(xs:time('11:23:00'))", "11"),
        ("hours-from-time(xs:time('21:23:00'))", "21"),
        ("hours-from-time(xs:time('01:23:00+05:00'))", "1"),
        (
            "hours-from-time(adjust-time-to-timezone(xs:time('01:23:00+05:00'), xs:dayTimeDuration('PT0S')))",
            "20",
        ),
        ("hours-from-time(xs:time('24:00:00'))", "0"),
        ("minutes-from-time(xs:time('13:00:00Z'))", "0"),
        ("minutes-from-time(xs:time('13:59:00+01:00'))", "59"),
        ("seconds-from-time(xs:time('13:20:10.5'))", "10.5"),
        ("timezone-from-time(xs:time('13:20:00-05:00'))", "-PT5H"),
        ("years-from-duration(xs:yearMonthDuration('P20Y15M'))", "21"),
        ("years-from-duration(xs:yearMonthDuration('-P15M'))", "-1"),
        ("years-from-duration(xs:dayTimeDuration('-P2DT15H'))", "0"),
        ("months-from-duration(xs:yearMonthDuration('P20Y15M'))", "3"),
        ("months-from-duration(xs:yearMonthDuration('-P20Y18M'))", "-6"),
        ("months-from-duration(xs:dayTimeDuration('-P2DT15H0M0S'))", "0"),
        ("days-from-duration(xs:dayTimeDuration('P3DT10H'))", "3"),
        ("days-from-duration(xs:dayTimeDuration('P3DT55H'))", "5"),
        ("days-from-duration(xs:yearMonthDuration('P3Y5M'))", "0"),
        ("hours-from-duration(xs:dayTimeDuration('P3DT10H'))", "10"),
        ("hours-from-duration(xs:dayTimeDuration('P3DT12H32M12S'))", "12"),
        ("hours-from-duration(xs:dayTimeDuration('PT123H'))", "3"),
        ("hours-from-duration(xs:dayTimeDuration('-P3DT10H'))", "-10"),
        ("minutes-from-duration(xs:dayTimeDuration('P3DT10H'))", "0"),
        ("minutes-from-duration(xs:dayTimeDuration('-P5DT12H30M'))", "-30"),
        ("seconds-from-duration(xs:dayTimeDuration('P3DT10H12.5S'))", "12.5"),
        ("seconds-from-duration(xs:dayTimeDuration('-PT256S'))", "-16"),
        ("seconds-from-duration(xs:yearMonthDuration('P1Y'))", "0"),
        ("years-from-duration(xs:duration('P1Y13M2DT3H4M5.5S'))", "2"),
        ("months-from-duration(xs:duration('P1Y13M2DT3H4M5.5S'))", "1"),
        ("days-from-duration(xs:duration('P1Y13M2DT3H4M5.5S'))", "2"),
        ("seconds-from-duration(xs:duration('P1Y13M2DT3H4M5.5S'))", "5.5"),
        ("months-from-duration(/r/p[1]/xs:yearMonthDuration('P25M'))", "1"),
        ("hours-from-time(/r/t[1])", "10"),
        ("day-from-date(/r/a[3]/@d)", "1"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    for expr in [
        "timezone-from-dateTime(xs:dateTime('1999-12-31T19:20:00'))",
        "timezone-from-date(xs:date('1999-12-31'))",
        "timezone-from-time(xs:time('19:20:00'))",
        "year-from-dateTime(())",
        "month-from-date(())",
        "seconds-from-time(())",
        "years-from-duration(())",
    ] {
        assert_eq!(texts!(expr), Ok(vec![]), "{expr}");
    }
}

#[test]
fn components_reject_values_of_other_types() {
    for (expr, code) in [
        ("year-from-dateTime(xs:date('1999-05-31'))", "XPTY0004"),
        (
            "year-from-date(xs:dateTime('1999-05-31T00:00:00'))",
            "XPTY0004",
        ),
        (
            "hours-from-time(xs:dateTime('1999-05-31T00:00:00'))",
            "XPTY0004",
        ),
        ("year-from-dateTime('1999-05-31T00:00:00')", "XPTY0004"),
        ("year-from-date(1999)", "XPTY0004"),
        ("years-from-duration(xs:date('1999-05-31'))", "XPTY0004"),
        ("years-from-duration('P1Y')", "XPTY0004"),
        ("year-from-date(xs:gYear('1999'))", "XPTY0004"),
        (
            "day-from-date((xs:date('1999-05-31'), xs:date('1999-05-31')))",
            "XPTY0004",
        ),
        ("year-from-date(/r/a/@d)", "XPTY0004"),
        ("year-from-date(/r/a[3])", "FORG0001"),
        ("hours-from-duration(/r/a[3])", "FORG0001"),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }
}

#[test]
fn adjusting_a_time_zone_keeps_the_moment() {
    for (expr, expected) in [
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00'))",
            "2002-03-07T10:00:00-05:00",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00-07:00'))",
            "2002-03-07T12:00:00-05:00",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00'), xs:dayTimeDuration('-PT10H'))",
            "2002-03-07T10:00:00-10:00",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00-07:00'), xs:dayTimeDuration('-PT10H'))",
            "2002-03-07T07:00:00-10:00",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00-07:00'), xs:dayTimeDuration('PT10H'))",
            "2002-03-08T03:00:00+10:00",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T00:00:00+01:00'), xs:dayTimeDuration('-PT8H'))",
            "2002-03-06T15:00:00-08:00",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00'), ())",
            "2002-03-07T10:00:00",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00-07:00'), ())",
            "2002-03-07T10:00:00",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00Z'), xs:dayTimeDuration('PT14H'))",
            "2002-03-08T00:00:00+14:00",
        ),
        (
            "adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00Z'), xs:dayTimeDuration('-PT14H'))",
            "2002-03-06T20:00:00-14:00",
        ),
        ("adjust-date-to-timezone(xs:date('2002-03-07'))", "2002-03-07-05:00"),
        (
            "adjust-date-to-timezone(xs:date('2002-03-07-07:00'))",
            "2002-03-07-05:00",
        ),
        (
            "adjust-date-to-timezone(xs:date('2002-03-07'), xs:dayTimeDuration('-PT10H'))",
            "2002-03-07-10:00",
        ),
        (
            "adjust-date-to-timezone(xs:date('2002-03-07-07:00'), xs:dayTimeDuration('-PT10H'))",
            "2002-03-06-10:00",
        ),
        ("adjust-date-to-timezone(xs:date('2002-03-07'), ())", "2002-03-07"),
        ("adjust-date-to-timezone(xs:date('2002-03-07-07:00'), ())", "2002-03-07"),
        ("adjust-time-to-timezone(xs:time('10:00:00'))", "10:00:00-05:00"),
        ("adjust-time-to-timezone(xs:time('10:00:00-07:00'))", "12:00:00-05:00"),
        (
            "adjust-time-to-timezone(xs:time('10:00:00'), xs:dayTimeDuration('-PT10H'))",
            "10:00:00-10:00",
        ),
        (
            "adjust-time-to-timezone(xs:time('10:00:00-07:00'), xs:dayTimeDuration('PT10H'))",
            "03:00:00+10:00",
        ),
        ("adjust-time-to-timezone(xs:time('10:00:00-07:00'), ())", "10:00:00"),
        (
            "adjust-date-to-timezone(/r/a[1]/@d, xs:dayTimeDuration('PT1H30M'))",
            "2024-03-01+01:30",
        ),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }

    for expr in [
        "adjust-dateTime-to-timezone(())",
        "adjust-date-to-timezone((), xs:dayTimeDuration('PT1H'))",
        "adjust-time-to-timezone((), ())",
    ] {
        assert_eq!(texts!(expr), Ok(vec![]), "{expr}");
    }

    for (expr, code) in [
        ("adjust-dateTime-to-timezone(xs:dateTime('2002-03-07T10:00:00'), xs:dayTimeDuration('PT14H1M'))", "FODT0003"),
        ("adjust-date-to-timezone(xs:date('2002-03-07'), xs:dayTimeDuration('-PT15H'))", "FODT0003"),
        ("adjust-time-to-timezone(xs:time('10:00:00'), xs:dayTimeDuration('PT1H0.5S'))", "FODT0003"),
        ("adjust-time-to-timezone(xs:time('10:00:00'), xs:dayTimeDuration('PT1H30S'))", "FODT0003"),
        ("adjust-time-to-timezone(xs:time('10:00:00'), xs:dayTimeDuration('P1D'))", "FODT0003"),
        ("adjust-date-to-timezone(xs:date('2002-03-07'), xs:yearMonthDuration('P1M'))", "XPTY0004"),
        ("adjust-date-to-timezone(xs:date('2002-03-07'), 'Z')", "XPTY0004"),
        ("adjust-date-to-timezone(xs:dateTime('2002-03-07T00:00:00'))", "XPTY0004"),
        ("adjust-dateTime-to-timezone(xs:date('2002-03-07'))", "XPTY0004"),
        ("adjust-time-to-timezone('10:00:00')", "XPTY0004"),
        ("adjust-dateTime-to-timezone(xs:dateTime('9999-12-31T23:59:59Z'), xs:dayTimeDuration('PT1H'))", "FODT0001"),
    ] {
        assert_eq!(texts!(expr), Err(code), "{expr}");
    }
}

#[test]
fn the_current_time_is_one_value_of_the_pass() {
    for (expr, expected) in [
        ("current-dateTime()", "2024-03-01T21:30:00.25-05:00"),
        ("current-date()", "2024-03-01-05:00"),
        ("current-time()", "21:30:00.25-05:00"),
        ("implicit-timezone()", "-PT5H"),
        ("current-dateTime() = current-dateTime()", "true"),
        ("current-date() eq xs:date('2024-03-01-05:00')", "true"),
        ("current-date() = xs:date('2024-03-02Z')", "false"),
        (
            "adjust-dateTime-to-timezone(current-dateTime(), xs:dayTimeDuration('PT0S'))",
            "2024-03-02T02:30:00.25Z",
        ),
        ("timezone-from-time(current-time())", "-PT5H"),
        (
            "current-dateTime() - xs:dateTime('2024-03-01T00:00:00') ",
            "PT21H30M0.25S",
        ),
        ("string(implicit-timezone())", "-PT5H"),
    ] {
        assert_eq!(text!(expr), ok!(expected), "{expr}");
    }
}

#[test]
fn the_current_time_has_to_be_a_date_time() {
    let doc = Document::parse(XML).unwrap();
    let ctx = DynamicContext::new(RoxNode::root(&doc));
    let date = DateTime::parse(DateTimeKind::Date, "2024-03-01").unwrap();

    assert_eq!(
        ctx.current_date_time(date).err(),
        Some(OperationError::WrongKind)
    );
}

#[test]
fn two_queries_of_one_pass_see_the_same_clock() {
    let expressions = [
        "current-dateTime()",
        "current-dateTime()",
        "string(current-time())",
    ];
    for accumulators in [false, true] {
        let results = unset_clock(XML, &expressions, accumulators);

        assert_eq!(results.len(), 3);
        assert_eq!(results[0], results[1]);
        assert!(results[0].is_ok());
    }

    let doc = Document::parse(XML).unwrap();
    let program = Program::compile(
        &Expr::parse("(current-dateTime(), current-date())").unwrap(),
        &StaticContext::new(),
    )
    .unwrap();
    let ctx = DynamicContext::new(RoxNode::root(&doc));
    let first = program.evaluate(&ctx).unwrap().atomize();

    assert_eq!(program.evaluate(&ctx).unwrap().atomize(), first);
    assert_eq!(first.len(), 2);
}

#[test]
fn a_clock_that_was_not_set_is_the_system_clock() {
    let results = unset_clock(
        XML,
        &["current-dateTime() > xs:dateTime('2024-01-01T00:00:00Z')"],
        false,
    );

    assert_eq!(
        results[0].as_ref().map(|values| values[0].to_string()),
        Ok("true".to_owned())
    );
}

#[test]
fn the_functions_of_dates_have_the_arities_of_the_specification() {
    let ctx = StaticContext::new();
    for source in [
        "year-from-date()",
        "year-from-date(xs:date('2024-03-01'), 1)",
        "dateTime(xs:date('2024-03-01'))",
        "adjust-date-to-timezone()",
        "adjust-date-to-timezone(xs:date('2024-03-01'), (), ())",
        "current-date(1)",
        "implicit-timezone(1)",
        "years-from-date(xs:date('2024-03-01'))",
        "hours-from-date(xs:date('2024-03-01'))",
        "timezone-from-duration(xs:dayTimeDuration('P1D'))",
    ] {
        let program = Program::compile(&Expr::parse(source).unwrap(), &ctx);

        assert!(
            matches!(program, Err(CompileError::UnknownFunction { .. })),
            "{source}"
        );
    }
}

#[test]
fn a_lookup_by_the_current_date_has_no_index() {
    for source in [
        "current-date()",
        "adjust-date-to-timezone(current-date(), ())",
        "xs:date(current-dateTime())",
    ] {
        let expr = format!("for $x in {source} return sum(/r/a[@d = $x]/@n)");
        let runs = Runs::of(LOOKUP_XML, &expr);

        assert_eq!(runs.stream, runs.tree, "{expr}");
        assert_eq!(runs.accumulated, runs.tree, "{expr}");
        assert_eq!(
            runs.tree
                .map(|values| values.iter().map(ToString::to_string).collect::<Vec<_>>()),
            Ok(vec!["3".to_owned()]),
            "{expr}"
        );
        assert!(!runs.streamed, "{expr}");
    }
}
