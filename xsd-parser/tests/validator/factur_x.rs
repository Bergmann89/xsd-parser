//! The rule stream against the full-tree oracle on the real Factur-X Schematron files.

use std::error::Error;
use std::fs::read_to_string;
use std::path::PathBuf;

use roxmltree::Document as RoxDocument;
use xsd_parser::models::meta::{SchematronMeta, TestKind};
use xsd_parser_runtime::document::{Document, Node};
use xsd_parser_runtime::quick_xml::validator::{FileResolver, RuleId};
use xsd_parser_xpath::stream::ProjectionClass;
use xsd_parser_xpath::{EvalError, NodeKind, RoxNode, XNode};

use crate::utils::validator::{
    backend::{check_snapshot, Backend, Documents},
    schematron::{load_schematron, schema, SchRule},
    {eval_on, OracleFile, Streamed, RESOLVER},
};

const FACTUR_X: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/schema/factur_x");

#[test]
fn corpus_matches_the_snapshots() -> Result<(), Box<dyn Error>> {
    for profile in &PROFILES {
        let (schema, lists) = profile.load()?;
        for example in EXAMPLES {
            let snapshot = format!("{}_{}", profile.name, example.trim_end_matches(".xml"));
            check_snapshot(&schema, &load(example)?, &snapshot, lists.documents())?;
        }
    }

    Ok(())
}

#[test]
fn manipulated_corpus_matches_the_snapshots() -> Result<(), Box<dyn Error>> {
    let mut falses = 0;
    let mut errors = 0;
    let profiles = PROFILES
        .iter()
        .map(|profile| Ok((profile.name, profile.load()?)))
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
            falses += actual
                .iter()
                .filter(|outcome| outcome.result == Ok(false))
                .count();
            errors += actual
                .iter()
                .filter(|outcome| outcome.result.is_err())
                .count();
        }
    }

    assert_eq!(falses, 589);
    assert_eq!(errors, 8);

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

    assert_eq!(winning_rules(&schema, &xml)?, [0]);
    assert_eq!(winning_rules(&schema, &flipped)?, [1]);

    Ok(())
}

#[test]
fn fallback_classes_match_the_snapshot() -> Result<(), Box<dyn Error>> {
    let meta = schema(vec![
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
    let rules = meta.rule_set(&*RESOLVER, false, None)?;
    assert_eq!(
        rules.class(RuleId { group: 0, rule: 0 }),
        Some(ProjectionClass::Subtree)
    );
    assert_eq!(
        rules.class(RuleId { group: 1, rule: 0 }),
        Some(ProjectionClass::Document)
    );

    let xml = load("en16931.xml")?;
    check_snapshot(&meta, &xml, "EN16931_fallback", Documents::hand_written())?;

    Ok(())
}

#[test]
fn repeated_line_items_match_the_snapshots() -> Result<(), Box<dyn Error>> {
    let (schema, lists) = EN16931.load()?;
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

#[test]
fn peak_nodes_stay_well_below_the_full_document_on_10k_line_items() -> Result<(), Box<dyn Error>> {
    let big = with_line_items("en16931.xml", 10_000)?;

    let full = Document::from_reader(big.as_bytes())?;
    let full_nodes = count_nodes(full.root_node());
    let (schema, lists) = EN16931.load()?;
    let peak = Backend::Projection
        .peak_nodes_with(&schema, &big, lists.documents())?
        .ok_or("the projection has a peak")?;

    assert!(peak * 3 < full_nodes, "peak {peak} of {full_nodes}");
    assert!(peak <= 100_083, "peak {peak} above 100083 nodes");

    Ok(())
}

#[test]
fn accumulators_peak_does_not_grow_with_the_line_items() -> Result<(), Box<dyn Error>> {
    let (schema, lists) = EN16931.load()?;
    let thousand = peak_with_items(&schema, &lists, "en16931.xml", 1_000)?;
    let ten_thousand = peak_with_items(&schema, &lists, "en16931.xml", 10_000)?;

    assert_eq!(thousand, Some(40));
    assert_eq!(ten_thousand, thousand);

    Ok(())
}

#[test]
fn extended_peak_grows_by_a_few_nodes_per_line_item() -> Result<(), Box<dyn Error>> {
    let (schema, lists) = PROFILES[4].load()?;
    let one = peak_with_items(&schema, &lists, "extended.xml", 100)?.ok_or("no peak")?;
    let two = peak_with_items(&schema, &lists, "extended.xml", 200)?.ok_or("no peak")?;
    let three = peak_with_items(&schema, &lists, "extended.xml", 300)?.ok_or("no peak")?;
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
fn every_factur_x_rule_is_bounded() -> Result<(), Box<dyn Error>> {
    let mut unbounded = Vec::new();
    // patterns, rules, rule lets, asserts and reports of all profiles together
    let mut totals = [0; 5];
    for profile in &PROFILES {
        let meta = profile.schematron()?;
        let rules = meta.rule_set(&*RESOLVER, false, None)?;
        totals[0] += meta.patterns.len();
        for (group, pattern) in meta.patterns.iter().enumerate() {
            totals[1] += pattern.rules.len();
            for (rule, sch_rule) in pattern.rules.iter().enumerate() {
                totals[2] += sch_rule.lets.len();
                for test in &sch_rule.tests {
                    totals[3 + usize::from(test.kind == TestKind::Report)] += 1;
                }

                let class = rules.class(RuleId { group, rule });
                if class != Some(ProjectionClass::Bounded) {
                    let context = &sch_rule.context;
                    unbounded.push(format!("{} {context}: {class:?}", profile.name));
                }
            }
        }
    }

    assert_eq!(unbounded, Vec::<String>::new());
    assert_eq!(totals, [263, 1821, 366, 2094, 872]);

    Ok(())
}

#[test]
fn the_factur_x_profiles_stream_their_indexes() -> Result<(), Box<dyn Error>> {
    let mut streamed = Vec::new();
    for profile in &PROFILES {
        let set = profile.schematron()?.rule_set(&*RESOLVER, true, None)?;
        let Streamed {
            indexes,
            expressions,
        } = Streamed::of(&set);
        streamed.push((profile.name, indexes, expressions));
    }

    let expected = [
        ("MINIMUM", 0, 36),
        ("BASICWL", 1, 182),
        ("BASIC", 10, 258),
        ("EN16931", 10, 291),
        ("EXTENDED", 102, 528),
    ];
    assert_eq!(streamed, expected);

    let plain = EN16931.schematron()?.rule_set(&*RESOLVER, false, None)?;
    assert_eq!(
        Streamed::of(&plain),
        Streamed {
            indexes: 0,
            expressions: 0
        }
    );

    Ok(())
}

#[test]
fn the_oracle_resolver_rejects_other_uris() -> Result<(), Box<dyn Error>> {
    let lists = PROFILES[0].code_lists()?;
    let name = "FACTUR-X_MINIMUM_codedb.xml";

    let served = oracle_eval(&lists.oracle, &format!("count(document('{name}')//cl)"));
    let other = oracle_eval(&lists.oracle, "document('FACTUR-X_BASIC_codedb.xml')");

    assert_eq!(served, Ok(vec!["8".into()]));
    assert_eq!(other.err().map(|error| error.code), Some("FODC0002"));

    Ok(())
}

/// One Factur-X profile: its directory, the snapshot name, the spelling of the `.sch` file and the
/// code list compiled in for the oracle.
struct Profile {
    dir: &'static str,
    name: &'static str,
    file: &'static str,
    codedb: &'static str,
}

impl Profile {
    /// The Schematron file of the profile.
    fn schematron(&self) -> Result<SchematronMeta, Box<dyn Error>> {
        load_schematron(
            &PathBuf::from(FACTUR_X)
                .join("schema")
                .join(self.dir)
                .join(format!("FACTUR-X_{}.sch", self.file)),
        )
    }

    /// The code list file of the profile as `document()` of the streams and of the oracle.
    fn code_lists(&self) -> Result<CodeLists, Box<dyn Error>> {
        let base = PathBuf::from(FACTUR_X).join("schema").join(self.dir);
        let name = format!("FACTUR-X_{}_codedb.xml", self.file);

        Ok(CodeLists {
            stream: FileResolver::new(&base).with_document(&name)?,
            oracle: OracleFile::new(&name, self.codedb)?,
        })
    }

    /// The Schematron file and the code lists of the profile.
    fn load(&self) -> Result<(SchematronMeta, CodeLists), Box<dyn Error>> {
        Ok((self.schematron()?, self.code_lists()?))
    }
}

fn load(example: &str) -> Result<String, Box<dyn Error>> {
    Ok(read_to_string(
        PathBuf::from(FACTUR_X).join("examples").join(example),
    )?)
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

fn winning_rules(schema: &SchematronMeta, xml: &str) -> Result<Vec<usize>, Box<dyn Error>> {
    Ok(Backend::Projection
        .run(schema, xml)?
        .into_iter()
        .map(|outcome| outcome.id.rule)
        .collect())
}

/// The accumulators peak on the example with about `items` line items.
fn peak_with_items(
    schema: &SchematronMeta,
    lists: &CodeLists,
    example: &str,
    items: usize,
) -> Result<Option<usize>, Box<dyn Error>> {
    let xml = with_line_items(example, items)?;

    Backend::Accumulators.peak_nodes_with(schema, &xml, lists.documents())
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

/// Evaluates `source` on a small `roxmltree` document and returns the atomized items as text.
fn oracle_eval(oracle: &OracleFile, source: &str) -> Result<Vec<String>, EvalError> {
    let document =
        RoxDocument::parse("<r/>").map_err(|error| EvalError::new("TEST", error.to_string()))?;

    eval_on(oracle, RoxNode::root(&document), source)
}

/// The code lists of one profile: the file as `document()` of the streams and of the oracle.
#[derive(Debug)]
struct CodeLists {
    stream: FileResolver,
    oracle: OracleFile,
}

impl CodeLists {
    fn documents(&self) -> Documents<'_> {
        Documents {
            stream: &self.stream,
            oracle: &self.oracle,
        }
    }
}

const PROFILES: [Profile; 5] = [
    Profile {
        dir: "0 1.09.2 MINIMUM",
        name: "MINIMUM",
        file: "MINIMUM",
        codedb: include_str!(
            "../schema/factur_x/schema/0 1.09.2 MINIMUM/FACTUR-X_MINIMUM_codedb.xml"
        ),
    },
    Profile {
        dir: "1 1.09.2 BASICWL",
        name: "BASICWL",
        file: "BASIC-WL",
        codedb: include_str!(
            "../schema/factur_x/schema/1 1.09.2 BASICWL/FACTUR-X_BASIC-WL_codedb.xml"
        ),
    },
    Profile {
        dir: "2 1.09.2 BASIC",
        name: "BASIC",
        file: "BASIC",
        codedb: include_str!("../schema/factur_x/schema/2 1.09.2 BASIC/FACTUR-X_BASIC_codedb.xml"),
    },
    Profile {
        dir: "3 1.09.2 EN16931",
        name: "EN16931",
        file: "EN16931",
        codedb: include_str!(
            "../schema/factur_x/schema/3 1.09.2 EN16931/FACTUR-X_EN16931_codedb.xml"
        ),
    },
    Profile {
        dir: "4 1.09.2 EXTENDED",
        name: "EXTENDED",
        file: "EXTENDED",
        codedb: include_str!(
            "../schema/factur_x/schema/4 1.09.2 EXTENDED/FACTUR-X_EXTENDED_codedb.xml"
        ),
    },
];

/// The profile the single-profile tests run on.
const EN16931: &Profile = &PROFILES[3];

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

/// EXTENDED is not flat: line-level references to the header and joins between line items keep
/// a few nodes per line item to the end of the document.
const EXTENDED_NODES_PER_100_LINE_ITEMS: usize = 1300;
