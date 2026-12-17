//! The resolved `XRechnung` 2.6.0 rules on their own test instances and on synthetic invoices.

use std::error::Error;
use std::fs::{read_dir, read_to_string};
use std::path::{Path, PathBuf};

use xsd_parser::models::meta::SchematronMeta;

use crate::utils::validator::{
    backend::{check_findings_snapshot, Documents, BACKENDS},
    schematron::load_schematron,
    {peak_nodes, Streamed, RESOLVER},
};

const XRECHNUNG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/schema/xrechnung/2.6.0");

// One snapshot line is an evaluation error: `cii/cii-br-de-25-test-bg-19-with-bg-17` has the IBAN
// `DE75512108001245126199` in BR-DE-20. It has no leading zeros, so the 24-digit rotation that
// `xr:checkIBAN` casts to `xs:integer` overflows i64 and gives `FOCA0003` until big integers are
// supported. That line is expected, any other `Err` line is not. The other IBANs of the corpus
// have leading zeros and fit, see `check_iban_fails_until_big_integers`.
#[test]
fn xrechnung_findings() -> Result<(), Box<dyn Error>> {
    let mut count = 0;
    for syntax in SYNTAXES {
        let meta = syntax.meta()?;
        for (name, path) in instances(&syntax)? {
            let name = format!("xrechnung/{name}");
            check_findings_snapshot(
                &meta,
                &read_to_string(path)?,
                &name,
                Documents::hand_written(),
            )?;
            count += 1;
        }
    }

    assert_eq!(count, 354);

    Ok(())
}

// Pins the evaluation error described at `xrechnung_findings` on the UBL instance with `LONG_IBAN`
// in place of the corpus IBAN: supporting big integers turns this into a passing test and updates
// the snapshots. The CII instance is pinned by its own snapshot line.
#[test]
fn check_iban_fails_until_big_integers() -> Result<(), Box<dyn Error>> {
    let instance = "instances/ubl-inv/ubl-inv-br-de-19-iban-tests.xml";
    let meta = SYNTAXES[1].meta()?;
    let xml = read_to_string(Path::new(XRECHNUNG).join(instance))?
        .replace(CORPUS_IBAN, LONG_IBAN)
        .replace(OTHER_CORPUS_IBAN, LONG_IBAN);
    assert!(xml.contains(LONG_IBAN), "{instance}");
    let (group, rule, test) = meta
        .patterns
        .iter()
        .enumerate()
        .flat_map(|(group, pattern)| {
            pattern.rules.iter().enumerate().flat_map(move |(rule, r)| {
                r.tests
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t.id.as_deref() == Some("BR-DE-19"))
                    .map(move |(test, _)| (group, rule, test))
            })
        })
        .next()
        .ok_or("no BR-DE-19")?;

    for backend in BACKENDS {
        let outcomes = backend.run(&meta, &xml)?;
        let ibans: Vec<_> = outcomes
            .iter()
            .filter(|outcome| {
                (outcome.id.group, outcome.id.rule, outcome.test) == (group, rule, test)
            })
            .map(|outcome| &outcome.result)
            .collect();
        assert!(!ibans.is_empty(), "{backend:?}");
        for outcome in ibans {
            assert_eq!(outcome, &Err("FOCA0003".to_owned()), "{backend:?}");
        }
    }

    Ok(())
}

#[test]
fn the_xrechnung_rules_stream_their_indexes() -> Result<(), Box<dyn Error>> {
    let mut streamed = Vec::new();
    for syntax in &SYNTAXES {
        let set = syntax.meta()?.rule_set(&*RESOLVER, true, None)?;
        let Streamed {
            indexes,
            expressions,
        } = Streamed::of(&set);
        streamed.push((syntax.name, indexes, expressions));
    }

    assert_eq!(streamed, [("cii", 0, 20), ("ubl", 0, 22)]);

    Ok(())
}

#[test]
fn the_peaks_of_the_synthetic_invoices_are_pinned() -> Result<(), Box<dyn Error>> {
    for (syntax, lines, expected) in PEAKS {
        let syntax = &SYNTAXES[syntax];
        let meta = syntax.meta()?;
        let xml = syntax.invoice(lines)?;
        for (accumulators, expected) in [false, true].into_iter().zip(expected) {
            let set = meta.rule_set(&*RESOLVER, accumulators, None)?;

            assert_eq!(
                peak_nodes(&set, Some(&*RESOLVER), &xml)?,
                expected,
                "{} with {lines} lines, accumulators: {accumulators}",
                syntax.name
            );
        }
    }

    Ok(())
}

/// One syntax of `XRechnung`: its rules, its instance directories with their counts, and the
/// instance and line item element the synthetic invoices are made of.
struct Syntax {
    name: &'static str,
    schema: &'static str,
    instances: &'static [(&'static str, usize)],
    base: &'static str,
    line: &'static str,
}

impl Syntax {
    fn meta(&self) -> Result<SchematronMeta, Box<dyn Error>> {
        load_schematron(&Path::new(XRECHNUNG).join(self.schema))
    }

    /// The base instance with its first line item repeated until it has `count` of them.
    fn invoice(&self, count: usize) -> Result<String, Box<dyn Error>> {
        let text = read_to_string(Path::new(XRECHNUNG).join(self.base))?;
        let open = format!("<{}>", self.line);
        let close = format!("</{}>", self.line);
        let start = text.find(&open).ok_or("no line item")?;
        let end = text[start..].find(&close).ok_or("unclosed line item")? + start + close.len();

        Ok(format!(
            "{}{}{}",
            &text[..end],
            text[start..end].repeat(count - 1),
            &text[end..]
        ))
    }
}

fn instances(syntax: &Syntax) -> Result<Vec<(String, PathBuf)>, Box<dyn Error>> {
    let mut files = Vec::new();
    for (dir, count) in syntax.instances {
        let mut found = Vec::new();
        for entry in read_dir(Path::new(XRECHNUNG).join("instances").join(dir))? {
            let path = entry?.path();
            if path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("xml"))
            {
                let stem = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .ok_or("instance without a name")?;
                found.push((format!("{dir}/{stem}"), path));
            }
        }

        if found.len() != *count {
            return Err(format!("{dir}: {} instances, expected {count}", found.len()).into());
        }

        files.append(&mut found);
    }

    files.sort();

    Ok(files)
}

const SYNTAXES: [Syntax; 2] = [
    Syntax {
        name: "cii",
        schema: "schematron/cii/XRechnung-CII-validation.sch",
        instances: &[("cii", 128)],
        base: "instances/cii/cii-peppol-en16931-r001.xml",
        line: "ram:IncludedSupplyChainTradeLineItem",
    },
    Syntax {
        name: "ubl",
        schema: "schematron/ubl/XRechnung-UBL-validation.sch",
        instances: &[("ubl-inv", 133), ("ubl-cn", 93)],
        base: "instances/ubl-inv/ubl-inv-peppol-en16931-r001.xml",
        line: "cac:InvoiceLine",
    },
];

/// `(syntax, line items, [projection, accumulators])`: the peak of the projected tree on a
/// synthetic invoice. Document variables keep what they read until the document end.
const PEAKS: [(usize, usize, [usize; 2]); 4] = [
    (0, 10, [1194, 1194]),
    (0, 1000, [93_264, 93_264]),
    (1, 10, [1293, 1293]),
    (1, 1000, [75_543, 75_543]),
];

/// An IBAN of the corpus instances, the other is [`OTHER_CORPUS_IBAN`]. The leading zeros of its
/// bank code let the digit string of `xr:checkIBAN` fit i64, so it passes.
const CORPUS_IBAN: &str = "DE16000000002345678901";

/// The other IBAN of the corpus instances.
const OTHER_CORPUS_IBAN: &str = "DE79000000001234567890";

/// A real IBAN whose digit string has 24 digits without leading zeros.
const LONG_IBAN: &str = "DE89370400440532013000";
