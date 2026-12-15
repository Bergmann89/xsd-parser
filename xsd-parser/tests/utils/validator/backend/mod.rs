//! One harness for rule results: every backend runs the same rules on the same document and has
//! to give the same expected outcomes. Outcomes are sorted by `(rule, location, test)`, errors are
//! compared by their code.

use std::error::Error;
use std::fs::read_to_string;
use std::path::{Path, PathBuf};

use xsd_parser::models::meta::SchematronMeta;
use xsd_parser_types::quick_xml::validator::{Finding, FindingKind, Resolver, RuleId, RuleSet};

use super::{feed, peak_nodes, run_with, sort, OracleResolver, RESOLVER};

#[cfg(feature = "update-expectations")]
use std::fs::{create_dir_all, write};

pub(crate) mod oracle;

/// One result: rule, test, location and outcome with the error reduced to its code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Outcome {
    pub(crate) id: RuleId,
    pub(crate) test: usize,
    pub(crate) location: String,
    pub(crate) result: Result<bool, String>,
}

impl Outcome {
    /// A successful outcome of test `test` of rule `rule` in group `group` at `location`.
    pub(crate) fn ok(group: usize, rule: usize, test: usize, location: &str, value: bool) -> Self {
        Self {
            id: RuleId { group, rule },
            test,
            location: location.to_owned(),
            result: Ok(value),
        }
    }

    /// A failed outcome with the error code `code`.
    pub(crate) fn err(group: usize, rule: usize, test: usize, location: &str, code: &str) -> Self {
        Self {
            id: RuleId { group, rule },
            test,
            location: location.to_owned(),
            result: Err(code.to_owned()),
        }
    }
}

/// The `document()` of a run: `stream` for the rule streams, `oracle` for the reference. Both have
/// to serve the same files.
#[derive(Clone, Copy)]
pub(crate) struct Documents<'r> {
    pub(crate) stream: &'r Resolver,
    pub(crate) oracle: &'r OracleResolver,
}

impl Documents<'static> {
    /// The hand-written code lists, the same for every `document()` argument.
    pub(crate) fn hand_written() -> Self {
        Self {
            stream: &*RESOLVER,
            oracle: &*RESOLVER,
        }
    }
}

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
    /// The sorted outcomes of `meta` on `xml` with the hand-written code lists.
    pub(crate) fn run(
        self,
        meta: &SchematronMeta,
        xml: &str,
    ) -> Result<Vec<Outcome>, Box<dyn Error>> {
        self.run_with(meta, xml, Documents::hand_written())
    }

    /// The sorted outcomes of `meta` on `xml`.
    pub(crate) fn run_with(
        self,
        meta: &SchematronMeta,
        xml: &str,
        documents: Documents<'_>,
    ) -> Result<Vec<Outcome>, Box<dyn Error>> {
        let mut results = match self {
            Self::Oracle => oracle::run(meta, xml, documents.oracle)?,
            Self::Projection | Self::Accumulators => {
                let set = meta.rule_set(documents.stream, self == Self::Accumulators, None)?;

                run_with(&set, Some(documents.stream), xml)?
            }
        };

        sort(&mut results);

        Ok(results
            .into_iter()
            .map(|(id, test, location, outcome)| Outcome {
                id,
                test,
                location,
                result: outcome.map_err(|error| error.code.to_owned()),
            })
            .collect())
    }

    /// The peak of the projected tree with the hand-written code lists, `None` for the oracle.
    pub(crate) fn peak_nodes(
        self,
        meta: &SchematronMeta,
        xml: &str,
    ) -> Result<Option<usize>, Box<dyn Error>> {
        self.peak_nodes_with(meta, xml, Documents::hand_written())
    }

    /// The peak of the projected tree, `None` for the oracle.
    pub(crate) fn peak_nodes_with(
        self,
        meta: &SchematronMeta,
        xml: &str,
        documents: Documents<'_>,
    ) -> Result<Option<usize>, Box<dyn Error>> {
        if self == Self::Oracle {
            return Ok(None);
        }

        let set = meta.rule_set(documents.stream, self == Self::Accumulators, None)?;

        Ok(Some(peak_nodes(&set, Some(documents.stream), xml)?))
    }
}

/// Runs every backend and compares its outcomes with `expected`, in any order.
pub(crate) fn check(
    meta: &SchematronMeta,
    xml: &str,
    expected: &[Outcome],
) -> Result<(), Box<dyn Error>> {
    check_labeled(meta, xml, expected, "", Documents::hand_written())
}

/// Like [`check`], the `label` is part of the assertion message.
pub(crate) fn check_labeled(
    meta: &SchematronMeta,
    xml: &str,
    expected: &[Outcome],
    label: &str,
    documents: Documents<'_>,
) -> Result<(), Box<dyn Error>> {
    let mut expected = expected.to_vec();
    expected.sort_by(|a, b| (a.id, &a.location, a.test).cmp(&(b.id, &b.location, b.test)));
    for backend in BACKENDS {
        assert_eq!(
            backend.run_with(meta, xml, documents)?,
            expected,
            "backend {backend:?} {label}"
        );
    }

    Ok(())
}

/// Compares every backend with the snapshot `name`; with the `update-expectations` feature it
/// writes the oracle's outcomes to the snapshot first. One line per outcome:
/// `group rule test location outcome`, outcome `true`, `false` or `error:CODE`.
pub(crate) fn check_snapshot(
    meta: &SchematronMeta,
    xml: &str,
    name: &str,
    documents: Documents<'_>,
) -> Result<(), Box<dyn Error>> {
    let path = snapshot_path(name);
    let expected = snapshot(meta, xml, &path, documents)?;
    assert!(!expected.is_empty(), "empty snapshot {name}");

    check_labeled(meta, xml, &expected, &format!("on {name}"), documents)
}

/// The snapshot file `name` of the validator tests.
fn snapshot_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/validator/expected")
        .join(format!("{name}.txt"))
}

/// Writes `text` to the snapshot file at `path`.
#[cfg(feature = "update-expectations")]
fn write_snapshot(path: &Path, text: &str) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        create_dir_all(parent)?;
    }

    write(path, text)?;

    Ok(())
}

#[cfg(feature = "update-expectations")]
fn snapshot(
    meta: &SchematronMeta,
    xml: &str,
    path: &Path,
    documents: Documents<'_>,
) -> Result<Vec<Outcome>, Box<dyn Error>> {
    let outcomes = Backend::Oracle.run_with(meta, xml, documents)?;
    write_snapshot(path, &outcomes.iter().map(render).collect::<String>())?;

    Ok(outcomes)
}

#[cfg(not(feature = "update-expectations"))]
fn snapshot(
    _meta: &SchematronMeta,
    _xml: &str,
    path: &Path,
    _documents: Documents<'_>,
) -> Result<Vec<Outcome>, Box<dyn Error>> {
    parse(&read_to_string(path)?)
}

#[cfg(feature = "update-expectations")]
fn render(outcome: &Outcome) -> String {
    let Outcome {
        id,
        test,
        location,
        result,
    } = outcome;
    let outcome = match result {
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

            Ok(Outcome {
                id: RuleId {
                    group: group.parse()?,
                    rule: rule.parse()?,
                },
                test: test.parse()?,
                location: (*location).to_owned(),
                result: outcome,
            })
        })
        .collect()
}

/// The findings of `set` on `xml`.
pub(crate) fn findings(
    set: &RuleSet,
    resolver: &Resolver,
    xml: &str,
) -> Result<Vec<Finding>, Box<dyn Error>> {
    Ok(feed(set, Some(resolver), Vec::new(), xml)?.finish()?)
}

/// Compares the findings of every backend with the findings snapshot `name`; with the
/// `update-expectations` feature it writes the findings of the projection to the snapshot first.
/// One sorted line per finding: `<id|-> <flag|-> <path> <message>`, a test that failed as
/// `<id|-> Err <path> <error code>`, the path of an element of another document starts with
/// `[<uri>] `.
///
/// The oracle has no messages, so it is held to the outcomes of the projection instead.
pub(crate) fn check_findings_snapshot(
    meta: &SchematronMeta,
    xml: &str,
    name: &str,
    documents: Documents<'_>,
) -> Result<(), Box<dyn Error>> {
    let path = snapshot_path(name);
    let projection = finding_lines(meta, xml, documents, false)?;
    #[cfg(feature = "update-expectations")]
    write_snapshot(
        &path,
        &projection
            .iter()
            .flat_map(|line| [line.as_str(), "\n"])
            .collect::<String>(),
    )?;
    let expected = read_to_string(&path)?;
    let expected: Vec<_> = expected.lines().map(str::to_owned).collect();

    assert_eq!(projection, expected, "projection on {name}");
    assert_eq!(
        finding_lines(meta, xml, documents, true)?,
        expected,
        "accumulators on {name}"
    );

    check_oracle(meta, xml, name, documents)
}

/// Asserts that no test of `meta` fires on `xml` on any backend: the streams report no finding and
/// the oracle has the outcomes of the projection.
pub(crate) fn check_no_findings(
    meta: &SchematronMeta,
    xml: &str,
    name: &str,
    documents: Documents<'_>,
) -> Result<(), Box<dyn Error>> {
    for accumulators in [false, true] {
        let set = meta.rule_set(documents.stream, accumulators, None)?;
        let found = findings(&set, documents.stream, xml)?;

        assert!(
            found.is_empty(),
            "accumulators: {accumulators} on {name}: {found:?}"
        );
    }

    check_oracle(meta, xml, name, documents)
}

fn check_oracle(
    meta: &SchematronMeta,
    xml: &str,
    name: &str,
    documents: Documents<'_>,
) -> Result<(), Box<dyn Error>> {
    assert_eq!(
        Backend::Oracle.run_with(meta, xml, documents)?,
        Backend::Projection.run_with(meta, xml, documents)?,
        "oracle on {name}"
    );

    Ok(())
}

fn finding_lines(
    meta: &SchematronMeta,
    xml: &str,
    documents: Documents<'_>,
    accumulators: bool,
) -> Result<Vec<String>, Box<dyn Error>> {
    let set = meta.rule_set(documents.stream, accumulators, None)?;
    let mut lines = findings(&set, documents.stream, xml)?
        .iter()
        .map(render_finding)
        .collect::<Result<Vec<_>, _>>()?;
    lines.sort();

    Ok(lines)
}

fn dash(value: Option<&str>) -> &str {
    value.unwrap_or("-")
}

fn render_finding(finding: &Finding) -> Result<String, Box<dyn Error>> {
    let path = match &finding.document {
        Some(uri) => format!("[{uri}] {}", finding.path),
        None => finding.path.clone(),
    };

    match &finding.kind {
        FindingKind::Fired { info, message, .. } => Ok(format!(
            "{} {} {path} {}",
            dash(info.id.as_deref()),
            dash(info.flag.as_deref()),
            message.replace(['\n', '\r'], " ")
        )),
        FindingKind::Failed { info, error, .. } => Ok(format!(
            "{} Err {path} {}",
            dash(info.id.as_deref()),
            error.code
        )),
        _ => Err("unknown kind of finding".into()),
    }
}
