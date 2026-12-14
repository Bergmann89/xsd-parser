//! The resolved `XRechnung` 2.6.0 rules on their own test instances, and what document variables
//! and messages cost on them.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::{read_dir, read_to_string};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xsd_parser::models::meta::{LetMeta, MessagePart, SchematronMeta};
use xsd_parser_types::quick_xml::validator::RuleSet;

use crate::utils::validator::backend::{check_findings_snapshot, Documents, BACKENDS};
use crate::utils::validator::schematron::load_schematron;
use crate::utils::validator::{peak_nodes, run_with, sort, RESOLVER};

const XRECHNUNG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/schema/xrechnung/2.6.0");

/// One syntax of `XRechnung`: its rules, its instance directories with their counts, and the
/// instance and line item element the synthetic invoices are made of.
struct Syntax {
    name: &'static str,
    schema: &'static str,
    instances: &'static [(&'static str, usize)],
    base: &'static str,
    line: &'static str,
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

/// The line item counts of the synthetic invoices.
const LINES: [usize; 3] = [10, 100, 1000];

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
        assert_eq!(found.len(), *count, "{dir}");
        files.append(&mut found);
    }
    files.sort();

    Ok(files)
}

#[test]
fn xrechnung_resolves_and_compiles() -> Result<(), Box<dyn Error>> {
    for syntax in SYNTAXES {
        let meta = syntax.meta()?;
        assert!(!meta.patterns.is_empty(), "{}", syntax.name);
        for accumulators in [false, true] {
            meta.rule_set(&*RESOLVER, accumulators, None)?;
        }
    }

    Ok(())
}

// One snapshot line is an evaluation error: `cii/cii-br-de-25-test-bg-19-with-bg-17` has the IBAN
// `DE75512108001245126199` in BR-DE-20. It has no leading zeros, so the 24-digit rotation that
// `xr:checkIBAN` casts to `xs:integer` overflows i64 and gives `FOCA0003`, until the ROADMAP point
// "Value types" brings big integers. That line is expected, any other `Err` line is not. The other
// IBANs of the corpus have leading zeros and fit, see `check_iban_fails_until_big_integers`.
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

/// An IBAN of the corpus instances, the other is [`OTHER_CORPUS_IBAN`]. The leading zeros of its
/// bank code let the digit string of `xr:checkIBAN` fit i64, so it passes.
const CORPUS_IBAN: &str = "DE16000000002345678901";

/// The other IBAN of the corpus instances.
const OTHER_CORPUS_IBAN: &str = "DE79000000001234567890";

/// A real IBAN whose digit string has 24 digits without leading zeros.
const LONG_IBAN: &str = "DE89370400440532013000";

// Pins the evaluation error described at `xrechnung_findings` on the instances with `LONG_IBAN`
// in place of the corpus IBAN: the value-types run turns these into passing tests and updates
// the snapshots.
#[test]
fn check_iban_fails_until_big_integers() -> Result<(), Box<dyn Error>> {
    for (syntax, instance) in [
        (&SYNTAXES[0], "instances/cii/cii-br-de-19-iban-tests.xml"),
        (
            &SYNTAXES[1],
            "instances/ubl-inv/ubl-inv-br-de-19-iban-tests.xml",
        ),
    ] {
        let meta = syntax.meta()?;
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
                .filter(|(id, t, ..)| (id.group, id.rule, *t) == (group, rule, test))
                .map(|(.., outcome)| outcome)
                .collect();
            assert!(!ibans.is_empty(), "{backend:?} {instance}");
            for outcome in ibans {
                assert_eq!(
                    outcome,
                    &Err("FOCA0003".to_owned()),
                    "{backend:?} {instance}"
                );
            }
        }
    }

    Ok(())
}

/// The names `text` reads as `$name` that `replace` answers, replaced by its answers. The name
/// is the longest run of name characters after the `$`; a `$` without a known name stays.
fn replace_variables(text: &str, mut replace: impl FnMut(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let len = after
            .find(|c: char| !(c.is_alphanumeric() || "_.-".contains(c)))
            .unwrap_or(after.len());
        match replace(&after[..len]) {
            Some(value) => out.push_str(&value),
            None => out.push_str(&rest[at..at + 1 + len]),
        }
        rest = &after[len..];
    }
    out.push_str(rest);

    out
}

/// The same rules written the way a user could before document variables: every global read in a
/// context is replaced by its value in parentheses, recursively, and every global read in a test,
/// a message or a rule `let` is prepended to the rule as a rule `let`. The globals stay declared
/// for the functions that read them.
fn emulate(meta: &SchematronMeta) -> SchematronMeta {
    let globals: BTreeMap<&str, &str> = meta
        .lets
        .iter()
        .chain(meta.patterns.iter().flat_map(|pattern| &pattern.lets))
        .map(|item| (item.name.as_str(), item.value.as_str()))
        .collect();
    // The CII `isCVD` is a path from the document node, where it is read it has to be absolute.
    let inline = |text: &str| {
        fn go(text: &str, globals: &BTreeMap<&str, &str>) -> String {
            replace_variables(text, |name| {
                let value = globals.get(name)?;
                let root = if name == "isCVD" && value.starts_with("rsm:") {
                    "/"
                } else {
                    ""
                };

                Some(format!("({root}{})", go(value, globals)))
            })
        }

        go(text, &globals)
    };

    let mut emulated = meta.clone();
    for rule in emulated
        .patterns
        .iter_mut()
        .flat_map(|pattern| &mut pattern.rules)
    {
        rule.context = inline(&rule.context);

        let mut read = BTreeSet::new();
        let mut scan = |text: &str| {
            replace_variables(text, |name| {
                if globals.contains_key(name) {
                    read.insert(name.to_owned());
                }
                None
            });
        };
        rule.lets.iter().for_each(|item| scan(&item.value));
        for test in &rule.tests {
            scan(&test.test);
            for part in &test.message {
                match part {
                    MessagePart::ValueOf { select: text }
                    | MessagePart::Name { path: Some(text) } => scan(text),
                    MessagePart::Text(_) | MessagePart::Name { path: None } => {}
                }
            }
        }
        let mut lets: Vec<_> = read
            .into_iter()
            .map(|name| LetMeta {
                value: inline(&format!("${name}")),
                name,
            })
            .collect();
        lets.append(&mut rule.lets);
        rule.lets = lets;
    }

    emulated
}

/// `meta` without messages: the tests keep their ids and flags.
fn without_messages(meta: &SchematronMeta) -> SchematronMeta {
    let mut stripped = meta.clone();
    for test in stripped
        .patterns
        .iter_mut()
        .flat_map(|pattern| &mut pattern.rules)
        .flat_map(|rule| &mut rule.tests)
    {
        test.message.clear();
        test.diagnostics.clear();
        test.properties.clear();
    }

    stripped
}

/// The rule sets of `meta` for both strategies, projection first.
fn rule_sets(meta: &SchematronMeta) -> Result<[RuleSet; 2], Box<dyn Error>> {
    Ok([
        meta.rule_set(&*RESOLVER, false, None)?,
        meta.rule_set(&*RESOLVER, true, None)?,
    ])
}

/// The documents of the run: every instance and the synthetic invoices.
fn documents(syntax: &Syntax) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let mut documents = Vec::new();
    for (name, path) in instances(syntax)? {
        documents.push((name, read_to_string(path)?));
    }
    for count in LINES {
        documents.push((
            format!("{} {count} lines", syntax.name),
            syntax.invoice(count)?,
        ));
    }

    Ok(documents)
}

#[test]
fn document_variables_cost_no_more_than_the_emulation() -> Result<(), Box<dyn Error>> {
    for syntax in SYNTAXES {
        let meta = syntax.meta()?;
        let variables = rule_sets(&meta)?;
        let emulation = rule_sets(&emulate(&meta))?;
        let mut sums = [(0, 0); 2];
        for (name, xml) in documents(&syntax)? {
            for (strategy, (variables, emulation)) in variables.iter().zip(&emulation).enumerate() {
                let with = peak_nodes(variables, Some(&*RESOLVER), &xml)?;
                let without = peak_nodes(emulation, Some(&*RESOLVER), &xml)?;
                assert!(
                    with <= without,
                    "{name} strategy {strategy}: variables {with}, emulation {without}"
                );
                if name.ends_with(" lines") {
                    println!("{name} strategy {strategy}: variables {with}, emulation {without}");
                }
                sums[strategy].0 += with;
                sums[strategy].1 += without;
            }
        }
        for (strategy, (with, without)) in sums.iter().enumerate() {
            println!(
                "{} strategy {strategy}: sum of peaks variables {with}, emulation {without}",
                syntax.name
            );
        }
    }

    Ok(())
}

#[test]
fn the_emulation_finds_what_the_variables_find() -> Result<(), Box<dyn Error>> {
    for syntax in SYNTAXES {
        let meta = syntax.meta()?;
        let emulated = emulate(&meta);
        assert_ne!(emulated, meta);
        let xml = syntax.invoice(10)?;
        for backend in BACKENDS {
            assert_eq!(
                backend.run(&emulated, &xml)?,
                backend.run(&meta, &xml)?,
                "{} {backend:?}",
                syntax.name
            );
        }
    }

    Ok(())
}

#[test]
fn message_cost() -> Result<(), Box<dyn Error>> {
    for syntax in SYNTAXES {
        let meta = syntax.meta()?;
        let with = rule_sets(&meta)?;
        let without = rule_sets(&without_messages(&meta))?;
        let mut delta = [0_isize; 2];
        for (name, xml) in documents(&syntax)? {
            for (strategy, (with, without)) in with.iter().zip(&without).enumerate() {
                let with = peak_nodes(with, Some(&*RESOLVER), &xml)?;
                let without = peak_nodes(without, Some(&*RESOLVER), &xml)?;
                if with != without {
                    println!("{name} strategy {strategy}: messages {with}, without {without}");
                }
                delta[strategy] += with.cast_signed() - without.cast_signed();
            }
        }
        assert_eq!(delta, [0, 0], "{}", syntax.name);
    }

    Ok(())
}

#[test]
#[ignore = "measures time and prints it, asserts nothing"]
fn time_of_the_synthetic_invoices() -> Result<(), Box<dyn Error>> {
    const RUNS: usize = 3;

    for syntax in SYNTAXES {
        let meta = syntax.meta()?;
        let xml = syntax.invoice(1000)?;
        for (label, meta) in [("variables", meta.clone()), ("emulation", emulate(&meta))] {
            for (strategy, set) in rule_sets(&meta)?.iter().enumerate() {
                let mut times = Vec::new();
                for _ in 0..RUNS {
                    let start = Instant::now();
                    let mut results = run_with(set, Some(&*RESOLVER), &xml)?;
                    sort(&mut results);
                    times.push(start.elapsed());
                }
                times.sort();
                let median: Duration = times[RUNS / 2];
                println!(
                    "{} {label} strategy {strategy}: median of {RUNS} runs {median:?}",
                    syntax.name
                );
            }
        }
    }

    Ok(())
}
