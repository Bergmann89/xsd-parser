//! Hand-written expressions per streamable construct and per trap: every backend gives the
//! expected outcome and the accumulators really stream the test (or really falls back).

use std::error::Error;

use crate::utils::validator::backend::{check, err, ok, Backend, Outcome};
use crate::utils::validator::schematron::{schema, SchRule};
use crate::utils::validator::RESOLVER;

/// The general document of the table.
pub(crate) const D1: &str = r#"<r><l t="a"><v>1</v><v>2</v><c>B</c></l><l t="b"><v>x</v><c>S</c><d/><d/><d/></l><l t="a"><v>3.5</v><k>19</k><k>19.00</k></l><s><l t="a"><v>4</v></l></s><rate>19</rate></r>"#;

/// Nested items for the double-count trap.
const D2: &str = "<r><i><a>1</a><i><a>2</a></i><a>3</a></i></r>";

/// Values with an empty element, overflowing decimals, a comment and CDATA.
const D3: &str = "<r><a n=\"1\">1</a><a>2.5</a><a/><b>79228162514264337593543950335</b><b>79228162514264337593543950335</b><b>x</b><c>1<!-- c -->2</c><c><![CDATA[3]]></c></r>";

/// A document, a context, the lets as `(name, value)`, a test, the expected outcomes as
/// `(location, outcome)` and whether the accumulators stream the test.
type Row = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
    &'static str,
    &'static [(&'static str, Result<bool, &'static str>)],
    bool,
);

const COUNTS: &[Row] = &[
    (D1, "/r", &[], "count(l) = 3", &[("/r[1]", Ok(true))], true),
    (
        D1,
        "/r",
        &[],
        "count(//l) = 4",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l/v) = 4",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l/@t) = 3",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (D1, "/r", &[], "exists(s/l/v)", &[("/r[1]", Ok(true))], true),
    (D1, "/r", &[], "empty(l/e)", &[("/r[1]", Ok(true))], true),
    (D1, "/r", &[], "not(l/d)", &[("/r[1]", Ok(false))], true),
    (D1, "/r", &[], "boolean(//d)", &[("/r[1]", Ok(true))], true),
    (
        D1,
        "/r",
        &[],
        "l/c and not(//q)",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(../../x) = 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "//v",
        &[],
        "count(../v) = 2",
        &[
            ("/r[1]/l[1]/v[1]", Ok(true)),
            ("/r[1]/l[1]/v[2]", Ok(true)),
            ("/r[1]/l[2]/v[1]", Ok(false)),
            ("/r[1]/l[3]/v[1]", Ok(false)),
            ("/r[1]/s[1]/l[1]/v[1]", Ok(false)),
        ],
        true,
    ),
    (
        D2,
        "//i",
        &[],
        "count(.//a) = 3",
        &[("/r[1]/i[1]", Ok(true)), ("/r[1]/i[1]/i[1]", Ok(false))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l) = 2 and xs:decimal('x')",
        &[("/r[1]", Ok(false))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l) = 3 or xs:decimal('x')",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l) = 2 or xs:decimal('x')",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(following::x) = 0",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l[1]/v) = 2",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l[last()]/v) = 1",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D1,
        "/r",
        &[],
        "count((l, s)) = 4",
        &[("/r[1]", Ok(true))],
        false,
    ),
];

/// Runs one row through `check` and asserts whether the accumulators stream it.
fn check_row((xml, context, lets, test, expected, streamed): &Row) -> Result<(), Box<dyn Error>> {
    let rule = SchRule::new(context, lets, &[test]);
    assert_eq!(rule.streamed(&*RESOLVER)?, [*streamed], "{test}");
    let schema = schema(vec![vec![rule]]);
    let expected: Vec<Outcome> = expected
        .iter()
        .map(|(location, outcome)| match outcome {
            Ok(value) => ok(0, 0, 0, location, *value),
            Err(code) => err(0, 0, 0, location, code),
        })
        .collect();
    check(&schema, xml, &expected)?;

    Ok(())
}

#[test]
fn counts_and_existence() -> Result<(), Box<dyn Error>> {
    COUNTS.iter().try_for_each(check_row)
}

/// Lines of which the first has no `c`, the second an empty and the third a filled one.
const D8: &str = "<r><l><v>x</v></l><l><c/></l><l><c>1</c></l></r>";

/// Tests with a position in a step, alone and next to a streamed one.
const POSITIONS: &[(&str, bool)] = &[
    ("l[2]/c = '1'", false),
    ("l[last()]/c = '1'", true),
    ("l[position() = 2]/c = '1'", false),
];

#[test]
fn positions_count_on_all_siblings() -> Result<(), Box<dyn Error>> {
    for (test, expected) in POSITIONS {
        let alone = schema(vec![vec![SchRule::new("/r", &[], &[test])]]);
        check(&alone, D8, &[ok(0, 0, 0, "/r[1]", *expected)])?;
        let beside = schema(vec![vec![SchRule::new("/r", &[], &["count(l) = 3", test])]]);
        check(
            &beside,
            D8,
            &[ok(0, 0, 0, "/r[1]", true), ok(0, 0, 1, "/r[1]", *expected)],
        )?;
    }

    Ok(())
}

const VALUES: &[Row] = &[
    (D3, "/r", &[], "sum(a)", &[("/r[1]", Err("FORG0001"))], true),
    (D3, "/r", &[], "count(a) = 3", &[("/r[1]", Ok(true))], true),
    (D3, "/r", &[], "sum(a/@n) = 1", &[("/r[1]", Ok(true))], true),
    // the value stage (cast of 'x') wins over the earlier overflow of the fold
    (
        D3,
        "/r",
        &[],
        "sum(b/xs:decimal(.)) > 0",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    (D3, "/r", &[], "sum(c) = 15", &[("/r[1]", Ok(true))], true),
    (
        D3,
        "/r",
        &[],
        "sum(x) instance of xs:integer",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (D3, "/r", &[], "sum(x) = 0", &[("/r[1]", Ok(true))], true),
    (D3, "/r", &[], "avg(c) = 7.5", &[("/r[1]", Ok(true))], true),
    (D3, "/r", &[], "empty(avg(x))", &[("/r[1]", Ok(true))], true),
    (D3, "/r", &[], "max(c) = 12", &[("/r[1]", Ok(true))], true),
    (
        D3,
        "/r",
        &[],
        "min(c/string(.)) = '12'",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D3,
        "/r",
        &[],
        "max(a/(if (@n) then xs:decimal(.) else string(.)))",
        &[("/r[1]", Err("FORG0006"))],
        true,
    ),
    // a string is no number: FORG0006 from the fold, not from the cast
    (
        D3,
        "/r",
        &[],
        "sum(a/(if (@n) then xs:decimal(.) else string(.)))",
        &[("/r[1]", Err("FORG0006"))],
        true,
    ),
    (
        D3,
        "/r",
        &[],
        "count(distinct-values(c)) = 2",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D3,
        "/r",
        &[],
        "sum(distinct-values(c)) = 15",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(distinct-values(l/@t)) = 2",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "sum(l/v) = 6.5",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    // mix check before NaN: a string and a NaN are FORG0006, not NaN
    (
        D3,
        "/r",
        &[],
        "max(c/(if (. = '3') then number('x') else string(.))) = 1",
        &[("/r[1]", Err("FORG0006"))],
        true,
    ),
    // nested matches of the same step count and sum once
    (
        D2,
        "/r",
        &[],
        "sum(//i//a) = 6",
        &[("/r[1]", Ok(true))],
        true,
    ),
];

#[test]
fn value_aggregates() -> Result<(), Box<dyn Error>> {
    VALUES.iter().try_for_each(check_row)
}

const FILTERS: &[Row] = &[
    (
        D1,
        "/r",
        &[],
        "count(l[@t = 'a']) = 2",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(//l[@t = 'a']) = 3",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // the filtered-out line with 'x' contributes nothing, not even its error
    (
        D1,
        "/r",
        &[],
        "sum(l[@t = 'a']/v) = 6.5",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "sum(l[@t = 'b']/v)",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l[count(d) > 2]) = 1",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l[c = 'B' or k = 19]) = 2",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l[xs:integer(k) = 19])",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    // a filter error of the third line wins over the value errors of the first two
    (
        D1,
        "/r",
        &[],
        "sum(l[not(xs:integer(k) = 0)]/xs:decimal(c))",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "count(l[position() = 2]/v) = 1",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D1,
        "/r",
        &[],
        "count(//d[last() = 3]) = 3",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D3,
        "/r",
        &[],
        "sum(b[position() < 3]/xs:decimal(.))",
        &[("/r[1]", Err("FOAR0002"))],
        false,
    ),
    // a predicate on nested candidates: every nested item counts for the instances above it
    (
        D2,
        "/r",
        &[],
        "count(//i[count(a) = 1]) = 1",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D2,
        "/r",
        &[],
        "sum(//i[a = '1']//a) = 6",
        &[("/r[1]", Ok(true))],
        false,
    ),
];

#[test]
fn filtered_paths() -> Result<(), Box<dyn Error>> {
    FILTERS.iter().try_for_each(check_row)
}

#[test]
fn a_predicate_over_a_large_subtree_keeps_no_detail() -> Result<(), Box<dyn Error>> {
    let xml = format!("<r><i>{}</i><i><d/></i></r>", "<d/>".repeat(1000));
    let schema = schema(vec![vec![SchRule::new(
        "/r",
        &[],
        &["count(i[count(.//d) > 100]) = 1"],
    )]]);

    check(&schema, &xml, &[ok(0, 0, 0, "/r[1]", true)])?;
    let accumulators = Backend::Accumulators
        .peak_nodes(&schema, &xml)?
        .ok_or("no peak")?;
    assert!(accumulators < 20, "accumulators peak {accumulators}");

    Ok(())
}

/// Rates and lines keyed by their rate, without and with a non-numeric key.
const D4: &str = "<r><rate>19</rate><rate>7</rate><l><k>19</k><v>10</v></l><l><k>19.00</k><v>5</v></l><l><k>7</k><k>7</k><v>1</v></l></r>";
const D4X: &str = "<r><rate>19</rate><rate>7</rate><l><k>19</k><v>10</v></l><l><k>19.00</k><v>5</v></l><l><k>7</k><k>7</k><v>1</v></l><l><k>x</k><v>100</v></l></r>";

const KEYED: &[Row] = &[
    // untyped against untyped compares strings: 19 matches only "19"
    (
        D4,
        "/r",
        &[],
        "every $r in rate satisfies sum(l[k = $r]/v) > 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D4,
        "/r",
        &[],
        "some $r in rate satisfies sum(l[k = $r]/v) = 15",
        &[("/r[1]", Ok(false))],
        true,
    ),
    // a numeric lookup matches "19" and "19.00"; the line with two 7 keys counts once
    (
        D4,
        "/r",
        &[],
        "every $r in rate satisfies sum(l[k = xs:decimal($r)]/v) >= 15",
        &[("/r[1]", Ok(false))],
        true,
    ),
    (
        D4,
        "/r",
        &[],
        "every $r in rate[. = '7'] satisfies sum(l[k = xs:decimal($r)]/v) = 1",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D4,
        "/r",
        &[],
        "some $r in rate satisfies sum(l[xs:decimal($r) = k]/v) = 15",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // NaN never matches
    (
        D4,
        "/r",
        &[],
        "every $r in rate satisfies count(l[k = number($r) * 0 div 0]) = 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // a key that is no number fails a numeric lookup, not a string lookup
    (
        D4X,
        "/r",
        &[],
        "every $r in rate satisfies sum(l[k = xs:decimal($r)]/v) >= 0",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    (
        D4X,
        "/r",
        &[],
        "every $r in rate satisfies sum(l[k = $r]/v) > 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // the key of the first line decides the numeric lookup before the failing line
    (
        D4X,
        "/r",
        &[],
        "some $r in rate[. = '19'] satisfies exists(l[k = xs:decimal($r)])",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    // no line, no comparison, no error of the lookup value
    (
        D4,
        "/r",
        &[],
        "every $r in rate satisfies count(m[k = xs:decimal('x')]) = 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D4,
        "/r",
        &[],
        "every $r in rate satisfies count(m[k = xs:decimal($r)]) = 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D4,
        "/r",
        &[],
        "every $r in rate satisfies count(l[k = xs:decimal(concat($r, 'x'))]) = 0",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    // eq needs a single key per line
    (
        D4,
        "/r",
        &[],
        "every $r in rate satisfies count(l[k eq $r]) >= 1",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    (
        D4,
        "/r",
        &[],
        "every $r in rate satisfies count(l[k eq xs:string($r)]) >= 1",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    (
        D4X,
        "/r",
        &[],
        "some $r in rate satisfies count(l[k eq 'x']) = 1",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    // a lookup value that depends on the line falls back
    (
        D4,
        "/r",
        &[],
        "every $r in rate satisfies sum(l[k = ../rate[1]]/v) > 0",
        &[("/r[1]", Ok(true))],
        false,
    ),
];

#[test]
fn keyed_lookups() -> Result<(), Box<dyn Error>> {
    KEYED.iter().try_for_each(check_row)
}

/// Lines with a category, typed and multi-step keys and an amount, as in the Factur-X rates.
const D5: &str = "<r><rate>19</rate><rate>7</rate><l><f>S</f><t><p>19</p></t><a>10</a></l><l><f>S</f><t><p>19.00</p></t><a>5</a></l><l><f>X</f><t><p>19</p></t><a>100</a></l><l><f>S</f><t><p>7</p></t><t><p>7.0</p></t><a>1</a></l></r>";
/// [`D5`] with a line whose key is no number.
const D5X: &str = "<r><rate>19</rate><rate>7</rate><l><f>S</f><t><p>19</p></t><a>10</a></l><l><f>S</f><t><p>19.00</p></t><a>5</a></l><l><f>X</f><t><p>19</p></t><a>100</a></l><l><f>S</f><t><p>7</p></t><t><p>7.0</p></t><a>1</a></l><l><f>S</f><t><p>x</p></t><a>1</a></l></r>";
/// [`D5`] with a line whose key is no number but whose first conjunct is false.
const D5Y: &str = "<r><rate>19</rate><rate>7</rate><l><f>S</f><t><p>19</p></t><a>10</a></l><l><f>S</f><t><p>19.00</p></t><a>5</a></l><l><f>X</f><t><p>19</p></t><a>100</a></l><l><f>S</f><t><p>7</p></t><t><p>7.0</p></t><a>1</a></l><l><f>X</f><t><p>x</p></t><a>1</a></l></r>";
/// A rate that is no number, with a line that passes the first conjunct.
const D6: &str = "<r><rate>x</rate><l><f>S</f><t><p>1</p></t><a>1</a></l></r>";
/// A rate that is no number, with a line that fails the first conjunct.
const D6M: &str = "<r><rate>x</rate><l><f>X</f><t><p>1</p></t><a>1</a></l></r>";
/// A rate nothing matches and a rate one line matches.
const D6P: &str = "<r><rate>3</rate><rate>19</rate><l><f>S</f><t><p>19</p></t><a>1</a></l></r>";

const KEYED_CONJUNCTS: &[Row] = &[
    (D5, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) = 15", &[("/r[1]", Ok(true))], true),
    // a line with the key 7 twice counts once
    (D5, "/r", &[], "every $r in rate[. = '7'] satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) = 1", &[("/r[1]", Ok(true))], true),
    (D5, "/r", &[], "every $r in rate satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) = 15", &[("/r[1]", Ok(false))], true),
    // the key first, in the middle and with the lookup value on the left
    (D5, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[t/xs:decimal(p) = $r and f = 'S']/a) = 15", &[("/r[1]", Ok(true))], true),
    (D5, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r and a > 7]/a) = 10", &[("/r[1]", Ok(true))], true),
    (D5, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[f = 'S' and $r = t/xs:decimal(p)]/a) = 15", &[("/r[1]", Ok(true))], true),
    // 19 and "19.00" are the same decimal, and 7 and 7.0 the same double
    (D5, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[t/xs:decimal(p) = xs:decimal(concat($r, '.00'))]/a) = 115", &[("/r[1]", Ok(true))], true),
    (D5, "/r", &[], "every $r in rate[. = '7'] satisfies sum(l[t/xs:double(p) = $r]/a) = 1", &[("/r[1]", Ok(true))], true),
    // untyped keys of a multi-step path are compared as strings
    (D5, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[t/p = $r]/a) = 110", &[("/r[1]", Ok(true))], true),
    (D5, "/r", &[], "every $r in rate satisfies sum(l[t/xs:decimal(p) = string($r)]/a) = 0", &[("/r[1]", Err("XPTY0004"))], true),
    // a key that is no number, behind a true and behind a false conjunct
    (D5X, "/r", &[], "every $r in rate satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) > 0", &[("/r[1]", Err("FORG0001"))], true),
    (D5Y, "/r", &[], "every $r in rate satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) > 0", &[("/r[1]", Ok(true))], true),
    // a rate that is no number fails only if a candidate is compared
    (D6, "/r", &[], "every $r in rate satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) = 0", &[("/r[1]", Err("FORG0001"))], true),
    (D6M, "/r", &[], "every $r in rate satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) = 0", &[("/r[1]", Ok(true))], true),
    // an error of a conjunct before the false one wins, after it is masked
    (D5, "/r", &[], "every $r in rate satisfies sum(l[xs:decimal(f) > 0 and f = 'Q' and t/xs:decimal(p) = $r]/a) = 0", &[("/r[1]", Err("FORG0001"))], true),
    (D5, "/r", &[], "every $r in rate satisfies sum(l[f = 'Q' and xs:decimal(f) > 0 and t/xs:decimal(p) = $r]/a) = 0", &[("/r[1]", Ok(true))], true),
    // an error of a conjunct after the key only counts for the rates the key matches
    (D6P, "/r", &[], "every $r in rate[. = '3'] satisfies sum(l[t/xs:decimal(p) = $r and xs:decimal(f) > 0]/a) = 0", &[("/r[1]", Ok(true))], true),
    (D6P, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[t/xs:decimal(p) = $r and xs:decimal(f) > 0]/a) = 0", &[("/r[1]", Err("FORG0001"))], true),
    // a typed key of a value comparison stays on the projection
    (D5, "/r", &[], "every $r in rate[. = '19'] satisfies count(l[xs:decimal(a) eq xs:decimal($r)]) = 0", &[("/r[1]", Ok(true))], false),
];

#[test]
fn keyed_conjuncts_and_typed_keys() -> Result<(), Box<dyn Error>> {
    KEYED_CONJUNCTS.iter().try_for_each(check_row)
}

const COMPARISONS: &[Row] = &[
    (D1, "/r", &[], "//c = 'B'", &[("/r[1]", Ok(true))], true),
    (
        D1,
        "/r",
        &[],
        "//c = ('X', 'S')",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // the error before the first decisive pair wins, after it it is masked
    (
        D1,
        "/r",
        &[],
        "l/v = 3.5",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    (D1, "/r", &[], "l/v = 2", &[("/r[1]", Ok(true))], true),
    (D1, "/r", &[], "s/l/v eq '4'", &[("/r[1]", Ok(true))], true),
    (
        D1,
        "/r",
        &[],
        "s/l/v eq 4",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "l/v eq '1'",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "some $x in l/v satisfies $x = 2",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "every $x in l/v satisfies $x > 0",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "every $x in //d satisfies empty($x/*)",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "sum(for $x in l/v return 1) = 4",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "sum(for $x in l return count($x/v)) = 4",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D2,
        "/r",
        &[],
        "count(.//a | i/a) = 3",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[("n", "l")],
        "count($n) = 3",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[("e", "xs:integer('x')")],
        "count(l) = 3",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    // a later let that reads the first one keeps it evaluated
    (
        D1,
        "/r",
        &[("n", "l"), ("m", "count($n)")],
        "$m = 3",
        &[("/r[1]", Ok(true))],
        false,
    ),
    // errors behind and/or are masked, after a decisive item of some/every too
    (
        D1,
        "/r",
        &[],
        "some $x in l/v satisfies $x = 1 or $x = 'z'",
        &[("/r[1]", Ok(true))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "every $x in l/v satisfies $x < 0 and $x = 'z'",
        &[("/r[1]", Ok(false))],
        true,
    ),
    (
        D1,
        "/r",
        &[],
        "false() and l/v = 3.5",
        &[("/r[1]", Ok(false))],
        true,
    ),
    // attribute predicates against a variable: string, untyped, empty, mixed and `!=`
    (
        D1,
        "/r",
        &[("v", "'a'")],
        "count(l[@t = $v]) = 2",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D1,
        "/r",
        &[("v", "s/l/@t")],
        "count(l[@t = $v]) = 2",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D1,
        "/r",
        &[("v", "()")],
        "count(l[@t = $v]) = 0",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D1,
        "/r",
        &[("v", "('a', 1)")],
        "count(l[@t = $v]) = 2",
        &[("/r[1]", Err("FORG0001"))],
        false,
    ),
    (
        D1,
        "/r",
        &[("v", "('a', 'b')")],
        "count(l[@t != $v]) = 3",
        &[("/r[1]", Ok(true))],
        false,
    ),
    // fallbacks
    (D1, "/r", &[], "l/v = //k", &[("/r[1]", Ok(false))], false),
    (
        D1,
        "/r",
        &[],
        "('S', 'X') = //c",
        &[("/r[1]", Ok(true))],
        false,
    ),
];

#[test]
fn comparisons_quantifiers_unions_and_lets() -> Result<(), Box<dyn Error>> {
    COMPARISONS.iter().try_for_each(check_row)
}

/// A line without a value, a line with an empty attribute and two lines.
const D7: &str = "<r><l><c/></l></r>";
const D7A: &str = "<r><l a=\"\"/></r>";
const D7B: &str = "<r><l><v>x</v></l></r>";
const D7C: &str = "<r><l><c/></l><l><c/></l></r>";

/// Atomic path tails have no node-existence boolean value, so they stay on the projection.
const ATOMIC_TAILS: &[Row] = &[
    (D7, "/r", &[], "l/string(c)", &[("/r[1]", Ok(false))], false),
    (
        D7B,
        "/r",
        &[],
        "l/number(v)",
        &[("/r[1]", Ok(false))],
        false,
    ),
    (
        D7A,
        "/r",
        &[],
        "l/@a/string()",
        &[("/r[1]", Ok(false))],
        false,
    ),
    (
        D7C,
        "/r",
        &[],
        "l/string(c)",
        &[("/r[1]", Err("FORG0006"))],
        false,
    ),
    (
        D7C,
        "/r",
        &[],
        "not(l/string(c))",
        &[("/r[1]", Err("FORG0006"))],
        false,
    ),
    (
        D7C,
        "/r",
        &[],
        "if (l/string(c)) then 1 else 0 = 1",
        &[("/r[1]", Err("FORG0006"))],
        false,
    ),
    (
        D7C,
        "/r",
        &[],
        "l/(c = '1')",
        &[("/r[1]", Err("FORG0006"))],
        false,
    ),
    (D7, "/r", &[], "l/@a", &[("/r[1]", Ok(false))], true),
];

#[test]
fn atomic_path_tails_in_boolean_positions() -> Result<(), Box<dyn Error>> {
    ATOMIC_TAILS.iter().try_for_each(check_row)
}

const REGEX: &[Row] = &[
    (
        D1,
        "/r",
        &[],
        "matches(l[1]/c, '^B$')",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D1,
        "/r",
        &[],
        "matches(l[1]/@t, 'b')",
        &[("/r[1]", Ok(false))],
        false,
    ),
    (
        D1,
        "/r",
        &[],
        "replace(l[2]/c, 'S', 'X') = 'X'",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D1,
        "/r",
        &[],
        "count(tokenize(l[1]/c, 'B')) = 2",
        &[("/r[1]", Ok(true))],
        false,
    ),
    (
        D1,
        "/r",
        &[],
        "matches(l[1]/c, l[2]/c)",
        &[("/r[1]", Ok(false))],
        false,
    ),
    (
        D1,
        "/r",
        &[],
        "matches(l[1]/c, concat('(', 'x'))",
        &[("/r[1]", Err("FORX0002"))],
        false,
    ),
    (
        D1,
        "/r",
        &[],
        "matches(l/v, 'x')",
        &[("/r[1]", Err("XPTY0004"))],
        false,
    ),
    // a streamed count next to a regex call on the same line
    (
        D1,
        "//l",
        &[],
        "count(v) = 2 and matches(@t, 'a')",
        &[
            ("/r[1]/l[1]", Ok(true)),
            ("/r[1]/l[2]", Ok(false)),
            ("/r[1]/l[3]", Ok(false)),
            ("/r[1]/s[1]/l[1]", Ok(false)),
        ],
        true,
    ),
];

#[test]
fn regex_calls_match_the_oracle() -> Result<(), Box<dyn Error>> {
    REGEX.iter().try_for_each(check_row)
}

/// Leaves with text, empty ones, an attribute only, whitespace, CDATA and a comment only, mixed
/// content, text around a comment and nested empty elements.
const D9: &str = r#"<r><e>t</e><e/><e a="1"/><e> </e><e><![CDATA[x]]></e><e><!-- c --></e><m>x<b/>y</m><e>a<!--c-->b</e><n><o/><p><q/></p></n></r>"#;

/// The leaves of [`D9`] whose string value is empty.
const EMPTY_LEAVES: &[(&str, Result<bool, &str>)] = &[
    ("/r[1]/e[2]", Ok(true)),
    ("/r[1]/e[3]", Ok(true)),
    ("/r[1]/e[4]", Ok(true)),
    ("/r[1]/e[6]", Ok(true)),
    ("/r[1]/m[1]/b[1]", Ok(true)),
    ("/r[1]/n[1]/o[1]", Ok(true)),
    ("/r[1]/n[1]/p[1]/q[1]", Ok(true)),
];

/// The leaves `e` of [`D9`].
const E_LEAVES: &[(&str, Result<bool, &str>)] = &[
    ("/r[1]/e[1]", Ok(true)),
    ("/r[1]/e[2]", Ok(true)),
    ("/r[1]/e[3]", Ok(true)),
    ("/r[1]/e[4]", Ok(true)),
    ("/r[1]/e[5]", Ok(true)),
    ("/r[1]/e[6]", Ok(true)),
    ("/r[1]/e[7]", Ok(true)),
];

/// Every form of the leaf guard, the reduced and the not-reduced predicates around it: the
/// outcomes equal the oracle's, which sees whole trees.
const LEAF_GUARDED: &[Row] = &[
    (
        D9,
        "//*[not(*) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[not(normalize-space()) and not(*)]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[not(*)][not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[not(child::*) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[not(./*) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[not(element()) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[empty(*) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[not(exists(*)) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[count(*) = 0 and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[0 eq count(*) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[not(*) and not(normalize-space())]",
        &[],
        "name() != ''",
        EMPTY_LEAVES,
        false,
    ),
    (
        D9,
        "//*[not(*) and not(normalize-space())]",
        &[],
        "string(.) = ''",
        &[
            ("/r[1]/e[2]", Ok(true)),
            ("/r[1]/e[3]", Ok(true)),
            ("/r[1]/e[4]", Ok(false)),
            ("/r[1]/e[6]", Ok(true)),
            ("/r[1]/m[1]/b[1]", Ok(true)),
            ("/r[1]/n[1]/o[1]", Ok(true)),
            ("/r[1]/n[1]/p[1]/q[1]", Ok(true)),
        ],
        false,
    ),
    (
        D9,
        "//*[not(*) and @a]",
        &[],
        "true()",
        &[("/r[1]/e[3]", Ok(true))],
        false,
    ),
    (
        D9,
        "//*[not(*) and not(normalize-space())] | //m",
        &[],
        "true()",
        &[
            ("/r[1]/e[2]", Ok(true)),
            ("/r[1]/e[3]", Ok(true)),
            ("/r[1]/e[4]", Ok(true)),
            ("/r[1]/e[6]", Ok(true)),
            ("/r[1]/m[1]", Ok(true)),
            ("/r[1]/m[1]/b[1]", Ok(true)),
            ("/r[1]/n[1]/o[1]", Ok(true)),
            ("/r[1]/n[1]/p[1]/q[1]", Ok(true)),
        ],
        false,
    ),
    (
        D9,
        "//*[not(*) and ../e = 't']",
        &[],
        "true()",
        E_LEAVES,
        false,
    ),
    (
        D9,
        "//*[not(*) and name() = 'e']",
        &[],
        "true()",
        E_LEAVES,
        false,
    ),
    (
        D9,
        "//n/*[not(*)]",
        &[],
        "true()",
        &[("/r[1]/n[1]/o[1]", Ok(true))],
        false,
    ),
    (D9, "//*[not(*) and .//b]", &[], "true()", &[], false),
    (
        D9,
        "//*[not(*) and node()]",
        &[],
        "true()",
        &[
            ("/r[1]/e[1]", Ok(true)),
            ("/r[1]/e[4]", Ok(true)),
            ("/r[1]/e[5]", Ok(true)),
            ("/r[1]/e[7]", Ok(true)),
        ],
        false,
    ),
    (
        D9,
        "//*[not(*) and following-sibling::m]",
        &[],
        "true()",
        &[
            ("/r[1]/e[1]", Ok(true)),
            ("/r[1]/e[2]", Ok(true)),
            ("/r[1]/e[3]", Ok(true)),
            ("/r[1]/e[4]", Ok(true)),
            ("/r[1]/e[5]", Ok(true)),
            ("/r[1]/e[6]", Ok(true)),
        ],
        false,
    ),
    (
        D9,
        "//*[not(*) and preceding::b]",
        &[],
        "true()",
        &[
            ("/r[1]/e[7]", Ok(true)),
            ("/r[1]/n[1]/o[1]", Ok(true)),
            ("/r[1]/n[1]/p[1]/q[1]", Ok(true)),
        ],
        false,
    ),
];

#[test]
fn leaf_guarded_contexts() -> Result<(), Box<dyn Error>> {
    LEAF_GUARDED.iter().try_for_each(check_row)
}

#[test]
fn an_earlier_rule_of_the_group_excludes_the_guarded_rule() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![
        SchRule::new("//e[@a]", &[], &["true()"]),
        SchRule::new("//*[not(*) and not(normalize-space())]", &[], &["true()"]),
    ]]);

    check(
        &schema,
        D9,
        &[
            ok(0, 0, 0, "/r[1]/e[3]", true),
            ok(0, 1, 0, "/r[1]/e[2]", true),
            ok(0, 1, 0, "/r[1]/e[4]", true),
            ok(0, 1, 0, "/r[1]/e[6]", true),
            ok(0, 1, 0, "/r[1]/m[1]/b[1]", true),
            ok(0, 1, 0, "/r[1]/n[1]/o[1]", true),
            ok(0, 1, 0, "/r[1]/n[1]/p[1]/q[1]", true),
        ],
    )
}

#[test]
fn the_guarded_rule_does_not_exclude_a_later_rule_for_other_elements() -> Result<(), Box<dyn Error>>
{
    let schema = schema(vec![vec![
        SchRule::new("//*[not(*) and not(normalize-space())]", &[], &["true()"]),
        SchRule::new("//m", &[], &["true()"]),
    ]]);

    check(
        &schema,
        D9,
        &[
            ok(0, 0, 0, "/r[1]/e[2]", true),
            ok(0, 0, 0, "/r[1]/e[3]", true),
            ok(0, 0, 0, "/r[1]/e[4]", true),
            ok(0, 0, 0, "/r[1]/e[6]", true),
            ok(0, 1, 0, "/r[1]/m[1]", true),
            ok(0, 0, 0, "/r[1]/m[1]/b[1]", true),
            ok(0, 0, 0, "/r[1]/n[1]/o[1]", true),
            ok(0, 0, 0, "/r[1]/n[1]/p[1]/q[1]", true),
        ],
    )
}
