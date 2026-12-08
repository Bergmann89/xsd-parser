//! The rule stream against the full-tree oracle on the real Factur-X Schematron files.

use std::collections::BTreeSet;
use std::error::Error;
use std::fs::read_to_string;
use std::path::PathBuf;

use roxmltree::Document as RoxDocument;
use xsd_parser::models::schema::sch::{PatternContent, Schema, SchemaContent};
use xsd_parser_types::document::{Document, Node};
use xsd_parser_types::quick_xml::validator::{FileResolver, RuleId};
use xsd_parser_xpath::stream::ProjectionClass;
use xsd_parser_xpath::{
    DynamicContext, EvalError, Expr, NodeKind, Program, RoxNode, StaticContext, XNode,
};

use crate::utils::validator::backend::projection;
use crate::utils::validator::backend::{check_snapshot, Backend, Documents, BACKENDS};
use crate::utils::validator::schematron::{load_schematron, schema, SchRule};
use crate::utils::validator::{sort, OracleFile, RESOLVER};

const FACTUR_X: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/schema/factur_x");

/// The profile directories, the snapshot names and the spelling of the `.sch` files in them.
const PROFILES: [(&str, &str, &str); 5] = [
    ("0 1.09.2 MINIMUM", "MINIMUM", "MINIMUM"),
    ("1 1.09.2 BASICWL", "BASICWL", "BASIC-WL"),
    ("2 1.09.2 BASIC", "BASIC", "BASIC"),
    ("3 1.09.2 EN16931", "EN16931", "EN16931"),
    ("4 1.09.2 EXTENDED", "EXTENDED", "EXTENDED"),
];

const EXAMPLES: [&str; 6] = [
    "minimum.xml",
    "basicwl.xml",
    "basic.xml",
    "en16931.xml",
    "extended.xml",
    "xrechnung.xml",
];

/// `(example, from, to)`; `from` occurs exactly once in the example.
const MANIPULATIONS: [(&str, &str, &str); 4] = [
    // The line total no longer matches the sum of the lines: false.
    (
        "en16931.xml",
        "<ram:LineTotalAmount>473.00<",
        "<ram:LineTotalAmount>474.00<",
    ),
    // A non-numeric decimal: evaluation error.
    (
        "en16931.xml",
        "<ram:TaxBasisTotalAmount>473.00<",
        "<ram:TaxBasisTotalAmount>4x3.00<",
    ),
    // An empty extra line item.
    (
        "extended.xml",
        "<ram:ApplicableHeaderTradeAgreement>",
        "<ram:IncludedSupplyChainTradeLineItem/><ram:ApplicableHeaderTradeAgreement>",
    ),
    // The tax total is no longer in the invoice currency: another rule of the group wins.
    (
        "en16931.xml",
        r#"<ram:TaxTotalAmount currencyID="EUR">"#,
        r#"<ram:TaxTotalAmount currencyID="USD">"#,
    ),
];

fn schema_path(dir: &str, file: &str) -> PathBuf {
    PathBuf::from(FACTUR_X)
        .join("schema")
        .join(dir)
        .join(format!("FACTUR-X_{file}.sch"))
}

fn load(example: &str) -> Result<String, Box<dyn Error>> {
    Ok(read_to_string(
        PathBuf::from(FACTUR_X).join("examples").join(example),
    )?)
}

#[test]
fn corpus_matches_the_snapshots() -> Result<(), Box<dyn Error>> {
    for (dir, name, file) in PROFILES {
        let (schema, lists) = profile(dir, file)?;
        for example in EXAMPLES {
            let snapshot = format!("{name}_{}", example.trim_end_matches(".xml"));
            check_snapshot(&schema, &load(example)?, &snapshot, lists.documents())?;
        }
    }

    Ok(())
}

#[test]
fn manipulated_corpus_matches_the_snapshots() -> Result<(), Box<dyn Error>> {
    let (mut falses, mut errors) = (0, 0);
    let profiles = PROFILES
        .into_iter()
        .map(|(dir, name, file)| Ok((name, profile(dir, file)?)))
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
    for (index, (example, from, to)) in MANIPULATIONS.into_iter().enumerate() {
        let xml = load(example)?;
        assert_eq!(xml.matches(from).count(), 1, "{example}: {from}");
        let xml = xml.replace(from, to);
        for (name, (schema, lists)) in &profiles {
            let documents = lists.documents();
            check_snapshot(
                schema,
                &xml,
                &format!("{name}_manipulated_{index}"),
                documents,
            )?;
            let actual = Backend::Projection.run_with(schema, &xml, documents)?;
            falses += actual.iter().filter(|r| r.3 == Ok(false)).count();
            errors += actual.iter().filter(|r| r.3.is_err()).count();
        }
    }

    assert!(falses > 0, "no false outcome");
    assert!(errors > 0, "no evaluation error");

    Ok(())
}

/// Each manipulation alone must show up as its own kind of outcome, so none is dead weight.
#[test]
fn every_manipulation_changes_the_outcomes() -> Result<(), Box<dyn Error>> {
    let (schema, lists) = profile("3 1.09.2 EN16931", "EN16931")?;
    let outcomes = |xml: &str| -> Result<Vec<_>, Box<dyn Error>> {
        let mut results = projection::run(&schema, xml, &lists.stream)?;
        sort(&mut results);
        Ok(results
            .into_iter()
            .map(|(id, test, location, outcome)| (id, test, location, outcome.map_err(|e| e.code)))
            .collect())
    };
    let original = outcomes(&load("en16931.xml")?)?;
    for (example, from, to) in MANIPULATIONS {
        if example != "en16931.xml" {
            continue;
        }
        let changed = outcomes(&load(example)?.replace(from, to))?;

        assert_ne!(changed, original, "{from}");
    }

    let falses = |results: &[(RuleId, usize, String, Result<bool, &str>)]| {
        results.iter().filter(|r| r.3 == Ok(false)).count()
    };
    let wrong_amount =
        outcomes(&load("en16931.xml")?.replace(MANIPULATIONS[0].1, MANIPULATIONS[0].2))?;
    assert!(falses(&wrong_amount) > falses(&original));

    let non_numeric =
        outcomes(&load("en16931.xml")?.replace(MANIPULATIONS[1].1, MANIPULATIONS[1].2))?;
    assert!(non_numeric.iter().any(|r| r.3 == Err("FORG0001")));

    Ok(())
}

#[test]
fn the_currency_manipulation_flips_the_first_match() -> Result<(), Box<dyn Error>> {
    let (_, from, to) = MANIPULATIONS[3];
    let (schema, lists) = profile("3 1.09.2 EN16931", "EN16931")?;
    let winners = |xml: &str| -> Result<BTreeSet<(RuleId, String)>, Box<dyn Error>> {
        Ok(projection::run(&schema, xml, &lists.stream)?
            .into_iter()
            .filter(|(_, _, location, _)| location.contains("/ram:TaxTotalAmount["))
            .map(|(id, _, location, _)| (id, location))
            .collect())
    };
    let original = winners(&load("en16931.xml")?)?;
    let flipped = winners(&load("en16931.xml")?.replace(from, to))?;

    assert!(!original.is_empty());
    assert_ne!(original, flipped);

    Ok(())
}

/// Two rules of one group select the tax total, the first one only through a predicate that
/// reaches up to the settlement; only the first match runs.
#[test]
fn overlapping_rules_of_a_group_run_the_first_match_only() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![
        SchRule::new(
            "//ram:TaxTotalAmount[@currencyID=../../ram:InvoiceCurrencyCode]",
            &[],
            &["xs:decimal(.) >= 0"],
        ),
        SchRule::new("//ram:TaxTotalAmount", &[], &["xs:decimal(.) > 0"]),
    ]]);
    let xml = load("en16931.xml")?;
    let flipped = xml.replace(MANIPULATIONS[3].1, MANIPULATIONS[3].2);
    for (index, xml) in [&xml, &flipped].into_iter().enumerate() {
        let name = format!("EN16931_overlapping_{index}");
        check_snapshot(&schema, xml, &name, Documents::hand_written())?;
    }

    let winner = |xml: &str| -> Result<Vec<usize>, Box<dyn Error>> {
        Ok(projection::run(&schema, xml, &*RESOLVER)?
            .into_iter()
            .map(|(id, ..)| id.rule)
            .collect())
    };

    assert_eq!(winner(&xml)?, [0]);
    assert_eq!(winner(&flipped)?, [1]);

    Ok(())
}

#[test]
fn fallback_classes_match_the_snapshot() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![
        vec![SchRule::new(
            "//ram:SpecifiedTradeSettlementHeaderMonetarySummation",
            &[],
            &["count(*) > 3", "string(ram:*[1]) != ''"],
        )],
        vec![SchRule::new(
            "//ram:LineTotalAmount",
            &[],
            &[
                "following::ram:GrandTotalAmount",
                "count(preceding::ram:LineID) >= 0",
                "exists(root(.))",
            ],
        )],
    ]);
    let rules = schema.rule_set(&*RESOLVER, false)?;
    assert_eq!(
        rules.class(RuleId { group: 0, rule: 0 }),
        Some(ProjectionClass::Subtree)
    );
    assert_eq!(
        rules.class(RuleId { group: 1, rule: 0 }),
        Some(ProjectionClass::Document)
    );

    let xml = load("en16931.xml")?;
    check_snapshot(&schema, &xml, "EN16931_fallback", Documents::hand_written())?;

    Ok(())
}

/// The number of nodes of the full-tree arena: the document node, elements, text and attributes.
fn count_nodes(node: Node<'_>) -> usize {
    let own = 1 + node.attributes().count();

    own + node
        .children()
        .map(|child| match child.kind() {
            NodeKind::Element => count_nodes(child),
            _ => 1,
        })
        .sum::<usize>()
}

/// The example with its line items repeated until it has about `total` of them.
fn with_line_items(example: &str, total: usize) -> Result<String, Box<dyn Error>> {
    const ITEM: &str = "ram:IncludedSupplyChainTradeLineItem>";
    let xml = load(example)?;
    let start = xml.find(&format!("<{ITEM}")).ok_or("no line item")?;
    let end = xml.rfind(&format!("</{ITEM}")).ok_or("no line item")? + ITEM.len() + 2;
    let items = &xml[start..end];
    let count = total / items.matches(&format!("<{ITEM}")).count();

    Ok(format!(
        "{}{}{}",
        &xml[..start],
        items.repeat(count),
        &xml[end..]
    ))
}

#[test]
fn repeated_line_items_match_the_snapshots() -> Result<(), Box<dyn Error>> {
    let (schema, lists) = profile("3 1.09.2 EN16931", "EN16931")?;
    for total in [3, 30] {
        check_snapshot(
            &schema,
            &with_line_items("en16931.xml", total)?,
            &format!("EN16931_lines_{total}"),
            lists.documents(),
        )?;
    }

    Ok(())
}

/// Too big for a snapshot file: the backends are compared with the oracle directly.
#[test]
fn many_line_items_match_the_oracle() -> Result<(), Box<dyn Error>> {
    let (schema, lists) = profile("3 1.09.2 EN16931", "EN16931")?;
    let xml = with_line_items("en16931.xml", 300)?;
    let documents = lists.documents();
    let expected = Backend::Oracle.run_with(&schema, &xml, documents)?;

    assert!(!expected.is_empty());
    for backend in BACKENDS.into_iter().filter(|b| *b != Backend::Oracle) {
        assert_eq!(
            backend.run_with(&schema, &xml, documents)?,
            expected,
            "backend {backend:?}"
        );
    }

    Ok(())
}

#[test]
fn peak_nodes_stay_well_below_the_full_document_on_10k_line_items() -> Result<(), Box<dyn Error>> {
    let big = with_line_items("en16931.xml", 10_000)?;

    let full = Document::from_reader(big.as_bytes())?;
    let full_nodes = count_nodes(full.root_node());
    let (schema, lists) = profile("3 1.09.2 EN16931", "EN16931")?;
    let peak = Backend::Projection
        .peak_nodes_with(&schema, &big, lists.documents())?
        .ok_or("the projection has a peak")?;

    assert!(peak * 3 < full_nodes, "peak {peak} of {full_nodes}");
    assert!(peak <= 100_083, "peak {peak} above 100083 nodes");

    Ok(())
}

#[test]
fn accumulators_peak_does_not_grow_with_the_line_items() -> Result<(), Box<dyn Error>> {
    let (schema, lists) = profile("3 1.09.2 EN16931", "EN16931")?;
    let peak = |items: usize| -> Result<Option<usize>, Box<dyn Error>> {
        let xml = with_line_items("en16931.xml", items)?;

        Backend::Accumulators.peak_nodes_with(&schema, &xml, lists.documents())
    };
    let (thousand, ten_thousand) = (peak(1_000)?, peak(10_000)?);

    assert!(thousand.is_some());
    assert_eq!(ten_thousand, thousand);

    Ok(())
}

/// EXTENDED is not flat: line-level references to the header and joins between line items keep
/// a few nodes per line item to the end of the document (streaming limits in the xpath README).
const EXTENDED_NODES_PER_100_LINE_ITEMS: usize = 1300;

#[test]
fn extended_peak_grows_by_a_few_nodes_per_line_item() -> Result<(), Box<dyn Error>> {
    let (schema, lists) = profile("4 1.09.2 EXTENDED", "EXTENDED")?;
    let peak = |items: usize| -> Result<usize, Box<dyn Error>> {
        let xml = with_line_items("extended.xml", items)?;

        Ok(Backend::Accumulators
            .peak_nodes_with(&schema, &xml, lists.documents())?
            .ok_or("no peak")?)
    };
    let (one, two, three) = (peak(100)?, peak(200)?, peak(300)?);
    let first = two
        .checked_sub(one)
        .ok_or("the peak shrinks from 100 to 200")?;
    let second = three
        .checked_sub(two)
        .ok_or("the peak shrinks from 200 to 300")?;

    assert_eq!(second, first, "growth is not linear: {one} {two} {three}");
    assert_eq!(
        first, EXTENDED_NODES_PER_100_LINE_ITEMS,
        "nodes per 100 line items"
    );

    Ok(())
}

#[test]
fn every_factur_x_schematron_converts() -> Result<(), Box<dyn Error>> {
    for (dir, name, file) in PROFILES {
        let schema = load_schematron(&schema_path(dir, file))?;
        for accumulators in [false, true] {
            schema
                .rule_set(&*RESOLVER, accumulators)
                .map_err(|error| format!("{name} (accumulators: {accumulators}): {error}"))?;
        }
    }

    Ok(())
}

#[test]
fn every_factur_x_rule_is_bounded() -> Result<(), Box<dyn Error>> {
    let mut unbounded = Vec::new();
    for (dir, name, file) in PROFILES {
        let schema = load_schematron(&schema_path(dir, file))?;
        let rules = schema.rule_set(&*RESOLVER, false)?;
        let patterns = schema.content.iter().filter_map(|content| match content {
            SchemaContent::Pattern(pattern) => Some(pattern),
            _ => None,
        });
        for (group, pattern) in patterns.enumerate() {
            let sch_rules = pattern.content.iter().filter_map(|content| match content {
                PatternContent::Rule(rule) => Some(rule),
                _ => None,
            });
            for (rule, sch_rule) in sch_rules.enumerate() {
                let class = rules.class(RuleId { group, rule });
                if class != Some(ProjectionClass::Bounded) {
                    let context = sch_rule.context.as_deref().unwrap_or_default();
                    unbounded.push(format!("{name} {context}: {class:?}"));
                }
            }
        }
    }

    assert_eq!(unbounded, Vec::<String>::new());

    Ok(())
}

#[test]
fn the_oracle_resolver_rejects_other_uris() -> Result<(), Box<dyn Error>> {
    let lists = CodeLists::load("0 1.09.2 MINIMUM", "MINIMUM")?;
    let name = "FACTUR-X_MINIMUM_codedb.xml";

    let served = oracle_eval(&lists.oracle, &format!("count(document('{name}')//cl)"));
    let other = oracle_eval(&lists.oracle, "document('FACTUR-X_BASIC_codedb.xml')");

    assert_eq!(served, Ok(vec!["8".into()]));
    assert_eq!(other.err().map(|error| error.code), Some("FODC0002"));

    Ok(())
}

/// Evaluates `source` on a small `roxmltree` document and returns the atomized items as text.
fn oracle_eval(oracle: &OracleFile, source: &str) -> Result<Vec<String>, EvalError> {
    let failed = |error: &dyn Error| EvalError::new("TEST", error.to_string());
    let ctx = StaticContext::new().resolver(oracle);
    let expr = Expr::parse(source).map_err(|error| failed(&error))?;
    let program = Program::compile(&expr, &ctx).map_err(|error| failed(&error))?;
    let document = RoxDocument::parse("<r/>").map_err(|error| failed(&error))?;
    let dynamic = DynamicContext::new(RoxNode::root(&document)).resolver(oracle);

    let items = program.evaluate(&dynamic)?;

    Ok(items.atomize().iter().map(ToString::to_string).collect())
}

/// The code lists of one profile: the file as `document()` of the streams and of the oracle.
#[derive(Debug)]
struct CodeLists {
    stream: FileResolver,
    oracle: OracleFile,
}

impl CodeLists {
    fn load(dir: &str, file: &str) -> Result<Self, Box<dyn Error>> {
        let base = PathBuf::from(FACTUR_X).join("schema").join(dir);
        let name = format!("FACTUR-X_{file}_codedb.xml");

        Ok(Self {
            stream: FileResolver::new(&base).with_document(&name)?,
            oracle: OracleFile::new(&name, codedb(file)?)?,
        })
    }

    fn documents(&self) -> Documents<'_> {
        Documents {
            stream: &self.stream,
            oracle: &self.oracle,
        }
    }
}

/// The schematron and the code lists of the profile in `dir`.
fn profile(dir: &str, file: &str) -> Result<(Schema, CodeLists), Box<dyn Error>> {
    Ok((
        load_schematron(&schema_path(dir, file))?,
        CodeLists::load(dir, file)?,
    ))
}

/// The code list file of the profile whose `.sch` file is spelled `file`, compiled in.
fn codedb(file: &str) -> Result<&'static str, Box<dyn Error>> {
    Ok(match file {
        "MINIMUM" => {
            include_str!("../schema/factur_x/schema/0 1.09.2 MINIMUM/FACTUR-X_MINIMUM_codedb.xml")
        }
        "BASIC-WL" => {
            include_str!("../schema/factur_x/schema/1 1.09.2 BASICWL/FACTUR-X_BASIC-WL_codedb.xml")
        }
        "BASIC" => {
            include_str!("../schema/factur_x/schema/2 1.09.2 BASIC/FACTUR-X_BASIC_codedb.xml")
        }
        "EN16931" => {
            include_str!("../schema/factur_x/schema/3 1.09.2 EN16931/FACTUR-X_EN16931_codedb.xml")
        }
        "EXTENDED" => {
            include_str!("../schema/factur_x/schema/4 1.09.2 EXTENDED/FACTUR-X_EXTENDED_codedb.xml")
        }
        other => return Err(format!("no code list for the profile `{other}`").into()),
    })
}
