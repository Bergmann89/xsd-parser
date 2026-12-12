//! The conversion of a Schematron schema into a rule set: how results address the schema, and
//! what is rejected with which place.

use std::collections::BTreeSet;
use std::error::Error;

use xsd_parser::models::meta::{SchematronError, SchematronItem, SchematronMeta};
use xsd_parser_types::quick_xml::validator::RuleSet;
use xsd_parser_types::xpath::CompileError;

use crate::utils::validator::backend::{check, ok, Backend};
use crate::utils::validator::schematron::{parse, schema, SchRule};
use crate::utils::validator::{run_with, RESOLVER};

#[test]
fn tests_are_numbered_across_assert_and_report() -> Result<(), Box<dyn Error>> {
    let schema = parse(&format!(
        r#"<schema {SCHEMA}>
            <pattern><rule context="/r">
                <assert test="true()"/><report test="false()"/><assert test="1 = 1"/>
            </rule></pattern>
            <pattern><rule context="/r"><report test="true()"/></rule></pattern>
        </schema>"#
    ))?;

    check(
        &schema,
        "<r/>",
        &[
            ok(0, 0, 0, "/r[1]", true),
            ok(0, 0, 1, "/r[1]", false),
            ok(0, 0, 2, "/r[1]", true),
            ok(1, 0, 0, "/r[1]", true),
        ],
    )
}

#[test]
fn an_empty_pattern_keeps_the_group_index() -> Result<(), Box<dyn Error>> {
    let schema = parse(&format!(
        r#"<schema {SCHEMA}>
            <pattern/>
            <pattern><rule context="/r"><assert test="true()"/></rule></pattern>
        </schema>"#
    ))?;

    check(&schema, "<r/>", &[ok(1, 0, 0, "/r[1]", true)])
}

#[test]
fn ns_reaches_the_tests() -> Result<(), Box<dyn Error>> {
    let schema = parse(&format!(
        r#"<schema {SCHEMA}>
            <ns prefix="p" uri="urn:x"/>
            <pattern><rule context="/p:r"><assert test="p:a = 1"/></rule></pattern>
        </schema>"#
    ))?;

    check(
        &schema,
        r#"<p:r xmlns:p="urn:x"><p:a>1</p:a></p:r>"#,
        &[ok(0, 0, 0, "/p:r[1]", true)],
    )
}

#[test]
fn the_default_phase_selects_its_patterns() -> Result<(), Box<dyn Error>> {
    let schema = parse(&format!(
        r#"<schema {SCHEMA} defaultPhase="only">
            <phase id="only"><active pattern="second"/></phase>
            <pattern id="first"><rule context="/r"><assert test="true()"/></rule></pattern>
            <pattern id="second"><rule context="/r"><assert test="false()"/></rule></pattern>
        </schema>"#
    ))?;

    check(&schema, "<r/>", &[ok(0, 0, 0, "/r[1]", false)])
}

#[test]
fn new_and_with_accumulators_agree() -> Result<(), Box<dyn Error>> {
    let schema = schema(vec![vec![SchRule::new(
        "//l",
        &[],
        &["count(v) = 2", "@a = 'x'"],
    )]]);
    let xml = r#"<r><l a="x"><v/><v/></l><l a="y"><v/></l></r>"#;

    let projection = Backend::Projection.run(&schema, xml)?;
    assert_eq!(
        projection,
        [
            ok(0, 0, 0, "/r[1]/l[1]", true),
            ok(0, 0, 1, "/r[1]/l[1]", true),
            ok(0, 0, 0, "/r[1]/l[2]", false),
            ok(0, 0, 1, "/r[1]/l[2]", false),
        ]
    );
    assert_eq!(Backend::Accumulators.run(&schema, xml)?, projection);

    Ok(())
}

#[test]
fn ids_and_errors_use_pattern_and_rule_indices() -> Result<(), Box<dyn Error>> {
    let schema = parse(&format!(
        r#"<schema {SCHEMA}>
            <pattern>
                <rule context="/r/a"><assert test="true()"/></rule>
                <rule context="/r/b"><assert test="true()"/></rule>
            </pattern>
            <pattern>
                <rule context="/r/a"><assert test="true()"/></rule>
                <rule context="/r/b"><assert test="true()"/><report test="false()"/></rule>
            </pattern>
        </schema>"#
    ))?;

    check(
        &schema,
        "<r><a/><b/></r>",
        &[
            ok(0, 0, 0, "/r[1]/a[1]", true),
            ok(1, 0, 0, "/r[1]/a[1]", true),
            ok(0, 1, 0, "/r[1]/b[1]", true),
            ok(1, 1, 0, "/r[1]/b[1]", true),
            ok(1, 1, 1, "/r[1]/b[1]", false),
        ],
    )?;

    let rows = [
        (
            r#"<assert test="true()"/><report test="false()"/><assert test="1 +"/>"#,
            Got::Parse(SchematronItem::Test {
                pattern: 1,
                rule: 1,
                test: 2,
            }),
        ),
        (
            r#"<let name="a" value="1"/><let name="a" value="2"/>"#,
            Got::Unsupported(
                SchematronItem::Let {
                    pattern: 1,
                    rule: 1,
                    index: 1,
                },
                "duplicate let name",
            ),
        ),
    ];
    for (body, expected) in rows {
        let text = format!(
            r#"<schema {SCHEMA}>
                <pattern><rule context="a"/></pattern>
                <pattern><rule context="a"/><rule context="b">{body}</rule></pattern>
            </schema>"#
        );
        assert_eq!(Got::of(&parse(&text)?), expected, "{text}");
    }

    Ok(())
}

#[test]
fn lets_are_incremental_and_scoped_per_rule() -> Result<(), Box<dyn Error>> {
    let schema = parse(&format!(
        r#"<schema {SCHEMA}>
            <pattern>
                <rule context="/r">
                    <let name="a" value="count(l)"/><let name="b" value="$a + 1"/>
                    <assert test="$b = 4"/>
                </rule>
                <rule context="/s"><let name="a" value="5"/><assert test="$a = 5"/></rule>
            </pattern>
        </schema>"#
    ))?;

    check(
        &schema,
        "<r><l/><l/><l/></r>",
        &[ok(0, 0, 0, "/r[1]", true)],
    )?;
    check(&schema, "<s/>", &[ok(0, 1, 0, "/s[1]", true)])?;

    let leaking = parse(&format!(
        r#"<schema {SCHEMA}><pattern>
            <rule context="/r"><let name="a" value="1"/></rule>
            <rule context="/s"><assert test="$a = 1"/></rule>
        </pattern></schema>"#
    ))?;
    assert_eq!(
        Got::of(&leaking),
        Got::Compile(SchematronItem::Test {
            pattern: 0,
            rule: 1,
            test: 0,
        })
    );

    Ok(())
}

#[test]
fn two_ns_declarations_both_resolve() -> Result<(), Box<dyn Error>> {
    let schema = parse(&format!(
        r#"<schema {SCHEMA}>
            <ns prefix="p" uri="urn:x"/><ns prefix="q" uri="urn:y"/>
            <pattern><rule context="/p:r"><assert test="q:a = 1"/></rule></pattern>
        </schema>"#
    ))?;

    check(
        &schema,
        r#"<p:r xmlns:p="urn:x" xmlns:q="urn:y"><q:a>1</q:a></p:r>"#,
        &[ok(0, 0, 0, "/p:r[1]", true)],
    )
}

#[test]
fn an_undeclared_prefix_is_a_compile_error() -> Result<(), Box<dyn Error>> {
    let rows = [
        (r#"<rule context="/p:r"/>"#, RULE),
        (
            r#"<rule context="/r"><assert test="p:a = 1"/></rule>"#,
            SchematronItem::Test {
                pattern: 0,
                rule: 0,
                test: 0,
            },
        ),
    ];

    for (rule, at) in rows {
        let text = format!("<schema {SCHEMA}><pattern>{rule}</pattern></schema>");
        assert_eq!(Got::of(&parse(&text)?), Got::Compile(at), "{text}");
    }

    Ok(())
}

#[test]
fn unsupported_schema_and_pattern_constructs_name_their_item() -> Result<(), Box<dyn Error>> {
    use Got::{Converted, Unsupported};

    let rows = [
        (r#" queryBinding="xslt""#, "", Converted),
        (r#" queryBinding="xslt2""#, "", Converted),
        ("", "", Converted),
        (
            "",
            r#"<let name="a" value="1"/>"#,
            Unsupported(SchematronItem::SchemaLet { index: 0 }, "let"),
        ),
        (
            "",
            r#"<pattern><let name="a" value="1"/></pattern>"#,
            Unsupported(
                SchematronItem::PatternLet {
                    pattern: 0,
                    index: 0,
                },
                "let",
            ),
        ),
        (
            "",
            r#"<pattern documents="x"/>"#,
            Unsupported(SchematronItem::Documents { pattern: 0 }, "documents"),
        ),
    ];

    for (attributes, body, expected) in rows {
        let text = format!("<schema {SCHEMA}{attributes}>{body}</schema>");
        assert_eq!(Got::of(&parse(&text)?), expected, "{text}");
    }

    Ok(())
}

#[test]
fn unsupported_rule_constructs_name_their_item() -> Result<(), Box<dyn Error>> {
    use Got::{Compile, Parse, Unsupported};

    let rows = [
        (
            r#"<pattern><rule context="a"><let name="p:a" value="1"/></rule></pattern>"#,
            Unsupported(let_at(0), "prefixed let name"),
        ),
        (
            r#"<pattern><rule context="a"><let name="a" value="1"/><let name="a" value="2"/></rule></pattern>"#,
            Unsupported(let_at(1), "duplicate let name"),
        ),
        (
            r#"<pattern><rule context="a"><let name="a" value="$b"/><let name="b" value="1"/></rule></pattern>"#,
            Compile(let_at(0)),
        ),
        (
            r#"<pattern><rule context="a"><assert test="true()"/><report test="1 +"/></rule></pattern>"#,
            Parse(SchematronItem::Test {
                pattern: 0,
                rule: 0,
                test: 1,
            }),
        ),
        (r#"<pattern><rule context="1 +"/></pattern>"#, Parse(RULE)),
        (
            r#"<pattern><rule context="a"><assert test="unknown()"/></rule></pattern>"#,
            Compile(SchematronItem::Test {
                pattern: 0,
                rule: 0,
                test: 0,
            }),
        ),
    ];

    for (body, expected) in rows {
        let text = format!("<schema {SCHEMA}>{body}</schema>");
        assert_eq!(Got::of(&parse(&text)?), expected, "{text}");
    }

    Ok(())
}

#[test]
fn items_and_errors_display_their_place() {
    let rows = [
        (SchematronItem::Schema, "schema"),
        (PATTERN, "pattern 0"),
        (SchematronItem::Pattern { pattern: 2 }, "pattern 2"),
        (
            SchematronItem::Context {
                pattern: 2,
                rule: 5,
            },
            "pattern 2, rule 5",
        ),
        (
            SchematronItem::Let {
                pattern: 2,
                rule: 5,
                index: 0,
            },
            "pattern 2, rule 5, let 0",
        ),
        (
            SchematronItem::Test {
                pattern: 2,
                rule: 5,
                test: 1,
            },
            "pattern 2, rule 5, test 1",
        ),
    ];
    for (item, text) in rows {
        assert_eq!(item.to_string(), text);
    }

    let error = SchematronError::Unsupported {
        at: RULE,
        construct: "extends",
    };
    assert_eq!(
        error.to_string(),
        "pattern 0, rule 0: not supported: extends"
    );
}

/// What a conversion gave, without the error sources.
#[derive(Debug, PartialEq, Eq)]
enum Got {
    Converted,
    Unsupported(SchematronItem, &'static str),
    Parse(SchematronItem),
    Compile(SchematronItem),
}

impl Got {
    fn of(meta: &SchematronMeta) -> Self {
        match meta.rule_set(&*RESOLVER, false, None) {
            Ok(_) => Self::Converted,
            Err(SchematronError::Unsupported { at, construct }) => Self::Unsupported(at, construct),
            Err(SchematronError::Parse { at, .. }) => Self::Parse(at),
            Err(SchematronError::Compile { at, .. }) => Self::Compile(at),
            Err(error) => panic!("unexpected error: {error}"),
        }
    }
}

#[test]
fn a_missing_param_is_an_undeclared_variable() -> Result<(), Box<dyn Error>> {
    let meta = parse(&format!(
        r#"<schema {SCHEMA}>
            <pattern abstract="true" id="abs">
                <rule context="/r"><assert test="$p"/></rule>
            </pattern>
            <pattern is-a="abs" id="inst"/>
        </schema>"#
    ))?;

    let Err(SchematronError::Compile { at, source }) = meta.rule_set(&*RESOLVER, false, None)
    else {
        panic!("expected a compile error");
    };
    assert_eq!(
        at,
        SchematronItem::Test {
            pattern: 0,
            rule: 0,
            test: 0
        }
    );
    let CompileError::UndeclaredVariable { name } = source else {
        panic!("expected an undeclared variable, got {source:?}");
    };
    assert_eq!(name.local, "p");

    Ok(())
}

#[test]
fn phase_selection() -> Result<(), Box<dyn Error>> {
    let rows: [Row; 6] = [
        (None, None, Some(&["a", "b", "c"])),
        (Some("ph"), None, Some(&["b", "c"])),
        (Some("ph"), Some("#DEFAULT"), Some(&["b", "c"])),
        (Some("ph"), Some("#ALL"), Some(&["a", "b", "c"])),
        (None, Some("ph"), Some(&["b", "c"])),
        (None, Some("nope"), None),
    ];

    for (default, phase, expected) in rows {
        let default = default.map_or_else(String::new, |x| format!(r#" defaultPhase="{x}""#));
        let meta = parse(&phase_schema(
            &default,
            r#"<active pattern="b"/><active pattern="c"/>"#,
        ))?;
        match (meta.rule_set(&*RESOLVER, false, phase), expected) {
            (Ok(set), Some(expected)) => {
                assert_eq!(
                    fired(&set)?,
                    expected.iter().map(|x| (*x).to_owned()).collect()
                );
            }
            (Err(SchematronError::UnknownPhase { id }), None) => {
                assert_eq!(Some(id.as_str()), phase);
            }
            (other, _) => panic!("{default:?} {phase:?}: unexpected {other:?}"),
        }
    }

    Ok(())
}

#[test]
fn active_twice_selects_once() -> Result<(), Box<dyn Error>> {
    let meta = parse(&phase_schema(
        "",
        r#"<active pattern="b"/><active pattern="b"/>"#,
    ))?;

    assert_eq!(
        fired(&meta.rule_set(&*RESOLVER, false, Some("ph"))?)?,
        BTreeSet::from(["b".to_owned()])
    );

    Ok(())
}

/// `(defaultPhase, phase argument, fired patterns)`, no patterns for an unknown phase.
type Row = (
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static [&'static str]>,
);

fn phase_schema(attributes: &str, active: &str) -> String {
    let patterns = ["a", "b", "c"].map(|id| {
        format!(
            r#"<pattern id="{id}"><rule context="/r/{id}"><assert test="false()"/></rule></pattern>"#
        )
    });

    format!(
        r#"<schema {SCHEMA}{attributes}><phase id="ph">{active}</phase>{}</schema>"#,
        patterns.concat()
    )
}

/// The patterns whose test failed on `<r><a/><b/><c/></r>`, named by the element of their context.
fn fired(set: &RuleSet) -> Result<BTreeSet<String>, Box<dyn Error>> {
    Ok(run_with(set, None, "<r><a/><b/><c/></r>")?
        .into_iter()
        .filter(|result| result.3 == Ok(false))
        .map(|result| {
            result
                .2
                .trim_start_matches("/r[1]/")
                .trim_end_matches("[1]")
                .to_owned()
        })
        .collect())
}

const PATTERN: SchematronItem = SchematronItem::Pattern { pattern: 0 };
const RULE: SchematronItem = SchematronItem::Context {
    pattern: 0,
    rule: 0,
};
const fn let_at(index: usize) -> SchematronItem {
    SchematronItem::Let {
        pattern: 0,
        rule: 0,
        index,
    }
}

const SCHEMA: &str = r#"xmlns="http://purl.oclc.org/dsdl/schematron""#;
