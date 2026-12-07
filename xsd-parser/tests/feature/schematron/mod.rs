#![cfg(not(feature = "update-expectations"))]

use std::fs::read_to_string;
use std::path::Path;

use xsd_parser::models::schema::sch::{PatternContent, RuleContent, Schema, SchemaContent};
use xsd_parser_types::quick_xml::{DeserializeSync, SliceReader};

const FACTUR_X_SCHEMAS: [&str; 5] = [
    "tests/schema/factur_x/schema/0 1.07.2 MINIMUM/Factur-X_1.07.3_MINIMUM.sch",
    "tests/schema/factur_x/schema/1 1.07.2 BASICWL/Factur-X_1.07.3_BASICWL.sch",
    "tests/schema/factur_x/schema/2 1.07.2 BASIC/Factur-X_1.07.3_BASIC.sch",
    "tests/schema/factur_x/schema/3 1.07.2 EN16931/Factur-X_1.07.3_EN16931.sch",
    "tests/schema/factur_x/schema/4 1.07.2 EXTENDED/Factur-X_1.07.3_EXTENDED.sch",
];

#[test]
fn factur_x_schematron_deserializes() {
    let mut patterns = 0;
    let mut rules = 0;
    let mut lets = 0;
    let mut asserts = 0;
    let mut reports = 0;
    let mut namespaces = 0;
    let mut xslt2 = 0;

    for path in FACTUR_X_SCHEMAS {
        let text = read_to_string(Path::new(path)).unwrap();
        let schema = Schema::deserialize(&mut SliceReader::new(&text)).unwrap();

        xslt2 += usize::from(schema.query_binding.as_deref() == Some("xslt2"));

        for item in &schema.content {
            match item {
                SchemaContent::Ns(_) => namespaces += 1,
                SchemaContent::Pattern(pattern) => {
                    patterns += 1;

                    for item in &pattern.content {
                        let PatternContent::Rule(rule) = item else {
                            continue;
                        };
                        rules += 1;

                        for item in &rule.content {
                            match item {
                                RuleContent::Let(_) => lets += 1,
                                RuleContent::Assert(_) => asserts += 1,
                                RuleContent::Report(_) => reports += 1,
                                _ => (),
                            }
                        }
                    }
                }
                _ => (),
            }
        }
    }

    assert_eq!(
        (patterns, rules, lets, asserts, reports, namespaces, xslt2),
        (243, 1743, 344, 1998, 837, 20, 5)
    );
}
