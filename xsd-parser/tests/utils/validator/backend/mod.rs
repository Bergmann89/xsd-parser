//! One harness for rule results: every backend runs the same rules on the same document and has
//! to give the same expected outcomes. Outcomes are sorted by `(rule, location, test)`, errors are
//! compared by their code.

use std::error::Error;
#[cfg(not(feature = "update-expectations"))]
use std::fs::read_to_string;
#[cfg(feature = "update-expectations")]
use std::fs::{create_dir_all, write};
use std::path::{Path, PathBuf};

use xsd_parser::models::schema::sch::Schema;
use xsd_parser_types::quick_xml::validator::RuleId;

use super::{sort, RESOLVER};

pub(crate) mod accumulators;
pub(crate) mod oracle;
pub(crate) mod projection;

/// One result: rule, test, location and outcome with the error reduced to its code.
pub(crate) type Outcome = (RuleId, usize, String, Result<bool, String>);

/// A way to evaluate rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Backend {
    /// The full tree, the reference.
    Oracle,
    /// The rule stream on the projected tree.
    Projection,
    /// The rule stream with the streamable parts computed on the fly.
    Accumulators,
}

/// Every backend `check` runs.
pub(crate) const BACKENDS: [Backend; 3] =
    [Backend::Oracle, Backend::Projection, Backend::Accumulators];

impl Backend {
    /// The sorted outcomes of `schema` on `xml`.
    pub(crate) fn run(self, schema: &Schema, xml: &str) -> Result<Vec<Outcome>, Box<dyn Error>> {
        let mut results = match self {
            Self::Oracle => oracle::run(schema, xml, &RESOLVER)?,
            Self::Projection => projection::run(schema, xml, &RESOLVER)?,
            Self::Accumulators => accumulators::run(schema, xml, &RESOLVER)?,
        };
        sort(&mut results);

        Ok(results
            .into_iter()
            .map(|(id, test, location, outcome)| {
                (
                    id,
                    test,
                    location,
                    outcome.map_err(|error| error.code.to_owned()),
                )
            })
            .collect())
    }

    /// The peak of the projected tree, `None` for the oracle.
    pub(crate) fn peak_nodes(
        self,
        schema: &Schema,
        xml: &str,
    ) -> Result<Option<usize>, Box<dyn Error>> {
        Ok(match self {
            Self::Oracle => None,
            Self::Projection => Some(projection::peak_nodes(schema, xml, &RESOLVER)?),
            Self::Accumulators => Some(accumulators::peak_nodes(schema, xml, &RESOLVER)?),
        })
    }
}

/// Runs every backend and compares its outcomes with `expected`, in any order.
pub(crate) fn check(
    schema: &Schema,
    xml: &str,
    expected: &[Outcome],
) -> Result<(), Box<dyn Error>> {
    check_labeled(schema, xml, expected, "")
}

/// Like [`check`], the `label` is part of the assertion message.
pub(crate) fn check_labeled(
    schema: &Schema,
    xml: &str,
    expected: &[Outcome],
    label: &str,
) -> Result<(), Box<dyn Error>> {
    let mut expected = expected.to_vec();
    expected.sort_by(|a, b| (a.0, &a.2, a.1).cmp(&(b.0, &b.2, b.1)));
    for backend in BACKENDS {
        assert_eq!(
            backend.run(schema, xml)?,
            expected,
            "backend {backend:?} {label}"
        );
    }

    Ok(())
}

/// A successful outcome of test `test` of rule `rule` in group `group` at `location`.
pub(crate) fn ok(group: usize, rule: usize, test: usize, location: &str, value: bool) -> Outcome {
    (RuleId { group, rule }, test, location.to_owned(), Ok(value))
}

/// A failed outcome with the error code `code`.
pub(crate) fn err(group: usize, rule: usize, test: usize, location: &str, code: &str) -> Outcome {
    (
        RuleId { group, rule },
        test,
        location.to_owned(),
        Err(code.to_owned()),
    )
}

/// Compares every backend with the snapshot `name`; with the `update-expectations` feature it
/// writes the oracle's outcomes to the snapshot first. One line per outcome:
/// `group rule test location outcome`, outcome `true`, `false` or `error:CODE`.
pub(crate) fn check_snapshot(schema: &Schema, xml: &str, name: &str) -> Result<(), Box<dyn Error>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/validator/expected")
        .join(format!("{name}.txt"));
    let expected = snapshot(schema, xml, &path)?;
    assert!(!expected.is_empty(), "empty snapshot {name}");

    check_labeled(schema, xml, &expected, &format!("on {name}"))
}

#[cfg(feature = "update-expectations")]
fn snapshot(schema: &Schema, xml: &str, path: &Path) -> Result<Vec<Outcome>, Box<dyn Error>> {
    let outcomes = Backend::Oracle.run(schema, xml)?;
    if let Some(parent) = path.parent() {
        create_dir_all(parent)?;
    }
    write(path, outcomes.iter().map(render).collect::<String>())?;

    Ok(outcomes)
}

#[cfg(not(feature = "update-expectations"))]
fn snapshot(_schema: &Schema, _xml: &str, path: &Path) -> Result<Vec<Outcome>, Box<dyn Error>> {
    parse(&read_to_string(path)?)
}

#[cfg(feature = "update-expectations")]
fn render((id, test, location, outcome): &Outcome) -> String {
    let outcome = match outcome {
        Ok(value) => value.to_string(),
        Err(code) => format!("error:{code}"),
    };

    format!("{} {} {test} {location} {outcome}\n", id.group, id.rule)
}

#[cfg(not(feature = "update-expectations"))]
fn parse(text: &str) -> Result<Vec<Outcome>, Box<dyn Error>> {
    text.lines()
        .map(|line| {
            let fields: Vec<&str> = line.split(' ').collect();
            let [group, rule, test, location, outcome] = fields.as_slice() else {
                return Err(format!("malformed snapshot line `{line}`").into());
            };
            let outcome = match *outcome {
                "true" => Ok(true),
                "false" => Ok(false),
                other => Err(other
                    .strip_prefix("error:")
                    .ok_or("unknown outcome")?
                    .to_owned()),
            };

            Ok((
                RuleId {
                    group: group.parse()?,
                    rule: rule.parse()?,
                },
                test.parse()?,
                (*location).to_owned(),
                outcome,
            ))
        })
        .collect()
}
