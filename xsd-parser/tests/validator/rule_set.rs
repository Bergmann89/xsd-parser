//! The conversion of a Schematron schema into a rule set: how results address the schema, and
//! what is rejected with which place.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Write;

use xsd_parser::models::meta::{SchematronError, SchematronItem, SchematronMeta};
use xsd_parser_runtime::document::Node;
use xsd_parser_runtime::quick_xml::validator::{
    Finding, FindingKind, RuleResult, RuleSet, RuleSink, TestKind,
};
use xsd_parser_runtime::xpath::{
    CompileError, DynamicContext, EvalError, FunctionResolver, FunctionSignatures, QName, Sequence,
};

use crate::utils::validator::{
    backend::{check, Outcome},
    schematron::parse,
    {feed, run_with, RESOLVER},
};

/// The outcomes of `$meta` on `$xml` for `$phase`, which both strategies have to agree on.
macro_rules! stream_outcomes {
    ($meta:expr, $phase:expr, $xml:expr) => {{
        let [projection, accumulators] = both_outcomes($meta, $phase, $xml)?;
        assert_eq!(projection, accumulators);

        projection
    }};
}

/// The error `$meta` converts to, which both strategies have to agree on.
macro_rules! conversion_error {
    ($meta:expr) => {{
        let [projection, accumulators] = both_conversion_errors($meta)?;
        assert_eq!(projection.to_string(), accumulators.to_string());

        projection
    }};
}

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
            Outcome::ok(0, 0, 0, "/r[1]", true),
            Outcome::ok(0, 0, 1, "/r[1]", false),
            Outcome::ok(0, 0, 2, "/r[1]", true),
            Outcome::ok(1, 0, 0, "/r[1]", true),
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

    check(&schema, "<r/>", &[Outcome::ok(1, 0, 0, "/r[1]", true)])
}

#[test]
fn every_ns_reaches_the_tests() -> Result<(), Box<dyn Error>> {
    let schema = parse(&format!(
        r#"<schema {SCHEMA}>
            <ns prefix="p" uri="urn:x"/><ns prefix="q" uri="urn:y"/>
            <pattern><rule context="/p:r"><assert test="p:a = 1 and q:a = 1"/></rule></pattern>
        </schema>"#
    ))?;

    check(
        &schema,
        r#"<p:r xmlns:p="urn:x" xmlns:q="urn:y"><p:a>1</p:a><q:a>1</q:a></p:r>"#,
        &[Outcome::ok(0, 0, 0, "/p:r[1]", true)],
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

    check(&schema, "<r/>", &[Outcome::ok(0, 0, 0, "/r[1]", false)])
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
            Outcome::ok(0, 0, 0, "/r[1]/a[1]", true),
            Outcome::ok(1, 0, 0, "/r[1]/a[1]", true),
            Outcome::ok(0, 1, 0, "/r[1]/b[1]", true),
            Outcome::ok(1, 1, 0, "/r[1]/b[1]", true),
            Outcome::ok(1, 1, 1, "/r[1]/b[1]", false),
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
        assert_eq!(Got::of(&parse(&text)?)?, expected, "{text}");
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
        &[Outcome::ok(0, 0, 0, "/r[1]", true)],
    )?;
    check(&schema, "<s/>", &[Outcome::ok(0, 1, 0, "/s[1]", true)])?;

    let leaking = parse(&format!(
        r#"<schema {SCHEMA}><pattern>
            <rule context="/r"><let name="a" value="1"/></rule>
            <rule context="/s"><assert test="$a = 1"/></rule>
        </pattern></schema>"#
    ))?;
    assert_eq!(
        Got::of(&leaking)?,
        Got::Compile(SchematronItem::Test {
            pattern: 0,
            rule: 1,
            test: 0,
        })
    );

    Ok(())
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
        assert_eq!(Got::of(&parse(&text)?)?, Got::Compile(at), "{text}");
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
            r#"<pattern documents="x"/>"#,
            Unsupported(SchematronItem::Documents { pattern: 0 }, "documents"),
        ),
        (
            "",
            r#"<pattern abstract="true" id="a" documents="x"/><pattern is-a="a"/>"#,
            Unsupported(SchematronItem::Documents { pattern: 0 }, "documents"),
        ),
    ];

    for (attributes, body, expected) in rows {
        let text = format!("<schema {SCHEMA}{attributes}>{body}</schema>");
        assert_eq!(Got::of(&parse(&text)?)?, expected, "{text}");
    }

    Ok(())
}

#[test]
fn foreign_elements_with_and_without_a_namespace_are_accepted() -> Result<(), Box<dyn Error>> {
    let schema = parse(&format!(
        r#"<schema {SCHEMA}>
            <local xmlns=""/><x:other xmlns:x="urn:x"/>
            <pattern><rule context="/r">
                <local xmlns=""/><x:other xmlns:x="urn:x"/><assert test="true()"/>
            </rule></pattern>
        </schema>"#
    ))?;

    check(&schema, "<r/>", &[Outcome::ok(0, 0, 0, "/r[1]", true)])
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
        assert_eq!(Got::of(&parse(&text)?)?, expected, "{text}");
    }

    Ok(())
}

#[test]
fn items_and_errors_display_their_place() {
    let rows = [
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
        return Err("expected a compile error".into());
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
        return Err(format!("expected an undeclared variable, got {source:?}").into());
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
            (other, _) => return Err(format!("{default:?} {phase:?}: unexpected {other:?}").into()),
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

#[test]
fn messages_render_value_of_and_name() -> Result<(), Box<dyn Error>> {
    let rendered = messages(
        r#"<pattern><rule context="/r/a">
            <assert test="false()">a <value-of select="@n"/> b <name/> c <name path=".."/></assert>
        </rule></pattern>"#,
        r#"<r><a n="1"/></r>"#,
    )?;

    assert_eq!(rendered, ["a 1 b a c r"]);

    Ok(())
}

#[test]
fn messages_are_evaluated_only_for_fired_tests() -> Result<(), Box<dyn Error>> {
    let body = r#"<pattern>
        <rule context="/r/a"><assert test="false()"><value-of select="t:tick()"/></assert></rule>
        <rule context="/r/b"><assert test="true()"><value-of select="t:tick()"/></assert></rule>
        <rule context="/r/c"><report test="false()"><value-of select="t:tick()"/></report></rule>
    </pattern>"#;
    let xml = "<r><a/><b/><c/></r>";

    let (findings, ticks) = collect::<Vec<Finding>>(body, xml)?;
    assert_eq!((findings.len(), ticks), (1, 1));

    let (results, ticks) = collect::<Vec<RuleResult>>(body, xml)?;
    assert_eq!((results.len(), ticks), (3, 0));

    Ok(())
}

#[test]
fn message_whitespace_is_normalized() -> Result<(), Box<dyn Error>> {
    let rendered = messages(
        r#"<pattern><rule context="/r">
            <assert test="false()">
                first    line
                second <value-of select="'x  y'"/>   third
            </assert>
        </rule></pattern>"#,
        "<r/>",
    )?;

    assert_eq!(rendered, ["first line second x  y third"]);

    Ok(())
}

#[test]
fn xslt3_operators_and_comments_in_tests_and_messages() -> Result<(), Box<dyn Error>> {
    let schema = parse(&format!(
        r#"<schema {SCHEMA} queryBinding="xslt3">
            <pattern><rule context="/r/l (: every line :)">
                <assert test="count(a ! @id) = 2"/>
                <assert test="string-join(a ! string(@id), '-') || '!' = 'p-q!'"/>
                <assert test="(: line :) @n || ':' || count(a) = '1:2'"/>
                <assert test="(a ! (xs:integer(@id) + 1)) = 1"/>
            </rule></pattern>
            <pattern><rule context="/r/l">
                <assert test="false()">line <value-of select="@n || ' of ' || count(../l)"/>: <value-of select="string-join(a ! string(@id), ',')"/></assert>
            </rule></pattern>
        </schema>"#
    ))?;
    let xml = r#"<r><l n="1"><a id="p">x</a><a id="q">y</a></l><l n="2"><a id="z">y</a></l></r>"#;

    check(
        &schema,
        xml,
        &[
            Outcome::ok(0, 0, 0, "/r[1]/l[1]", true),
            Outcome::ok(0, 0, 1, "/r[1]/l[1]", true),
            Outcome::ok(0, 0, 2, "/r[1]/l[1]", true),
            Outcome::err(0, 0, 3, "/r[1]/l[1]", "FORG0001"),
            Outcome::ok(0, 0, 0, "/r[1]/l[2]", false),
            Outcome::ok(0, 0, 1, "/r[1]/l[2]", false),
            Outcome::ok(0, 0, 2, "/r[1]/l[2]", false),
            Outcome::err(0, 0, 3, "/r[1]/l[2]", "FORG0001"),
            Outcome::ok(1, 0, 0, "/r[1]/l[1]", false),
            Outcome::ok(1, 0, 0, "/r[1]/l[2]", false),
        ],
    )?;

    for accumulators in [false, true] {
        let set = schema.rule_set(&*RESOLVER, accumulators, None)?;
        let findings = feed(&set, Some(&*RESOLVER), Vec::<Finding>::new(), xml)?.finish()?;
        let fired: Vec<_> = findings
            .into_iter()
            .filter_map(|finding| match finding.kind {
                FindingKind::Fired { message, .. } => Some(message),
                _ => None,
            })
            .collect();

        assert_eq!(
            fired,
            ["", "", "", "line 1 of 2: p,q", "line 2 of 2: z"],
            "accumulators: {accumulators}"
        );
    }

    Ok(())
}

#[test]
fn diagnostics_and_properties_render_in_findings() -> Result<(), Box<dyn Error>> {
    let (findings, _) = collect::<Vec<Finding>>(
        r#"<pattern><rule context="/r/a">
            <assert test="false()" diagnostics="d" properties="p">m</assert>
        </rule></pattern>
        <diagnostics><diagnostic id="d">d text <value-of select="@n"/></diagnostic></diagnostics>
        <properties><property id="p">p text <name/></property></properties>"#,
        r#"<r><a n="1"/></r>"#,
    )?;

    let [Finding {
        kind:
            FindingKind::Fired {
                diagnostics,
                properties,
                ..
            },
        ..
    }] = &findings[..]
    else {
        return Err(format!("expected one fired finding, got {findings:?}").into());
    };

    assert_eq!(diagnostics, &["d text 1"]);
    assert_eq!(properties, &["p text a"]);

    Ok(())
}

#[test]
fn findings_hold_exactly_the_fired_and_failed_tests() -> Result<(), Box<dyn Error>> {
    let (findings, _) = collect::<Vec<Finding>>(
        r#"<pattern id="pat"><rule context="/r">
            <assert test="true()" id="ok"/>
            <assert test="false()" id="bad" flag="f" role="warn"/>
            <report test="true()" id="rep"/>
            <report test="false()" id="quiet"/>
            <assert test="xs:integer('x')" id="err"/>
        </rule></pattern>"#,
        "<r/>",
    )?;

    let mut seen = Vec::new();
    for finding in &findings {
        seen.push(match &finding.kind {
            FindingKind::Fired { test, info, .. } => ("fired", *test, info),
            FindingKind::Failed {
                test, info, error, ..
            } => {
                assert_eq!(error.code, "FORG0001");

                ("failed", *test, info)
            }
            _ => return Err(format!("unexpected kind of finding {finding:?}").into()),
        });
    }

    assert_eq!(
        seen.iter()
            .map(|(what, test, info)| (*what, *test, info.id.as_deref()))
            .collect::<Vec<_>>(),
        [
            ("fired", 1, Some("bad")),
            ("fired", 2, Some("rep")),
            ("failed", 4, Some("err")),
        ]
    );
    assert_eq!(seen[0].2.flag.as_deref(), Some("f"));
    assert_eq!(seen[0].2.role.as_deref(), Some("warn"));
    assert_eq!(seen[0].2.pattern.as_deref(), Some("pat"));
    assert_eq!(seen[1].2.kind, TestKind::Report);

    Ok(())
}

#[test]
fn one_is_a_instance_evaluates_its_substituted_let() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        r#"<pattern abstract="true" id="abs">
            <let name="x" value="$v + 1"/>
            <rule context="/r"><assert test="$x = count(a)"/></rule>
        </pattern>
        <pattern is-a="abs" id="inst"><param name="v" value="1"/></pattern>"#,
    )?;

    check(
        &meta,
        "<r><a/><a/></r>",
        &[Outcome::ok(0, 0, 0, "/r[1]", true)],
    )?;

    check(
        &meta,
        "<r><a/></r>",
        &[Outcome::ok(0, 0, 0, "/r[1]", false)],
    )
}

#[test]
fn two_instances_with_a_let_are_a_duplicate_variable() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        r#"<pattern abstract="true" id="abs">
            <let name="x" value="$v"/>
            <rule context="/r"><assert test="$x = 1"/></rule>
        </pattern>
        <pattern is-a="abs" id="one"><param name="v" value="1"/></pattern>
        <pattern is-a="abs" id="two"><param name="v" value="2"/></pattern>"#,
    )?;

    let SchematronError::DuplicateVariable {
        name,
        first,
        second,
    } = conversion_error!(&meta)
    else {
        return Err("expected a duplicate variable".into());
    };

    assert_eq!(name, "x");
    assert_eq!(
        first,
        SchematronItem::PatternLet {
            pattern: 0,
            index: 0
        }
    );
    assert_eq!(
        second,
        SchematronItem::PatternLet {
            pattern: 1,
            index: 0
        }
    );

    Ok(())
}

#[test]
fn phase_lets_bind_for_an_id_and_the_default_phase() -> Result<(), Box<dyn Error>> {
    let body = format!(
        r#"<phase id="ph"><let name="p" value="1"/><active pattern="a"/></phase>{}"#,
        rule_in_pattern("/r", &["$p = 1"]).replace("<pattern>", r#"<pattern id="a">"#)
    );

    let meta = lets_schema("", &body)?;
    assert_eq!(stream_outcomes!(&meta, Some("ph"), "<r/>"), [Ok(true)]);
    let meta = lets_schema(r#" defaultPhase="ph""#, &body)?;
    assert_eq!(stream_outcomes!(&meta, None, "<r/>"), [Ok(true)]);
    check(&meta, "<r/>", &[Outcome::ok(0, 0, 0, "/r[1]", true)])?;

    let Err(SchematronError::Compile { at, source }) =
        meta.rule_set(&*RESOLVER, false, Some("#ALL"))
    else {
        return Err("expected a compile error".into());
    };

    assert_eq!(
        at,
        SchematronItem::Test {
            pattern: 0,
            rule: 0,
            test: 0
        }
    );
    assert!(matches!(source, CompileError::UndeclaredVariable { .. }));

    Ok(())
}

#[test]
fn document_variables_through_rule_set() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        r#"<let name="c" value="3"/>
        <pattern>
            <let name="e" value="count(/r/a)"/>
            <rule context="/r/b"><assert test="$e = 2"/><assert test="$c = 3"/></rule>
        </pattern>
        <pattern>
            <let name="d" value="$e + $c"/>
            <rule context="/r/b"><assert test="$d = 5"/></rule>
        </pattern>"#,
    )?;

    check(
        &meta,
        "<r><b/><a/><a/></r>",
        &[
            Outcome::ok(0, 0, 0, "/r[1]/b[1]", true),
            Outcome::ok(0, 0, 1, "/r[1]/b[1]", true),
            Outcome::ok(1, 0, 0, "/r[1]/b[1]", true),
        ],
    )
}

#[test]
fn bare_flag_contexts() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        &format!(
            r#"<let name="isFlag" value="exists(/r/f)"/>{}{}"#,
            rule_in_pattern("/r[$isFlag]/a", &["true()"]),
            rule_in_pattern("(/r/a | /r/b)[$isFlag]", &["true()"]),
        ),
    )?;

    check(
        &meta,
        "<r><a/><b/><f/></r>",
        &[
            Outcome::ok(0, 0, 0, "/r[1]/a[1]", true),
            Outcome::ok(1, 0, 0, "/r[1]/a[1]", true),
            Outcome::ok(1, 0, 0, "/r[1]/b[1]", true),
        ],
    )?;

    check(&meta, "<r><a/><b/></r>", &[])
}

#[test]
fn flag_inside_an_and() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        &format!(
            r#"<let name="flag" value="exists(/r/f)"/>{}"#,
            rule_in_pattern("/r/a[@x and $flag]", &["true()"]),
        ),
    )?;

    check(
        &meta,
        r#"<r><a x="1"/><a/><f/></r>"#,
        &[Outcome::ok(0, 0, 0, "/r[1]/a[1]", true)],
    )?;

    check(&meta, r#"<r><a x="1"/><a/></r>"#, &[])
}

#[test]
fn a_bare_numeric_let_in_a_context_is_positional() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        &format!(
            r#"<let name="n" value="1"/>{}"#,
            rule_in_pattern("/r/a[$n]", &["true()"]),
        ),
    )?;

    let Err(SchematronError::Compile { at, source }) = meta.rule_set(&*RESOLVER, false, None)
    else {
        return Err("expected a compile error".into());
    };

    assert_eq!(at, RULE);
    assert!(
        matches!(source, CompileError::Unsupported { construct } if construct == "positional pattern predicate"),
        "{source:?}"
    );

    Ok(())
}

#[test]
fn a_marked_global_shadowed_by_a_numeric_rule_let_stays_positional() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        r#"<let name="x" value="true()"/>
        <pattern>
            <rule context="/r"><let name="x" value="2"/><assert test="count(a[$x]) = 1"/></rule>
        </pattern>
        <pattern>
            <rule context="/r"><assert test="count(a[$x]) = 3"/></rule>
        </pattern>"#,
    )?;

    check(
        &meta,
        "<r><a/><a/><a/></r>",
        &[
            Outcome::ok(0, 0, 0, "/r[1]", true),
            Outcome::ok(1, 0, 0, "/r[1]", true),
        ],
    )
}

#[test]
fn variable_read_before_its_declaration() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        &format!(
            r#"<let name="a" value="$b + 1"/><let name="b" value="count(/r/x)"/>{}"#,
            rule_in_pattern("/r", &["$a = 3"]),
        ),
    )?;

    check(
        &meta,
        "<r><x/><x/></r>",
        &[Outcome::ok(0, 0, 0, "/r[1]", true)],
    )
}

#[test]
fn a_variable_cycle() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        r#"<let name="a" value="$b"/><let name="b" value="$a"/>
        <let name="c" value="$a"/><let name="d" value="1"/>"#,
    )?;

    let SchematronError::VariableCycle { names } = conversion_error!(&meta) else {
        return Err("expected a variable cycle".into());
    };

    assert_eq!(names, ["a", "b"]);

    Ok(())
}

#[test]
fn a_duplicate_variable() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        r#"<let name="a" value="1"/>
        <pattern><let name="a" value="2"/></pattern>"#,
    )?;

    let SchematronError::DuplicateVariable {
        name,
        first,
        second,
    } = conversion_error!(&meta)
    else {
        return Err("expected a duplicate variable".into());
    };

    assert_eq!(name, "a");
    assert_eq!(first, SchematronItem::SchemaLet { index: 0 });
    assert_eq!(
        second,
        SchematronItem::PatternLet {
            pattern: 0,
            index: 0
        }
    );

    Ok(())
}

#[test]
fn a_rule_let_shadows_a_global() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        r#"<let name="v" value="1"/>
        <pattern><rule context="/r"><let name="v" value="2"/><assert test="$v = 2"/></rule></pattern>
        <pattern><rule context="/r"><assert test="$v = 1"/></rule></pattern>"#,
    )?;

    check(
        &meta,
        "<r/>",
        &[
            Outcome::ok(0, 0, 0, "/r[1]", true),
            Outcome::ok(1, 0, 0, "/r[1]", true),
        ],
    )
}

#[test]
fn a_failing_variable() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        "",
        &format!(
            r#"<let name="f" value="xs:integer('x')"/>{}{}"#,
            rule_in_pattern("/r", &["$f = 1", "true()"]),
            rule_in_pattern("/r/a[@x = $f]", &["true()"]),
        ),
    )?;

    check(
        &meta,
        r#"<r><a x="1"/></r>"#,
        &[
            Outcome::err(0, 0, 0, "/r[1]", "FORG0001"),
            Outcome::ok(0, 0, 1, "/r[1]", true),
        ],
    )
}

#[test]
fn functions_evaluate() -> Result<(), Box<dyn Error>> {
    let meta = functions_schema(
        r#"<xsl:function name="u:f" as="xs:integer">
            <xsl:param name="a" as="xs:integer"/>
            <xsl:param name="b"/>
            <xsl:variable name="v" select="$a + 1"/>
            <xsl:variable name="t" as="xs:string">abc</xsl:variable>
            <xsl:choose>
                <xsl:when test="$a = 1"><xsl:sequence select="$v + string-length($t)"/></xsl:when>
                <xsl:when test="$a = 2">
                    <xsl:variable name="w" select="10"/>
                    <xsl:choose>
                        <xsl:when test="$b = 'x'"><xsl:sequence select="$w"/></xsl:when>
                        <xsl:otherwise><xsl:sequence select="$w + 1"/></xsl:otherwise>
                    </xsl:choose>
                </xsl:when>
                <xsl:otherwise><xsl:sequence select="0"/></xsl:otherwise>
            </xsl:choose>
        </xsl:function>"#,
        &rule_in_pattern(
            "/r",
            &[
                "u:f(1, 0) = 5",
                "u:f(2, 'x') = 10",
                "u:f(2, 'y') = 11",
                "u:f(3, 0) = 0",
                "u:f(3, 0) = 1",
            ],
        ),
    )?;

    check(
        &meta,
        "<r/>",
        &[
            Outcome::ok(0, 0, 0, "/r[1]", true),
            Outcome::ok(0, 0, 1, "/r[1]", true),
            Outcome::ok(0, 0, 2, "/r[1]", true),
            Outcome::ok(0, 0, 3, "/r[1]", true),
            Outcome::ok(0, 0, 4, "/r[1]", false),
        ],
    )
}

#[test]
fn a_global_in_a_body() -> Result<(), Box<dyn Error>> {
    let meta = functions_schema(
        r#"<let name="g" value="count(/r/x)"/>
        <xsl:function name="u:g"><xsl:sequence select="$g + 1"/></xsl:function>"#,
        &rule_in_pattern("/r", &["u:g() = 3"]),
    )?;

    check(
        &meta,
        "<r><x/><x/></r>",
        &[Outcome::ok(0, 0, 0, "/r[1]", true)],
    )
}

#[test]
fn a_rule_let_named_like_a_global_a_body_reads() -> Result<(), Box<dyn Error>> {
    let meta = functions_schema(
        r#"<let name="g" value="1"/>
        <xsl:function name="u:direct"><xsl:sequence select="$g"/></xsl:function>
        <xsl:function name="u:through"><xsl:sequence select="u:direct()"/></xsl:function>"#,
        r#"<pattern><rule context="/r"><let name="g" value="2"/>
            <assert test="$g = 2"/><assert test="u:direct() = 1"/><assert test="u:through() = 1"/>
        </rule></pattern>"#,
    )?;

    check(
        &meta,
        "<r/>",
        &[
            Outcome::ok(0, 0, 0, "/r[1]", true),
            Outcome::ok(0, 0, 1, "/r[1]", true),
            Outcome::ok(0, 0, 2, "/r[1]", true),
        ],
    )
}

#[test]
fn a_recursive_function() -> Result<(), Box<dyn Error>> {
    let meta = functions_schema(RECURSIVE, &rule_in_pattern("/r", &["u:f(10) = 55"]))?;

    check(&meta, "<r/>", &[Outcome::ok(0, 0, 0, "/r[1]", true)])
}

#[test]
fn a_call_past_the_depth_limit_is_a_failed_finding() -> Result<(), Box<dyn Error>> {
    let body = rule_in_pattern("/r", &["u:f(100) = 5050"]);
    let meta = functions_schema(RECURSIVE, &body)?;

    check(&meta, "<r/>", &[Outcome::err(0, 0, 0, "/r[1]", "FOER0000")])?;

    let findings = findings_of(&meta, "<r/>")?;
    let [Finding {
        kind: FindingKind::Failed { error, .. },
        ..
    }] = findings.as_slice()
    else {
        return Err(format!("expected one failed finding, got {findings:?}").into());
    };

    assert_eq!(error.code, "FOER0000");

    Ok(())
}

#[test]
fn two_functions_with_one_name_and_arity() -> Result<(), Box<dyn Error>> {
    let meta = functions_schema(
        r#"<xsl:function name="u:f"><xsl:sequence select="1"/></xsl:function>
        <xsl:function name="u:f"><xsl:sequence select="2"/></xsl:function>"#,
        "",
    )?;

    assert_eq!(
        Got::of(&meta)?,
        Got::Unsupported(
            SchematronItem::Function { index: 1 },
            "duplicate function name and arity"
        )
    );

    Ok(())
}

#[test]
fn globals_read_through_a_function_are_ordered() -> Result<(), Box<dyn Error>> {
    let meta = functions_schema(
        r#"<let name="a" value="u:f()"/><let name="b" value="count(/r/x)"/>
        <xsl:function name="u:f"><xsl:sequence select="$b + 1"/></xsl:function>"#,
        &rule_in_pattern("/r", &["$a = 3"]),
    )?;

    check(
        &meta,
        "<r><x/><x/></r>",
        &[Outcome::ok(0, 0, 0, "/r[1]", true)],
    )
}

#[test]
fn a_cycle_through_a_function() -> Result<(), Box<dyn Error>> {
    let meta = functions_schema(
        r#"<let name="b" value="u:f()"/>
        <xsl:function name="u:f"><xsl:sequence select="$b"/></xsl:function>"#,
        "",
    )?;

    let SchematronError::VariableCycle { names } = conversion_error!(&meta) else {
        return Err("expected a variable cycle".into());
    };

    assert_eq!(names, ["b"]);

    Ok(())
}

#[test]
fn a_document_end_global_read_by_a_function_delays_the_caller() -> Result<(), Box<dyn Error>> {
    let xml = "<r><x/><y/><a/></r>";
    let rules = r#"<pattern>
        <rule context="/r/x"><assert test="CALL"/></rule>
        <rule context="/r/y"><assert test="true()"/></rule>
    </pattern>"#;
    let direct = functions_schema(
        r#"<let name="last" value="count(//a)"/>"#,
        &rules.replace("CALL", "$last = 1"),
    )?;
    let called = functions_schema(
        r#"<let name="last" value="count(//a)"/>
        <xsl:function name="u:f"><xsl:sequence select="$last"/></xsl:function>"#,
        &rules.replace("CALL", "u:f() = 1"),
    )?;

    for accumulators in [false, true] {
        assert_eq!(
            rule_order(&direct, accumulators, xml)?,
            [1, 0],
            "accumulators {accumulators}"
        );
        assert_eq!(
            rule_order(&called, accumulators, xml)?,
            [1, 0],
            "accumulators {accumulators}"
        );
    }

    Ok(())
}

#[test]
fn check_iban_matches_its_hand_expanded_xpath() -> Result<(), Box<dyn Error>> {
    let meta = lets_schema(
        &format!(r#" queryBinding="xslt2" xmlns:xsl="{XSL}" xmlns:xr="xrechnung""#),
        &[
            r#"<ns prefix="xr" uri="xrechnung"/>"#,
            CHECK_IBAN,
            &rule_in_pattern("/r", &["xr:checkIBAN(string(@iban))", CHECK_IBAN_EXPANDED]),
        ]
        .concat(),
    )?;

    // The short `AA75` fits i64 (`101075` mod 97 = 1); a real IBAN has 24 digits and fails with
    // `FOCA0003` until big integers are supported.
    let rows = [
        (
            "AA75",
            [
                Outcome::ok(0, 0, 0, "/r[1]", true),
                Outcome::ok(0, 0, 1, "/r[1]", true),
            ],
        ),
        (
            "AA00",
            [
                Outcome::ok(0, 0, 0, "/r[1]", false),
                Outcome::ok(0, 0, 1, "/r[1]", false),
            ],
        ),
        (
            "DE89370400440532013000",
            [
                Outcome::err(0, 0, 0, "/r[1]", "FOCA0003"),
                Outcome::err(0, 0, 1, "/r[1]", "FOCA0003"),
            ],
        ),
    ];
    for (iban, expected) in rows {
        check(&meta, &format!(r#"<r iban="{iban}"/>"#), &expected)?;
    }

    Ok(())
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
    fn of(meta: &SchematronMeta) -> Result<Self, SchematronError> {
        match meta.rule_set(&*RESOLVER, false, None) {
            Ok(_) => Ok(Self::Converted),
            Err(SchematronError::Unsupported { at, construct }) => {
                Ok(Self::Unsupported(at, construct))
            }
            Err(SchematronError::Parse { at, .. }) => Ok(Self::Parse(at)),
            Err(SchematronError::Compile { at, .. }) => Ok(Self::Compile(at)),
            Err(error) => Err(error),
        }
    }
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

const fn let_at(index: usize) -> SchematronItem {
    SchematronItem::Let {
        pattern: 0,
        rule: 0,
        index,
    }
}

/// Counts the calls of `t:tick()`, the function the message tests use to see what is evaluated.
#[derive(Debug, Default)]
struct Ticks(Cell<usize>);

impl FunctionSignatures for Ticks {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new("urn:t", "tick") && arity == 0
    }
}

impl<'a> FunctionResolver<'a, Node<'a>> for Ticks {
    fn call(
        &'a self,
        _name: &QName,
        _args: &[Sequence<Node<'a>>],
        _ctx: &DynamicContext<'a, Node<'a>>,
    ) -> Result<Sequence<Node<'a>>, EvalError> {
        self.0.set(self.0.get() + 1);

        Ok(Sequence::from(String::new()))
    }
}

/// Runs the Schematron `body` on `xml` and returns what `TSink` collected and how often `t:tick()`
/// was called.
fn collect<TSink>(body: &str, xml: &str) -> Result<(TSink, usize), Box<dyn Error>>
where
    TSink: RuleSink + Default,
{
    let schema = parse(&format!(
        r#"<schema {SCHEMA}><ns prefix="t" uri="urn:t"/>{body}</schema>"#
    ))?;
    let ticks = Ticks::default();
    let set = schema.rule_set(&ticks, false, None)?;
    let sink = feed(&set, Some(&ticks), TSink::default(), xml)?.finish()?;

    Ok((sink, ticks.0.get()))
}

fn messages(body: &str, xml: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let (findings, _) = collect::<Vec<Finding>>(body, xml)?;

    Ok(findings
        .into_iter()
        .filter_map(|finding| match finding.kind {
            FindingKind::Fired { message, .. } => Some(message),
            _ => None,
        })
        .collect())
}

/// The schema with `body` after its namespace declaration.
fn lets_schema(attributes: &str, body: &str) -> Result<SchematronMeta, Box<dyn Error>> {
    parse(&format!("<schema {SCHEMA}{attributes}>{body}</schema>"))
}

/// A rule `context` in its own pattern with the `assert`s `tests`.
fn rule_in_pattern(context: &str, tests: &[&str]) -> String {
    let tests = tests.iter().fold(String::new(), |mut text, test| {
        let _ = write!(text, r#"<assert test="{test}"/>"#);
        text
    });

    format!(r#"<pattern><rule context="{context}">{tests}</rule></pattern>"#)
}

/// The result of every test as a boolean or the code of its error.
type Verdicts = Vec<Result<bool, String>>;

/// The outcomes of `meta` on `xml` for `phase` on the projection and on the accumulators, errors
/// as their codes.
fn both_outcomes(
    meta: &SchematronMeta,
    phase: Option<&str>,
    xml: &str,
) -> Result<[Verdicts; 2], Box<dyn Error>> {
    Ok([
        phase_outcomes(meta, phase, xml, false)?,
        phase_outcomes(meta, phase, xml, true)?,
    ])
}

fn phase_outcomes(
    meta: &SchematronMeta,
    phase: Option<&str>,
    xml: &str,
    accumulators: bool,
) -> Result<Verdicts, Box<dyn Error>> {
    let set = meta.rule_set(&*RESOLVER, accumulators, phase)?;

    Ok(run_with(&set, None, xml)?
        .into_iter()
        .map(|result| result.3.map_err(|error| error.code.to_owned()))
        .collect())
}

/// The errors `meta` converts to on the projection and on the accumulators.
fn both_conversion_errors(meta: &SchematronMeta) -> Result<[SchematronError; 2], Box<dyn Error>> {
    let [projection, accumulators] =
        [false, true].map(|accumulators| meta.rule_set(&*RESOLVER, accumulators, None).err());

    Ok([
        projection.ok_or("converted")?,
        accumulators.ok_or("converted")?,
    ])
}

fn rule_order(
    meta: &SchematronMeta,
    accumulators: bool,
    xml: &str,
) -> Result<Vec<usize>, Box<dyn Error>> {
    let set = meta.rule_set(&*RESOLVER, accumulators, None)?;

    Ok(run_with(&set, None, xml)?
        .into_iter()
        .map(|result| result.0.rule)
        .collect())
}

const RULE: SchematronItem = SchematronItem::Context {
    pattern: 0,
    rule: 0,
};

const SCHEMA: &str = r#"xmlns="http://purl.oclc.org/dsdl/schematron""#;

/// `xr:checkIBAN` as `XRechnung` v2.6.0 ships it in
/// `src/validation/schematron/ubl/XRechnung-UBL-validation.sch` (Apache 2.0), and the structural
/// regex of its `common.sch` as the global `XR-IBAN-REGEX` the body reads.
const CHECK_IBAN: &str = r#"<let name="XR-IBAN-REGEX" value="'^[A-Z]{2}[0-9]{2}[a-zA-Z0-9]{0,30}$'"/>
  <xsl:function name="xr:checkIBAN" as="xs:boolean">
    <xsl:param name="iban" as="xs:string"/>
    <xsl:variable name="normalizedIban" select="normalize-space(replace($iban, '([\s])', ''))"/>
    <xsl:sequence select="matches($normalizedIban, $XR-IBAN-REGEX) and
                          xs:integer(string-join(for $cp in string-to-codepoints(concat(substring($normalizedIban,5),upper-case(substring($normalizedIban,1,2)),substring($normalizedIban,3,2))) return (if($cp > 64) then string($cp - 55) else string($cp - 48)),'')) mod 97 = 1"/>
  </xsl:function>"#;

/// The same check as one expression, `$iban` bound by a `let`.
const CHECK_IBAN_EXPANDED: &str = "let $normalizedIban := normalize-space(replace(string(@iban), '([\\s])', '')) return matches($normalizedIban, $XR-IBAN-REGEX) and xs:integer(string-join(for $cp in string-to-codepoints(concat(substring($normalizedIban,5),upper-case(substring($normalizedIban,1,2)),substring($normalizedIban,3,2))) return (if($cp > 64) then string($cp - 55) else string($cp - 48)),'')) mod 97 = 1";

/// The schema with the XSLT 2 binding and the `xsl` and `u` prefixes, `functions` before `body`.
fn functions_schema(functions: &str, body: &str) -> Result<SchematronMeta, Box<dyn Error>> {
    lets_schema(
        &format!(r#" queryBinding="xslt2" xmlns:xsl="{XSL}" xmlns:u="urn:u""#),
        &format!(r#"<ns prefix="u" uri="urn:u"/>{functions}{body}"#),
    )
}

/// The findings of `meta` on `xml`.
fn findings_of(meta: &SchematronMeta, xml: &str) -> Result<Vec<Finding>, Box<dyn Error>> {
    let set = meta.rule_set(&*RESOLVER, false, None)?;

    Ok(feed(&set, None, Vec::new(), xml)?.finish()?)
}

/// `u:f($n)` is the sum of `1` to `$n`.
const RECURSIVE: &str = r#"<xsl:function name="u:f" as="xs:integer">
    <xsl:param name="n" as="xs:integer"/>
    <xsl:choose>
        <xsl:when test="$n le 0"><xsl:sequence select="0"/></xsl:when>
        <xsl:otherwise><xsl:sequence select="$n + u:f($n - 1)"/></xsl:otherwise>
    </xsl:choose>
</xsl:function>"#;

const XSL: &str = "http://www.w3.org/1999/XSL/Transform";
