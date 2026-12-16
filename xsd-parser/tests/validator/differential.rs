//! Hand-written expressions per streamable construct and per trap: every backend gives the
//! expected outcome and the accumulators really stream the test (or really falls back).

use std::error::Error;

use crate::utils::validator::{
    backend::{check, Backend, Outcome},
    schematron::{schema, SchRule},
    RESOLVER,
};

/// The general document of the table.
pub(crate) const GENERAL: &str = r#"<r><l t="a"><v>1</v><v>2</v><c>B</c></l><l t="b"><v>x</v><c>S</c><d/><d/><d/></l><l t="a"><v>3.5</v><k>19</k><k>19.00</k></l><s><l t="a"><v>4</v></l></s><rate>19</rate></r>"#;

/// Nested items for the double-count trap.
const NESTED_ITEMS: &str = "<r><i><a>1</a><i><a>2</a></i><a>3</a></i></r>";

/// Values with an empty element, overflowing decimals, a comment and CDATA.
const EDGE_VALUES: &str = "<r><a n=\"1\">1</a><a>2.5</a><a/><b>79228162514264337593543950335</b><b>79228162514264337593543950335</b><b>x</b><c>1<!-- c -->2</c><c><![CDATA[3]]></c></r>";

/// One case: a document, a context, the lets as `(name, value)`, a test, the expected outcomes as
/// `(location, outcome)` and whether the accumulators stream the test.
struct Row {
    xml: &'static str,
    context: &'static str,
    lets: &'static [(&'static str, &'static str)],
    test: &'static str,
    expected: &'static [(&'static str, Result<bool, &'static str>)],
    streamed: bool,
}

impl Row {
    const fn new(
        xml: &'static str,
        context: &'static str,
        lets: &'static [(&'static str, &'static str)],
        test: &'static str,
        expected: &'static [(&'static str, Result<bool, &'static str>)],
        streamed: bool,
    ) -> Self {
        Self {
            xml,
            context,
            lets,
            test,
            expected,
            streamed,
        }
    }

    /// The expected outcomes as the backends report them.
    fn outcomes(&self) -> Vec<Outcome> {
        self.expected
            .iter()
            .map(|(location, outcome)| match outcome {
                Ok(value) => Outcome::ok(0, 0, 0, location, *value),
                Err(code) => Outcome::err(0, 0, 0, location, code),
            })
            .collect()
    }
}

/// Runs every row through `check` and asserts whether the accumulators stream its test.
macro_rules! check_rows {
    ($rows:expr) => {
        for row in $rows {
            let rule = SchRule::new(row.context, row.lets, &[row.test]);
            assert_eq!(rule.streamed(&*RESOLVER)?, [row.streamed], "{}", row.test);
            check(&schema(vec![vec![rule]]), row.xml, &row.outcomes())?;
        }
    };
}

const COUNTS: &[Row] = &[
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(l) = 2 and xs:decimal('x')",
        &[("/r[1]", Ok(false))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(l) = 3 or xs:decimal('x')",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(l) = 2 or xs:decimal('x')",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(following::x) = 0",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(l[1]/v) = 2",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(l[last()]/v) = 1",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count((l, s)) = 4",
        &[("/r[1]", Ok(true))],
        false,
    ),
];

#[test]
fn counts_and_existence() -> Result<(), Box<dyn Error>> {
    check_rows!(COUNTS);

    Ok(())
}

/// Lines of which the first has no `c`, the second an empty and the third a filled one.
const OPTIONAL_C_LINES: &str = "<r><l><v>x</v></l><l><c/></l><l><c>1</c></l></r>";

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
        check(
            &alone,
            OPTIONAL_C_LINES,
            &[Outcome::ok(0, 0, 0, "/r[1]", *expected)],
        )?;
        let beside = schema(vec![vec![SchRule::new("/r", &[], &["count(l) = 3", test])]]);
        check(
            &beside,
            OPTIONAL_C_LINES,
            &[
                Outcome::ok(0, 0, 0, "/r[1]", true),
                Outcome::ok(0, 0, 1, "/r[1]", *expected),
            ],
        )?;
    }

    Ok(())
}

const VALUES: &[Row] = &[
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "sum(a)",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "count(a) = 3",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "sum(a/@n) = 1",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // the value stage (cast of 'x') wins over the earlier overflow of the fold
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "sum(b/xs:decimal(.)) > 0",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "sum(c) = 15",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "sum(x) instance of xs:integer",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "sum(x) = 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "avg(c) = 7.5",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "empty(avg(x))",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "max(c) = 12",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "min(c/string(.)) = '12'",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "max(a/(if (@n) then xs:decimal(.) else string(.)))",
        &[("/r[1]", Err("FORG0006"))],
        true,
    ),
    // a string is no number: FORG0006 from the fold, not from the cast
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "sum(a/(if (@n) then xs:decimal(.) else string(.)))",
        &[("/r[1]", Err("FORG0006"))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "count(distinct-values(c)) = 2",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "sum(distinct-values(c)) = 15",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(distinct-values(l/@t)) = 2",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "sum(l/v) = 6.5",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    // mix check before NaN: a string and a NaN are FORG0006, not NaN
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "max(c/(if (. = '3') then number('x') else string(.))) = 1",
        &[("/r[1]", Err("FORG0006"))],
        true,
    ),
    // nested matches of the same step count and sum once
    Row::new(
        NESTED_ITEMS,
        "/r",
        &[],
        "sum(//i//a) = 6",
        &[("/r[1]", Ok(true))],
        true,
    ),
];

#[test]
fn value_aggregates() -> Result<(), Box<dyn Error>> {
    check_rows!(VALUES);

    Ok(())
}

const FILTERS: &[Row] = &[
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(l[@t = 'a']) = 2",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(//l[@t = 'a']) = 3",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // the filtered-out line with 'x' contributes nothing, not even its error
    Row::new(
        GENERAL,
        "/r",
        &[],
        "sum(l[@t = 'a']/v) = 6.5",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "sum(l[@t = 'b']/v)",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(l[count(d) > 2]) = 1",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(l[c = 'B' or k = 19]) = 2",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(l[xs:integer(k) = 19])",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    // a filter error of the third line wins over the value errors of the first two
    Row::new(
        GENERAL,
        "/r",
        &[],
        "sum(l[not(xs:integer(k) = 0)]/xs:decimal(c))",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(l[position() = 2]/v) = 1",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(//d[last() = 3]) = 3",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        EDGE_VALUES,
        "/r",
        &[],
        "sum(b[position() < 3]/xs:decimal(.))",
        &[("/r[1]", Err("FOAR0002"))],
        false,
    ),
    // a predicate on nested candidates: every nested item counts for the instances above it
    Row::new(
        NESTED_ITEMS,
        "/r",
        &[],
        "count(//i[count(a) = 1]) = 1",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        NESTED_ITEMS,
        "/r",
        &[],
        "sum(//i[a = '1']//a) = 6",
        &[("/r[1]", Ok(true))],
        false,
    ),
];

#[test]
fn filtered_paths() -> Result<(), Box<dyn Error>> {
    check_rows!(FILTERS);

    Ok(())
}

#[test]
fn a_predicate_over_a_large_subtree_keeps_no_detail() -> Result<(), Box<dyn Error>> {
    let xml = format!("<r><i>{}</i><i><d/></i></r>", "<d/>".repeat(1000));
    let schema = schema(vec![vec![SchRule::new(
        "/r",
        &[],
        &["count(i[count(.//d) > 100]) = 1"],
    )]]);

    check(&schema, &xml, &[Outcome::ok(0, 0, 0, "/r[1]", true)])?;
    let accumulators = Backend::Accumulators
        .peak_nodes(&schema, &xml)?
        .ok_or("no peak")?;
    assert_eq!(accumulators, 4);

    Ok(())
}

/// Rates and lines keyed by their rate, without and with a non-numeric key.
const RATED_LINES: &str = "<r><rate>19</rate><rate>7</rate><l><k>19</k><v>10</v></l><l><k>19.00</k><v>5</v></l><l><k>7</k><k>7</k><v>1</v></l></r>";
const RATED_LINES_TEXT_KEY: &str = "<r><rate>19</rate><rate>7</rate><l><k>19</k><v>10</v></l><l><k>19.00</k><v>5</v></l><l><k>7</k><k>7</k><v>1</v></l><l><k>x</k><v>100</v></l></r>";

const KEYED: &[Row] = &[
    // untyped against untyped compares strings: 19 matches only "19"
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "every $r in rate satisfies sum(l[k = $r]/v) > 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "some $r in rate satisfies sum(l[k = $r]/v) = 15",
        &[("/r[1]", Ok(false))],
        true,
    ),
    // a numeric lookup matches "19" and "19.00"; the line with two 7 keys counts once
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "every $r in rate satisfies sum(l[k = xs:decimal($r)]/v) >= 15",
        &[("/r[1]", Ok(false))],
        true,
    ),
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "every $r in rate[. = '7'] satisfies sum(l[k = xs:decimal($r)]/v) = 1",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "some $r in rate satisfies sum(l[xs:decimal($r) = k]/v) = 15",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // NaN never matches
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "every $r in rate satisfies count(l[k = number($r) * 0 div 0]) = 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // a key that is no number fails a numeric lookup, not a string lookup
    Row::new(
        RATED_LINES_TEXT_KEY,
        "/r",
        &[],
        "every $r in rate satisfies sum(l[k = xs:decimal($r)]/v) >= 0",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    Row::new(
        RATED_LINES_TEXT_KEY,
        "/r",
        &[],
        "every $r in rate satisfies sum(l[k = $r]/v) > 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // the key of the first line decides the numeric lookup before the failing line
    Row::new(
        RATED_LINES_TEXT_KEY,
        "/r",
        &[],
        "some $r in rate[. = '19'] satisfies exists(l[k = xs:decimal($r)])",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    // no line, no comparison, no error of the lookup value
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "every $r in rate satisfies count(m[k = xs:decimal('x')]) = 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "every $r in rate satisfies count(m[k = xs:decimal($r)]) = 0",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "every $r in rate satisfies count(l[k = xs:decimal(concat($r, 'x'))]) = 0",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    // eq needs a single key per line
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "every $r in rate satisfies count(l[k eq $r]) >= 1",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "every $r in rate satisfies count(l[k eq xs:string($r)]) >= 1",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    Row::new(
        RATED_LINES_TEXT_KEY,
        "/r",
        &[],
        "some $r in rate satisfies count(l[k eq 'x']) = 1",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    // a lookup value that depends on the line falls back
    Row::new(
        RATED_LINES,
        "/r",
        &[],
        "every $r in rate satisfies sum(l[k = ../rate[1]]/v) > 0",
        &[("/r[1]", Ok(true))],
        false,
    ),
];

#[test]
fn keyed_lookups() -> Result<(), Box<dyn Error>> {
    check_rows!(KEYED);

    Ok(())
}

/// Lines with a category, typed and multi-step keys and an amount, as in the Factur-X rates.
const CATEGORY_LINES: &str = "<r><rate>19</rate><rate>7</rate><l><f>S</f><t><p>19</p></t><a>10</a></l><l><f>S</f><t><p>19.00</p></t><a>5</a></l><l><f>X</f><t><p>19</p></t><a>100</a></l><l><f>S</f><t><p>7</p></t><t><p>7.0</p></t><a>1</a></l></r>";
/// [`CATEGORY_LINES`] with a line whose key is no number.
const CATEGORY_LINES_TEXT_KEY: &str = "<r><rate>19</rate><rate>7</rate><l><f>S</f><t><p>19</p></t><a>10</a></l><l><f>S</f><t><p>19.00</p></t><a>5</a></l><l><f>X</f><t><p>19</p></t><a>100</a></l><l><f>S</f><t><p>7</p></t><t><p>7.0</p></t><a>1</a></l><l><f>S</f><t><p>x</p></t><a>1</a></l></r>";
/// [`CATEGORY_LINES`] with a line whose key is no number but whose first conjunct is false.
const CATEGORY_LINES_TEXT_KEY_FALSE_FIRST: &str = "<r><rate>19</rate><rate>7</rate><l><f>S</f><t><p>19</p></t><a>10</a></l><l><f>S</f><t><p>19.00</p></t><a>5</a></l><l><f>X</f><t><p>19</p></t><a>100</a></l><l><f>S</f><t><p>7</p></t><t><p>7.0</p></t><a>1</a></l><l><f>X</f><t><p>x</p></t><a>1</a></l></r>";
/// A rate that is no number, with a line that passes the first conjunct.
const TEXT_RATE_PASSING_LINE: &str = "<r><rate>x</rate><l><f>S</f><t><p>1</p></t><a>1</a></l></r>";
/// A rate that is no number, with a line that fails the first conjunct.
const TEXT_RATE_FAILING_LINE: &str = "<r><rate>x</rate><l><f>X</f><t><p>1</p></t><a>1</a></l></r>";
/// A rate nothing matches and a rate one line matches.
const MATCHED_AND_UNMATCHED_RATE: &str =
    "<r><rate>3</rate><rate>19</rate><l><f>S</f><t><p>19</p></t><a>1</a></l></r>";

const KEYED_CONJUNCTS: &[Row] = &[
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) = 15", &[("/r[1]", Ok(true))], true),
    // a line with the key 7 twice counts once
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate[. = '7'] satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) = 1", &[("/r[1]", Ok(true))], true),
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) = 15", &[("/r[1]", Ok(false))], true),
    // the key first, in the middle and with the lookup value on the left
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[t/xs:decimal(p) = $r and f = 'S']/a) = 15", &[("/r[1]", Ok(true))], true),
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r and a > 7]/a) = 10", &[("/r[1]", Ok(true))], true),
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[f = 'S' and $r = t/xs:decimal(p)]/a) = 15", &[("/r[1]", Ok(true))], true),
    // 19 and "19.00" are the same decimal, and 7 and 7.0 the same double
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[t/xs:decimal(p) = xs:decimal(concat($r, '.00'))]/a) = 115", &[("/r[1]", Ok(true))], true),
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate[. = '7'] satisfies sum(l[t/xs:double(p) = $r]/a) = 1", &[("/r[1]", Ok(true))], true),
    // untyped keys of a multi-step path are compared as strings
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[t/p = $r]/a) = 110", &[("/r[1]", Ok(true))], true),
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate satisfies sum(l[t/xs:decimal(p) = string($r)]/a) = 0", &[("/r[1]", Err("XPTY0004"))], true),
    // a key that is no number, behind a true and behind a false conjunct
    Row::new(CATEGORY_LINES_TEXT_KEY, "/r", &[], "every $r in rate satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) > 0", &[("/r[1]", Err("FORG0001"))], true),
    Row::new(CATEGORY_LINES_TEXT_KEY_FALSE_FIRST, "/r", &[], "every $r in rate satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) > 0", &[("/r[1]", Ok(true))], true),
    // a rate that is no number fails only if a candidate is compared
    Row::new(TEXT_RATE_PASSING_LINE, "/r", &[], "every $r in rate satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) = 0", &[("/r[1]", Err("FORG0001"))], true),
    Row::new(TEXT_RATE_FAILING_LINE, "/r", &[], "every $r in rate satisfies sum(l[f = 'S' and t/xs:decimal(p) = $r]/a) = 0", &[("/r[1]", Ok(true))], true),
    // an error of a conjunct before the false one wins, after it is masked
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate satisfies sum(l[xs:decimal(f) > 0 and f = 'Q' and t/xs:decimal(p) = $r]/a) = 0", &[("/r[1]", Err("FORG0001"))], true),
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate satisfies sum(l[f = 'Q' and xs:decimal(f) > 0 and t/xs:decimal(p) = $r]/a) = 0", &[("/r[1]", Ok(true))], true),
    // an error of a conjunct after the key only counts for the rates the key matches
    Row::new(MATCHED_AND_UNMATCHED_RATE, "/r", &[], "every $r in rate[. = '3'] satisfies sum(l[t/xs:decimal(p) = $r and xs:decimal(f) > 0]/a) = 0", &[("/r[1]", Ok(true))], true),
    Row::new(MATCHED_AND_UNMATCHED_RATE, "/r", &[], "every $r in rate[. = '19'] satisfies sum(l[t/xs:decimal(p) = $r and xs:decimal(f) > 0]/a) = 0", &[("/r[1]", Err("FORG0001"))], true),
    // a typed key of a value comparison stays on the projection
    Row::new(CATEGORY_LINES, "/r", &[], "every $r in rate[. = '19'] satisfies count(l[xs:decimal(a) eq xs:decimal($r)]) = 0", &[("/r[1]", Ok(true))], false),
];

#[test]
fn keyed_conjuncts_and_typed_keys() -> Result<(), Box<dyn Error>> {
    check_rows!(KEYED_CONJUNCTS);

    Ok(())
}

const COMPARISONS: &[Row] = &[
    Row::new(
        GENERAL,
        "/r",
        &[],
        "//c = 'B'",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "//c = ('X', 'S')",
        &[("/r[1]", Ok(true))],
        true,
    ),
    // the error before the first decisive pair wins, after it it is masked
    Row::new(
        GENERAL,
        "/r",
        &[],
        "l/v = 3.5",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    Row::new(GENERAL, "/r", &[], "l/v = 2", &[("/r[1]", Ok(true))], true),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "s/l/v eq '4'",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "s/l/v eq 4",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "l/v eq '1'",
        &[("/r[1]", Err("XPTY0004"))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "some $x in l/v satisfies $x = 2",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "every $x in l/v satisfies $x > 0",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "every $x in //d satisfies empty($x/*)",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "sum(for $x in l/v return 1) = 4",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "sum(for $x in l return count($x/v)) = 4",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        NESTED_ITEMS,
        "/r",
        &[],
        "count(.//a | i/a) = 3",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[("n", "l")],
        "count($n) = 3",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[("e", "xs:integer('x')")],
        "count(l) = 3",
        &[("/r[1]", Err("FORG0001"))],
        true,
    ),
    // a later let that reads the first one keeps it evaluated
    Row::new(
        GENERAL,
        "/r",
        &[("n", "l"), ("m", "count($n)")],
        "$m = 3",
        &[("/r[1]", Ok(true))],
        false,
    ),
    // errors behind and/or are masked, after a decisive item of some/every too
    Row::new(
        GENERAL,
        "/r",
        &[],
        "some $x in l/v satisfies $x = 1 or $x = 'z'",
        &[("/r[1]", Ok(true))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "every $x in l/v satisfies $x < 0 and $x = 'z'",
        &[("/r[1]", Ok(false))],
        true,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "false() and l/v = 3.5",
        &[("/r[1]", Ok(false))],
        true,
    ),
    // attribute predicates against a variable: string, untyped, empty, mixed and `!=`
    Row::new(
        GENERAL,
        "/r",
        &[("v", "'a'")],
        "count(l[@t = $v]) = 2",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[("v", "s/l/@t")],
        "count(l[@t = $v]) = 2",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[("v", "()")],
        "count(l[@t = $v]) = 0",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[("v", "('a', 1)")],
        "count(l[@t = $v]) = 2",
        &[("/r[1]", Err("FORG0001"))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[("v", "('a', 'b')")],
        "count(l[@t != $v]) = 3",
        &[("/r[1]", Ok(true))],
        false,
    ),
    // a let of the name of an enclosing variable is a value, not one item
    Row::new(
        GENERAL,
        "/r",
        &[],
        "(every $x in (1, 2) satisfies (let $x := distinct-values(l/@t) return count(l[@t = $x])) = 3)",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "(some $x in (1, 2) satisfies (let $x := distinct-values(l/@t) return count(l[@t = $x])) = 3)",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(for $x in (1, 2) return (let $x := distinct-values(l/@t) return count(l[@t = $x]))) = 2",
        &[("/r[1]", Ok(true))],
        false,
    ),
    // fallbacks
    Row::new(
        GENERAL,
        "/r",
        &[],
        "l/v = //k",
        &[("/r[1]", Ok(false))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "('S', 'X') = //c",
        &[("/r[1]", Ok(true))],
        false,
    ),
];

#[test]
fn comparisons_quantifiers_unions_and_lets() -> Result<(), Box<dyn Error>> {
    check_rows!(COMPARISONS);

    Ok(())
}

/// A line without a value, a line with an empty attribute and two lines.
const EMPTY_C_LINE: &str = "<r><l><c/></l></r>";
const EMPTY_ATTRIBUTE_LINE: &str = "<r><l a=\"\"/></r>";
const TEXT_VALUE_LINE: &str = "<r><l><v>x</v></l></r>";
const TWO_EMPTY_C_LINES: &str = "<r><l><c/></l><l><c/></l></r>";

/// Atomic path tails have no node-existence boolean value, so they stay on the projection.
const ATOMIC_TAILS: &[Row] = &[
    Row::new(
        EMPTY_C_LINE,
        "/r",
        &[],
        "l/string(c)",
        &[("/r[1]", Ok(false))],
        false,
    ),
    Row::new(
        TEXT_VALUE_LINE,
        "/r",
        &[],
        "l/number(v)",
        &[("/r[1]", Ok(false))],
        false,
    ),
    Row::new(
        EMPTY_ATTRIBUTE_LINE,
        "/r",
        &[],
        "l/@a/string()",
        &[("/r[1]", Ok(false))],
        false,
    ),
    Row::new(
        TWO_EMPTY_C_LINES,
        "/r",
        &[],
        "l/string(c)",
        &[("/r[1]", Err("FORG0006"))],
        false,
    ),
    Row::new(
        TWO_EMPTY_C_LINES,
        "/r",
        &[],
        "not(l/string(c))",
        &[("/r[1]", Err("FORG0006"))],
        false,
    ),
    Row::new(
        TWO_EMPTY_C_LINES,
        "/r",
        &[],
        "if (l/string(c)) then 1 else 0 = 1",
        &[("/r[1]", Err("FORG0006"))],
        false,
    ),
    Row::new(
        TWO_EMPTY_C_LINES,
        "/r",
        &[],
        "l/(c = '1')",
        &[("/r[1]", Err("FORG0006"))],
        false,
    ),
    Row::new(
        EMPTY_C_LINE,
        "/r",
        &[],
        "l/@a",
        &[("/r[1]", Ok(false))],
        true,
    ),
];

#[test]
fn atomic_path_tails_in_boolean_positions() -> Result<(), Box<dyn Error>> {
    check_rows!(ATOMIC_TAILS);

    Ok(())
}

const REGEX: &[Row] = &[
    Row::new(
        GENERAL,
        "/r",
        &[],
        "matches(l[1]/c, '^B$')",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "matches(l[1]/@t, 'b')",
        &[("/r[1]", Ok(false))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "replace(l[2]/c, 'S', 'X') = 'X'",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "count(tokenize(l[1]/c, 'B')) = 2",
        &[("/r[1]", Ok(true))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "matches(l[1]/c, l[2]/c)",
        &[("/r[1]", Ok(false))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "matches(l[1]/c, concat('(', 'x'))",
        &[("/r[1]", Err("FORX0002"))],
        false,
    ),
    Row::new(
        GENERAL,
        "/r",
        &[],
        "matches(l/v, 'x')",
        &[("/r[1]", Err("XPTY0004"))],
        false,
    ),
    // a streamed count next to a regex call on the same line
    Row::new(
        GENERAL,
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
    check_rows!(REGEX);

    Ok(())
}

/// Leaves with text, empty ones, an attribute only, whitespace, CDATA and a comment only, mixed
/// content, text around a comment and nested empty elements.
const TEXT_SHAPES: &str = r#"<r><e>t</e><e/><e a="1"/><e> </e><e><![CDATA[x]]></e><e><!-- c --></e><m>x<b/>y</m><e>a<!--c-->b</e><n><o/><p><q/></p></n></r>"#;

/// The leaves of [`TEXT_SHAPES`] whose string value is empty.
const EMPTY_LEAVES: &[(&str, Result<bool, &str>)] = &[
    ("/r[1]/e[2]", Ok(true)),
    ("/r[1]/e[3]", Ok(true)),
    ("/r[1]/e[4]", Ok(true)),
    ("/r[1]/e[6]", Ok(true)),
    ("/r[1]/m[1]/b[1]", Ok(true)),
    ("/r[1]/n[1]/o[1]", Ok(true)),
    ("/r[1]/n[1]/p[1]/q[1]", Ok(true)),
];

/// The leaves `e` of [`TEXT_SHAPES`].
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
    Row::new(
        TEXT_SHAPES,
        "//*[not(*) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[not(normalize-space()) and not(*)]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[not(*)][not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[not(child::*) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[not(./*) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[not(element()) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[empty(*) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[not(exists(*)) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[count(*) = 0 and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[0 eq count(*) and not(normalize-space())]",
        &[],
        "true()",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[not(*) and not(normalize-space())]",
        &[],
        "name() != ''",
        EMPTY_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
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
    Row::new(
        TEXT_SHAPES,
        "//*[not(*) and @a]",
        &[],
        "true()",
        &[("/r[1]/e[3]", Ok(true))],
        false,
    ),
    Row::new(
        TEXT_SHAPES,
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
    Row::new(
        TEXT_SHAPES,
        "//*[not(*) and ../e = 't']",
        &[],
        "true()",
        E_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[not(*) and name() = 'e']",
        &[],
        "true()",
        E_LEAVES,
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//n/*[not(*)]",
        &[],
        "true()",
        &[("/r[1]/n[1]/o[1]", Ok(true))],
        false,
    ),
    Row::new(
        TEXT_SHAPES,
        "//*[not(*) and .//b]",
        &[],
        "true()",
        &[],
        false,
    ),
    Row::new(
        TEXT_SHAPES,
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
    Row::new(
        TEXT_SHAPES,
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
    Row::new(
        TEXT_SHAPES,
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
    check_rows!(LEAF_GUARDED);

    Ok(())
}

#[test]
fn an_earlier_rule_of_the_group_excludes_the_guarded_rule() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![
        SchRule::new("//e[@a]", &[], &["true()"]),
        SchRule::new("//*[not(*) and not(normalize-space())]", &[], &["true()"]),
    ]]);

    check(
        &schema,
        TEXT_SHAPES,
        &[
            Outcome::ok(0, 0, 0, "/r[1]/e[3]", true),
            Outcome::ok(0, 1, 0, "/r[1]/e[2]", true),
            Outcome::ok(0, 1, 0, "/r[1]/e[4]", true),
            Outcome::ok(0, 1, 0, "/r[1]/e[6]", true),
            Outcome::ok(0, 1, 0, "/r[1]/m[1]/b[1]", true),
            Outcome::ok(0, 1, 0, "/r[1]/n[1]/o[1]", true),
            Outcome::ok(0, 1, 0, "/r[1]/n[1]/p[1]/q[1]", true),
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
        TEXT_SHAPES,
        &[
            Outcome::ok(0, 0, 0, "/r[1]/e[2]", true),
            Outcome::ok(0, 0, 0, "/r[1]/e[3]", true),
            Outcome::ok(0, 0, 0, "/r[1]/e[4]", true),
            Outcome::ok(0, 0, 0, "/r[1]/e[6]", true),
            Outcome::ok(0, 1, 0, "/r[1]/m[1]", true),
            Outcome::ok(0, 0, 0, "/r[1]/m[1]/b[1]", true),
            Outcome::ok(0, 0, 0, "/r[1]/n[1]/o[1]", true),
            Outcome::ok(0, 0, 0, "/r[1]/n[1]/p[1]/q[1]", true),
        ],
    )
}
