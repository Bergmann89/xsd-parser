//! Hand-written expressions per streamable construct and per trap: every backend gives the
//! expected outcome and `Hybrid` really streams the test (or really falls back).

use std::error::Error;

use super::backend::{check, err, ok, Outcome};
use super::schematron::{SchRule, Schema};

/// The general document of the table.
pub(crate) const D1: &str = r#"<r><l t="a"><v>1</v><v>2</v><c>B</c></l><l t="b"><v>x</v><c>S</c><d/><d/><d/></l><l t="a"><v>3.5</v><k>19</k><k>19.00</k></l><s><l t="a"><v>4</v></l></s><rate>19</rate></r>"#;

/// Nested items for the double-count trap.
const D2: &str = "<r><i><a>1</a><i><a>2</a></i><a>3</a></i></r>";

/// A document, a context, the lets as `(name, value)`, a test, the expected outcomes as
/// `(location, outcome)` and whether `Hybrid` streams the test.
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

/// Runs one row through `check` and asserts whether `Hybrid` streams it.
fn check_row((xml, context, lets, test, expected, streamed): &Row) -> Result<(), Box<dyn Error>> {
    let schema = Schema::new(vec![vec![SchRule::new(context, lets, &[test])]]);
    let expected: Vec<Outcome> = expected
        .iter()
        .map(|(location, outcome)| match outcome {
            Ok(value) => ok(0, 0, 0, location, *value),
            Err(code) => err(0, 0, 0, location, code),
        })
        .collect();
    check(&schema, xml, &expected)?;
    assert_eq!(schema.streamed(0, 0)?, [*streamed], "{test}");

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
        let alone = Schema::new(vec![vec![SchRule::new("/r", &[], &[test])]]);
        check(&alone, D8, &[ok(0, 0, 0, "/r[1]", *expected)])?;
        let beside = Schema::new(vec![vec![SchRule::new("/r", &[], &["count(l) = 3", test])]]);
        check(
            &beside,
            D8,
            &[ok(0, 0, 0, "/r[1]", true), ok(0, 0, 1, "/r[1]", *expected)],
        )?;
    }

    Ok(())
}
