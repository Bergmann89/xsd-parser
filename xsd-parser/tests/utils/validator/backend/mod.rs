//! One harness for rule results: every backend runs the same rules on the same document and has
//! to give the same expected outcomes. Outcomes are sorted by `(rule, location, test)`, errors are
//! compared by their code.

use std::error::Error;
use std::fs::read_to_string;
#[cfg(feature = "update-expectations")]
use std::fs::{create_dir_all, write};
use std::path::{Path, PathBuf};

use quick_xml::events::Event;
use quick_xml::Reader;
use xsd_parser::models::meta::SchematronMeta;
use xsd_parser_types::quick_xml::validator::{
    Finding, Resolver, RuleId, RuleSet, RuleStream,
};

use super::{sort, OracleResolver, RESOLVER};

pub(crate) mod accumulators;
pub(crate) mod oracle;
pub(crate) mod projection;

/// One result: rule, test, location and outcome with the error reduced to its code.
pub(crate) type Outcome = (RuleId, usize, String, Result<bool, String>);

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
            Self::Projection => projection::run(meta, xml, documents.stream)?,
            Self::Accumulators => accumulators::run(meta, xml, documents.stream)?,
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
        Ok(match self {
            Self::Oracle => None,
            Self::Projection => Some(projection::peak_nodes(meta, xml, documents.stream)?),
            Self::Accumulators => Some(accumulators::peak_nodes(meta, xml, documents.stream)?),
        })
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
    expected.sort_by(|a, b| (a.0, &a.2, a.1).cmp(&(b.0, &b.2, b.1)));
    for backend in BACKENDS {
        assert_eq!(
            backend.run_with(meta, xml, documents)?,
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
pub(crate) fn check_snapshot(
    meta: &SchematronMeta,
    xml: &str,
    name: &str,
    documents: Documents<'_>,
) -> Result<(), Box<dyn Error>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/validator/expected")
        .join(format!("{name}.txt"));
    let expected = snapshot(meta, xml, &path, documents)?;
    assert!(!expected.is_empty(), "empty snapshot {name}");

    check_labeled(meta, xml, &expected, &format!("on {name}"), documents)
}

#[cfg(feature = "update-expectations")]
fn snapshot(
    meta: &SchematronMeta,
    xml: &str,
    path: &Path,
    documents: Documents<'_>,
) -> Result<Vec<Outcome>, Box<dyn Error>> {
    let outcomes = Backend::Oracle.run_with(meta, xml, documents)?;
    if let Some(parent) = path.parent() {
        create_dir_all(parent)?;
    }
    write(path, outcomes.iter().map(render).collect::<String>())?;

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

/// The findings of `set` on `xml`.
pub(crate) fn findings(
    set: &RuleSet,
    resolver: &Resolver,
    xml: &str,
) -> Result<Vec<Finding>, Box<dyn Error>> {
    let mut reader = Reader::from_str(xml);
    let mut stream = RuleStream::new(set, Some(resolver), Vec::<Finding>::new());
    loop {
        match reader.read_event()? {
            Event::Eof => break,
            event => stream.event(&event)?,
        }
    }

    Ok(stream.finish()?)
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
