use std::error::Error as StdError;

use xsd_parser::models::meta::{
    DiagnosticMeta, FunctionBody, FunctionMeta, FunctionParam, FunctionResult, FunctionValue,
    FunctionVariable, LetMeta, MessagePart, PhaseMeta, SchematronMeta,
};
use xsd_parser::models::schema::sch::Ns;
use xsd_parser::pipeline::interpreter::{Error, ResolveErrorKind};
use xsd_parser::{Interpreter, Parser, Schemas};

use super::{ISO, RESOLVE};

const XSL: &str = "http://www.w3.org/1999/XSL/Transform";

/// Pattern id and the rules of a pattern: context and the ids (or tests) of the tests.
type Shape<'a> = Vec<(Option<&'a str>, Vec<(&'a str, Vec<&'a str>)>)>;

#[test]
fn include_puts_the_target_at_each_site() -> Result<(), Box<dyn StdError>> {
    let meta = resolve("sites.sch")?;

    assert_eq!(
        shape(&meta),
        [
            (Some("inc-p"), vec![("a", vec!["1"])]),
            (Some("p"), vec![("inc-r", vec!["1"])]),
            (Some("q"), vec![("r", vec!["inc-a"])]),
        ]
    );
    assert_eq!(
        meta.phases,
        [PhaseMeta {
            id: "ph".into(),
            lets: vec![],
            active: vec!["p".into()],
        }]
    );
    assert_eq!(
        meta.diagnostics,
        [DiagnosticMeta {
            id: "inc-d".into(),
            message: vec![MessagePart::Text { text: "d".into() }],
        }]
    );

    Ok(())
}

#[test]
fn a_misfit_include_is_misplaced() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_error("misplaced_pattern.sch")?,
        ResolveErrorKind::MisplacedInclude {
            href: "frag/pattern.sch".into(),
            site: "rule",
            target: "pattern",
        }
    );
    assert_eq!(
        resolve_error("misplaced_schema.sch")?,
        ResolveErrorKind::MisplacedInclude {
            href: "../other.sch".into(),
            site: "pattern",
            target: "schema",
        }
    );

    Ok(())
}

#[test]
fn a_misfit_include_is_misplaced_at_the_other_sites() -> Result<(), Box<dyn StdError>> {
    let rows = [
        (
            "misplaced_in_schema.sch",
            "frag/assert.sch",
            "schema",
            "assert",
        ),
        (
            "misplaced_in_phase.sch",
            "frag/pattern.sch",
            "phase",
            "pattern",
        ),
        (
            "misplaced_in_diagnostics.sch",
            "frag/pattern.sch",
            "diagnostics",
            "pattern",
        ),
    ];

    for (path, href, site, target) in rows {
        assert_eq!(
            resolve_error(path)?,
            ResolveErrorKind::MisplacedInclude {
                href: href.into(),
                site,
                target,
            },
            "{path}"
        );
    }

    Ok(())
}

#[test]
fn include_cycle_names_the_chain() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_error("cycle_a.sch")?,
        ResolveErrorKind::IncludeCycle {
            chain: vec!["cycle_b.sch".into(), "cycle_a.sch#p".into()],
        }
    );

    Ok(())
}

#[test]
fn self_include_is_a_cycle() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_str_error(&schema(
            "",
            r##"<pattern id="p"><rule context="r"><include href="#p"/></rule></pattern>"##
        ))?,
        ResolveErrorKind::IncludeCycle {
            chain: vec!["#p".into()],
        }
    );
    assert_eq!(
        resolve_error("self.sch")?,
        ResolveErrorKind::IncludeCycle {
            chain: vec!["self.sch#p".into()],
        }
    );

    Ok(())
}

#[test]
fn a_file_level_back_reference_is_no_cycle() -> Result<(), Box<dyn StdError>> {
    let meta = resolve("back_a.sch")?;

    assert_eq!(
        shape(&meta),
        [
            (Some("p"), vec![("r", vec!["a1"])]),
            (Some("q"), vec![("x", vec!["a1"])]),
        ]
    );

    Ok(())
}

#[test]
fn fragment_ids_resolve() -> Result<(), Box<dyn StdError>> {
    let meta = resolve("fragments.sch")?;

    assert_eq!(
        shape(&meta),
        [
            (Some("p1"), vec![("a", vec!["1"])]),
            (Some("q"), vec![("a", vec!["1"])]),
        ]
    );

    Ok(())
}

#[test]
fn unknown_fragment_id() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_error("fragment_unknown.sch")?,
        ResolveErrorKind::UnknownFragment {
            href: "lib.sch#nope".into(),
            id: "nope".into(),
        }
    );

    Ok(())
}

#[test]
fn fragment_behind_the_targets_own_include_is_unknown() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_error("fragment_behind.sch")?,
        ResolveErrorKind::UnknownFragment {
            href: "lib.sch#inner".into(),
            id: "inner".into(),
        }
    );

    Ok(())
}

#[test]
fn include_inside_a_found_fragment_resolves() -> Result<(), Box<dyn StdError>> {
    let meta = resolve("fragment_nested.sch")?;

    assert_eq!(shape(&meta), [(Some("p2"), vec![("b", vec!["1"])])]);

    Ok(())
}

#[test]
fn extends_rule_across_patterns() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&schema(
        "",
        r#"<pattern><rule id="base" abstract="true"><assert test="m"/></rule></pattern>
        <pattern><rule context="x"><extends rule="base"/></rule></pattern>"#,
    ))?;

    assert_eq!(
        shape(&meta),
        [(None, vec![]), (None, vec![("x", vec!["m"])])]
    );

    Ok(())
}

#[test]
fn extends_rule_nested() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&schema(
        "",
        r#"<pattern>
            <rule id="b" abstract="true"><assert test="b"/></rule>
            <rule id="a" abstract="true"><extends rule="b"/><assert test="a"/></rule>
            <rule context="x"><extends rule="a"/></rule>
        </pattern>"#,
    ))?;

    assert_eq!(shape(&meta), [(None, vec![("x", vec!["b", "a"])])]);

    Ok(())
}

#[test]
fn extends_rule_cycle() -> Result<(), Box<dyn StdError>> {
    let text = schema(
        "",
        r#"<pattern>
            <rule id="a" abstract="true"><extends rule="b"/></rule>
            <rule id="b" abstract="true"><extends rule="a"/></rule>
            <rule context="x"><extends rule="a"/></rule>
        </pattern>"#,
    );

    assert_eq!(
        resolve_str_error(&text)?,
        ResolveErrorKind::ExtendsCycle {
            chain: vec!["a".into(), "b".into(), "a".into()],
        }
    );

    Ok(())
}

#[test]
fn a_long_extends_chain_resolves() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&schema("", &extends_chain(100)))?;

    assert_eq!(shape(&meta), [(None, vec![("x", vec!["last"])])]);

    Ok(())
}

#[test]
fn an_extends_chain_past_the_limit_is_too_deep() -> Result<(), Box<dyn StdError>> {
    let error = resolve_str_error(&schema("", &extends_chain(200)))?;

    assert!(
        matches!(error, ResolveErrorKind::TooDeep { limit: 128, .. }),
        "{error:?}"
    );

    Ok(())
}

#[test]
fn an_extends_that_reaches_a_rule_on_many_paths_is_too_big() -> Result<(), Box<dyn StdError>> {
    let error = resolve_str_error(&schema("", &extends_twice(20, r#"<assert test="last"/>"#)))?;

    assert_eq!(error, ResolveErrorKind::TooManyContents { limit: 30_000 });

    Ok(())
}

#[test]
fn an_extends_that_reaches_an_empty_rule_on_many_paths_is_too_big() -> Result<(), Box<dyn StdError>>
{
    let error = resolve_str_error(&schema("", &extends_twice(22, "")))?;

    assert_eq!(error, ResolveErrorKind::TooManyContents { limit: 30_000 });

    Ok(())
}

#[test]
fn a_rule_up_to_the_limit_resolves() -> Result<(), Box<dyn StdError>> {
    // The abstract rule is expanded twice, for the concrete rule and to check it on its own.
    let schema = |count: usize| {
        schema(
            "",
            &format!(
                r#"<pattern><rule id="a" abstract="true">{}</rule><rule context="x"><extends rule="a"/></rule></pattern>"#,
                r#"<assert test="t"/>"#.repeat(count)
            ),
        )
    };

    assert_eq!(
        shape(&resolve_str(&schema(14_000))?)[0].1[0].1.len(),
        14_000
    );
    assert_eq!(
        resolve_str_error(&schema(15_000))?,
        ResolveErrorKind::TooManyContents { limit: 30_000 }
    );

    Ok(())
}

#[test]
fn many_small_rules_are_too_many_together() -> Result<(), Box<dyn StdError>> {
    let schema = |instances: usize| {
        let instance = r#"<pattern is-a="abs"/>"#;

        schema(
            "",
            &format!(
                r#"<pattern abstract="true" id="abs">{}</pattern>{}"#,
                r#"<rule context="x"/>"#.repeat(50),
                instance.repeat(instances)
            ),
        )
    };

    assert_eq!(resolve_str(&schema(500))?.patterns.len(), 500);
    assert_eq!(
        resolve_str_error(&schema(700))?,
        ResolveErrorKind::TooManyContents { limit: 30_000 }
    );

    Ok(())
}

#[test]
fn extends_unknown_rule() -> Result<(), Box<dyn StdError>> {
    let text = schema(
        "",
        r#"<pattern><rule context="x"><extends rule="nope"/></rule></pattern>"#,
    );

    assert_eq!(
        resolve_str_error(&text)?,
        ResolveErrorKind::UnknownAbstractRule { id: "nope".into() }
    );

    Ok(())
}

#[test]
fn extends_in_an_abstract_pattern_sees_the_instance_params() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&schema(
        "",
        r#"<pattern abstract="true" id="abs">
            <rule id="base" abstract="true"><assert test="$v = 1"/></rule>
            <rule context="x"><extends rule="base"/></rule>
        </pattern>
        <pattern is-a="abs" id="inst"><param name="v" value="@a"/></pattern>"#,
    ))?;

    assert_eq!(shape(&meta), [(Some("inst"), vec![("x", vec!["@a = 1"])])]);

    Ok(())
}

#[test]
fn unused_abstract_pattern_and_rule_with_unknown_extends_fail() -> Result<(), Box<dyn StdError>> {
    for body in [
        r#"<pattern abstract="true" id="a"><rule context="x"><extends rule="nope"/></rule></pattern>"#,
        r#"<pattern><rule id="r" abstract="true"><extends rule="nope"/></rule></pattern>"#,
    ] {
        assert_eq!(
            resolve_str_error(&schema("", body))?,
            ResolveErrorKind::UnknownAbstractRule { id: "nope".into() }
        );
    }

    Ok(())
}

#[test]
fn extends_href_to_a_rule_file_and_a_fragment() -> Result<(), Box<dyn StdError>> {
    let meta = resolve("extends_href.sch")?;

    assert_eq!(
        shape(&meta),
        [(None, vec![("x", vec!["1"]), ("y", vec!["1"])])]
    );

    Ok(())
}

#[test]
fn extends_href_to_a_non_rule() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_error("extends_nonrule.sch")?,
        ResolveErrorKind::ExtendsNonRule {
            href: "lib.sch#p1".into(),
        }
    );

    Ok(())
}

#[test]
fn extends_href_cycle() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_error("ext_cycle.sch")?,
        ResolveErrorKind::ExtendsCycle {
            chain: vec!["ext_a.sch".into(), "ext_b.sch".into(), "ext_a.sch".into()],
        }
    );

    Ok(())
}

#[test]
fn include_and_extends_cycle() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_error("mixed_a.sch")?,
        ResolveErrorKind::ExtendsCycle {
            chain: vec!["mixed_ext.sch".into(), "mixed_a.sch#r1".into()],
        }
    );

    Ok(())
}

#[test]
fn is_a_substitutes_params_longest_first() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&schema(
        "",
        r#"<pattern abstract="true" id="abs" documents="$BR-1">
            <let name="l" value="$BR-1"/>
            <rule context="$BR-1"><let name="x" value="$BR-10"/>
                <assert test="$BR-1 = $BR-10"><value-of select="$BR-10"/><name path="$BR-1"/></assert>
            </rule>
        </pattern>
        <pattern is-a="abs" id="i"><param name="BR-1" value="A"/><param name="BR-10" value="B"/></pattern>"#,
    ))?;

    let [pattern] = meta.patterns.as_slice() else {
        return Err(format!("expected one pattern, got {:?}", meta.patterns).into());
    };

    let [rule] = pattern.rules.as_slice() else {
        return Err(format!("expected one rule, got {:?}", pattern.rules).into());
    };

    assert_eq!(pattern.documents.as_deref(), Some("$BR-1"));
    assert_eq!(pattern.lets, [let_meta("l", "A")]);
    assert_eq!(rule.context, "A");
    assert_eq!(rule.lets, [let_meta("x", "B")]);
    assert_eq!(rule.tests[0].test, "A = B");
    assert_eq!(
        rule.tests[0].message,
        [
            MessagePart::ValueOf { select: "B".into() },
            MessagePart::Name {
                path: Some("A".into())
            },
        ]
    );

    Ok(())
}

#[test]
fn a_param_value_is_inserted_as_it_is() -> Result<(), Box<dyn StdError>> {
    let chain = |length: usize| {
        let params: String = (1..=length)
            .map(|n| {
                if n == length {
                    format!(r#"<param name="p{n}" value="x"/>"#)
                } else {
                    format!(r#"<param name="p{n}" value="$p{} or $p{}"/>"#, n + 1, n + 1)
                }
            })
            .collect();
        let schema = schema(
            "",
            &format!(
                r#"<pattern abstract="true" id="abs"><rule context="$p1"/></pattern>
                <pattern is-a="abs" id="i">{params}</pattern>"#
            ),
        );

        resolve_str(&schema).map(|meta| meta.patterns[0].rules[0].context.clone())
    };

    assert_eq!(chain(3)?, "$p2 or $p2");
    assert_eq!(chain(40)?, "$p2 or $p2");

    Ok(())
}

#[test]
fn a_duplicate_param_takes_the_last_definition() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&schema(
        "",
        r#"<pattern abstract="true" id="abs"><rule context="$p"/></pattern>
        <pattern is-a="abs" id="i"><param name="p" value="first"/><param name="p" value="last"/></pattern>"#,
    ))?;

    let [pattern] = meta.patterns.as_slice() else {
        return Err(format!("expected one pattern, got {:?}", meta.patterns).into());
    };

    assert_eq!(pattern.rules[0].context, "last");

    Ok(())
}

#[test]
fn unknown_is_a() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_str_error(&schema("", r#"<pattern is-a="nope" id="i"/>"#))?,
        ResolveErrorKind::UnknownAbstractPattern { id: "nope".into() }
    );

    Ok(())
}

#[test]
fn rules_in_an_is_a_pattern() -> Result<(), Box<dyn StdError>> {
    let text = schema(
        "",
        r#"<pattern abstract="true" id="abs"/>
        <pattern is-a="abs"><rule context="x"/></pattern>"#,
    );

    assert_eq!(
        construct(resolve_str_error(&text)?)?,
        "rules in an is-a pattern"
    );

    Ok(())
}

#[test]
fn documents_are_inherited_and_overridden() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&schema(
        "",
        r#"<pattern abstract="true" id="abs" documents="$d"/>
        <pattern is-a="abs" id="a"><param name="d" value="D1"/></pattern>
        <pattern is-a="abs" id="b" documents="own"><param name="d" value="D2"/></pattern>"#,
    ))?;

    let documents: Vec<_> = meta
        .patterns
        .iter()
        .map(|x| x.documents.as_deref())
        .collect();

    assert_eq!(documents, [Some("$d"), Some("own")]);

    Ok(())
}

#[test]
fn unknown_default_phase() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_str_error(&schema(r#"defaultPhase="nope""#, ""))?,
        ResolveErrorKind::UnknownPhase { id: "nope".into() }
    );

    Ok(())
}

#[test]
fn active_names_no_pattern() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_str_error(&schema(
            "",
            r#"<phase id="ph"><active pattern="zz"/></phase>"#
        ))?,
        ResolveErrorKind::UnknownActivePattern {
            phase: "ph".into(),
            pattern: "zz".into(),
        }
    );

    Ok(())
}

#[test]
fn duplicate_phase_id() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_str_error(&schema("", r#"<phase id="a"/><phase id="a"/>"#))?,
        ResolveErrorKind::DuplicateId { id: "a".into() }
    );

    Ok(())
}

#[test]
fn unknown_diagnostic_and_property() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        resolve_str_error(&assert_with(r#"diagnostics="nope""#))?,
        ResolveErrorKind::UnknownDiagnostic { id: "nope".into() }
    );
    assert_eq!(
        resolve_str_error(&assert_with(r#"properties="nope""#))?,
        ResolveErrorKind::UnknownProperty { id: "nope".into() }
    );

    Ok(())
}

#[test]
fn functions_are_read_from_foreign_elements() -> Result<(), Box<dyn StdError>> {
    let prefixed = schema(
        &format!(r#"queryBinding="xslt2" xmlns:xsl="{XSL}" xmlns:u="urn:u""#),
        r#"<xsl:function name="u:f" as="xs:boolean">
            <xsl:param name="a" as="xs:string"/>
            <!-- a comment -->
            <xsl:param name="b"/>
            <xsl:variable name="v" select="$a"/>
            <xsl:variable name="t" as="xs:string">abc</xsl:variable>
            <xsl:choose>
                <xsl:when test="$a = 1"><xsl:sequence select="true()"/></xsl:when>
                <xsl:when test="$a = 2">
                    <xsl:variable name="w" select="1"/>
                    <xsl:choose>
                        <xsl:when test="1"><xsl:sequence select="2"/></xsl:when>
                        <xsl:otherwise><xsl:sequence select="3"/></xsl:otherwise>
                    </xsl:choose>
                </xsl:when>
                <xsl:otherwise><xsl:sequence select="false()"/></xsl:otherwise>
            </xsl:choose>
        </xsl:function>"#,
    );
    let default_ns = schema(
        r#"queryBinding="xslt3" xmlns:u="urn:u""#,
        &format!(
            r#"<function xmlns="{XSL}" name="u:f" as="xs:boolean">
            <param name="a" as="xs:string"/>
            <param name="b"/>
            <variable name="v" select="$a"/>
            <variable name="t" as="xs:string">abc</variable>
            <choose>
                <when test="$a = 1"><sequence select="true()"/></when>
                <when test="$a = 2">
                    <variable name="w" select="1"/>
                    <choose>
                        <when test="1"><sequence select="2"/></when>
                        <otherwise><sequence select="3"/></otherwise>
                    </choose>
                </when>
                <otherwise><sequence select="false()"/></otherwise>
            </choose>
        </function>"#
        ),
    );

    let expected = expected_function();

    let meta = resolve_str(&prefixed)?;
    assert_eq!(
        meta.functions,
        [FunctionMeta {
            namespaces: vec![ns("", ISO), ns("u", "urn:u"), ns("xsl", XSL)],
            ..expected.clone()
        }]
    );

    let meta = resolve_str(&default_ns)?;
    assert_eq!(
        meta.functions,
        [FunctionMeta {
            namespaces: vec![ns("", XSL), ns("u", "urn:u")],
            ..expected
        }]
    );

    Ok(())
}

#[test]
fn xsl_key_is_unsupported() -> Result<(), Box<dyn StdError>> {
    let text = schema(
        &format!(r#"queryBinding="xslt2" xmlns:xsl="{XSL}""#),
        r#"<xsl:key name="k" match="a" use="b"/>"#,
    );

    assert_eq!(construct(resolve_str_error(&text)?)?, "xsl:key");

    Ok(())
}

#[test]
fn xsl_function_needs_xslt2() -> Result<(), Box<dyn StdError>> {
    for attributes in [r#"queryBinding="xslt""#, r#"queryBinding="""#, ""] {
        let text = schema(
            &format!(r#"{attributes} xmlns:xsl="{XSL}""#),
            r#"<xsl:function name="f"><xsl:sequence select="1"/></xsl:function>"#,
        );

        assert_eq!(construct(resolve_str_error(&text)?)?, "xsl:function");
    }

    Ok(())
}

#[test]
fn nested_function_variables_resolve() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&function_schema(&nested_variables(100)))?;

    assert_eq!(meta.functions.len(), 1);

    Ok(())
}

#[test]
fn function_variables_past_the_limit_are_too_deep() -> Result<(), Box<dyn StdError>> {
    let error = resolve_str_error(&function_schema(&nested_variables(200)))?;

    assert!(
        matches!(error, ResolveErrorKind::TooDeep { limit: 128, .. }),
        "{error:?}"
    );

    Ok(())
}

#[test]
fn function_prefix_declared_on_the_schema_root() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&schema(
        &format!(r#"queryBinding="xslt2" xmlns:xsl="{XSL}" xmlns:xr="urn:xr""#),
        r#"<xsl:function name="xr:f"><xsl:sequence select="1"/></xsl:function>"#,
    ))?;

    let [function] = meta.functions.as_slice() else {
        return Err(format!("expected one function, got {:?}", meta.functions).into());
    };

    assert_eq!(function.namespace.as_deref(), Some("urn:xr"));
    assert_eq!(function.name, "f");

    Ok(())
}

#[test]
fn a_function_prefix_falls_back_to_the_ns_declarations() -> Result<(), Box<dyn StdError>> {
    let function = r#"<xsl:function name="xr:f"><xsl:sequence select="1"/></xsl:function>"#;

    // the `ns` after the function is found too
    let declared = format!(r#"{function}<ns prefix="xr" uri="urn:ns"/>"#);
    assert_eq!(
        function_namespace("", &declared)?.as_deref(),
        Some("urn:ns")
    );
    // `xmlns` wins over `ns`
    assert_eq!(
        function_namespace(r#" xmlns:xr="urn:xmlns""#, &declared)?.as_deref(),
        Some("urn:xmlns")
    );

    Ok(())
}

#[test]
fn query_bindings() -> Result<(), Box<dyn StdError>> {
    assert_eq!(
        query_binding(r#"queryBinding="xslt3""#)?.as_deref(),
        Some("xslt3")
    );
    assert_eq!(query_binding(r#"queryBinding="""#)?, None);
    assert_eq!(
        resolve_str_error(&schema(r#"queryBinding="xpath31""#, ""))?,
        ResolveErrorKind::UnsupportedQueryBinding {
            binding: "xpath31".into()
        }
    );

    Ok(())
}

#[test]
fn let_without_value() -> Result<(), Box<dyn StdError>> {
    let text = schema(
        "",
        r#"<pattern><rule context="x"><let name="v"/></rule></pattern>"#,
    );

    assert_eq!(construct(resolve_str_error(&text)?)?, "let without value");

    Ok(())
}

#[test]
fn concrete_rule_without_context() -> Result<(), Box<dyn StdError>> {
    let text = schema("", r#"<pattern><rule><assert test="1"/></rule></pattern>"#);

    assert_eq!(
        construct(resolve_str_error(&text)?)?,
        "rule without context"
    );

    Ok(())
}

#[test]
fn message_parts_join_inline_markup() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&schema(
        "",
        r#"<pattern><rule context="r"><assert test="1">a <emph>b</emph> <dir>c</dir> <span class="x">d</span> <value-of select="@n"/> e <name/></assert></rule></pattern>"#,
    ))?;

    assert_eq!(
        meta.patterns[0].rules[0].tests[0].message,
        [
            MessagePart::Text {
                text: "a b c d ".into()
            },
            MessagePart::ValueOf {
                select: "@n".into()
            },
            MessagePart::Text { text: " e ".into() },
            MessagePart::Name { path: None },
        ]
    );

    Ok(())
}

#[test]
fn schematron_only_schemas_interpret() -> Result<(), Box<dyn StdError>> {
    let meta = resolve_str(&schema("", r#"<pattern><rule context="x"/></pattern>"#))?;

    assert_eq!(meta.patterns.len(), 1);

    Ok(())
}

#[test]
fn missing_dependency_without_resolve_includes() -> Result<(), Box<dyn StdError>> {
    let schemas = Parser::new()
        .with_default_resolver()
        .resolve_includes(false)
        .add_schematron_from_file(format!("{RESOLVE}/sites.sch"))?
        .finish();

    assert_eq!(
        kind(&schemas)?,
        ResolveErrorKind::MissingDependency {
            href: "frag/pattern.sch".into(),
        }
    );

    Ok(())
}

#[test]
fn duplicate_ids() -> Result<(), Box<dyn StdError>> {
    for body in [
        r#"<pattern abstract="true" id="a"/><pattern abstract="true" id="a"/>"#,
        r#"<pattern><rule abstract="true" id="a"/><rule abstract="true" id="a"/></pattern>"#,
        r#"<pattern id="a"/><pattern id="a"/>"#,
        r#"<diagnostics><diagnostic id="a"/><diagnostic id="a"/></diagnostics>"#,
        r#"<properties><property id="a"/><property id="a"/></properties>"#,
    ] {
        assert_eq!(
            resolve_str_error(&schema("", body))?,
            ResolveErrorKind::DuplicateId { id: "a".into() }
        );
    }

    Ok(())
}

/// A schema with one rule whose `assert` has `attribute`.
fn assert_with(attribute: &str) -> String {
    schema(
        "",
        &format!(r#"<pattern><rule context="x"><assert test="1" {attribute}/></rule></pattern>"#),
    )
}

/// The namespace of the first function of a schema with the namespace `attributes` and `body`.
fn function_namespace(attributes: &str, body: &str) -> Result<Option<String>, Box<dyn StdError>> {
    let meta = resolve_str(&schema(
        &format!(r#"queryBinding="xslt2" xmlns:xsl="{XSL}"{attributes}"#),
        body,
    ))?;

    Ok(meta
        .functions
        .into_iter()
        .next()
        .and_then(|function| function.namespace))
}

/// The query binding of a schema with the attributes `attributes`.
fn query_binding(attributes: &str) -> Result<Option<String>, Box<dyn StdError>> {
    Ok(resolve_str(&schema(attributes, ""))?.query_binding)
}

/// The function of `prefixed` and `default_ns` in `functions_are_read_from_foreign_elements`,
/// without its namespace declarations.
fn expected_function() -> FunctionMeta {
    FunctionMeta {
        namespace: Some("urn:u".into()),
        name: "f".into(),
        as_: Some("xs:boolean".into()),
        params: vec![
            FunctionParam {
                name: "a".into(),
                as_: Some("xs:string".into()),
            },
            FunctionParam {
                name: "b".into(),
                as_: None,
            },
        ],
        body: body(
            vec![
                FunctionVariable {
                    name: "v".into(),
                    as_: None,
                    value: FunctionValue::Select("$a".into()),
                },
                FunctionVariable {
                    name: "t".into(),
                    as_: Some("xs:string".into()),
                    value: FunctionValue::Text("abc".into()),
                },
            ],
            FunctionResult::Choose {
                when: vec![
                    ("$a = 1".into(), body(vec![], sequence("true()"))),
                    (
                        "$a = 2".into(),
                        body(
                            vec![FunctionVariable {
                                name: "w".into(),
                                as_: None,
                                value: FunctionValue::Select("1".into()),
                            }],
                            FunctionResult::Choose {
                                when: vec![("1".into(), body(vec![], sequence("2")))],
                                otherwise: Some(Box::new(body(vec![], sequence("3")))),
                            },
                        ),
                    ),
                ],
                otherwise: Some(Box::new(body(vec![], sequence("false()")))),
            },
        ),
        namespaces: vec![],
    }
}

fn sequence(select: &str) -> FunctionResult {
    FunctionResult::Sequence {
        select: select.into(),
    }
}

fn body(variables: Vec<FunctionVariable>, result: FunctionResult) -> FunctionBody {
    FunctionBody { variables, result }
}

fn ns(prefix: &str, uri: &str) -> Ns {
    Ns {
        uri: uri.into(),
        prefix: prefix.into(),
        any_attribute: Default::default(),
    }
}

fn schema(attributes: &str, body: &str) -> String {
    format!(r#"<schema xmlns="{ISO}" {attributes}>{body}</schema>"#)
}

/// A pattern whose rule extends a chain of `length` abstract rules.
fn extends_chain(length: usize) -> String {
    let rules = (0..length)
        .map(|index| {
            let test = if index + 1 == length {
                r#"<assert test="last"/>"#.to_owned()
            } else {
                format!(r#"<extends rule="r{}"/>"#, index + 1)
            };

            format!(r#"<rule id="r{index}" abstract="true">{test}</rule>"#)
        })
        .collect::<Vec<_>>()
        .concat();

    format!(r#"<pattern>{rules}<rule context="x"><extends rule="r0"/></rule></pattern>"#)
}

/// `levels` abstract rules that each extend the next one twice, the last one holds `last`: the
/// concrete rule visits two to the power of `levels` contents.
fn extends_twice(levels: usize, last: &str) -> String {
    let rules = (0..levels)
        .map(|index| {
            let body = if index + 1 == levels {
                last.to_owned()
            } else {
                format!(r#"<extends rule="r{0}"/><extends rule="r{0}"/>"#, index + 1)
            };

            format!(r#"<rule id="r{index}" abstract="true">{body}</rule>"#)
        })
        .collect::<Vec<_>>()
        .concat();

    format!(r#"<pattern>{rules}<rule context="x"><extends rule="r0"/></rule></pattern>"#)
}

/// A schema with one function whose body is `body`.
fn function_schema(body: &str) -> String {
    schema(
        &format!(r#"queryBinding="xslt2" xmlns:xsl="{XSL}""#),
        &format!(r#"<xsl:function name="f">{body}</xsl:function>"#),
    )
}

/// `depth` variables, each inside the body of the one before.
fn nested_variables(depth: usize) -> String {
    let mut body = r#"<xsl:sequence select="1"/>"#.to_owned();
    for _ in 0..depth {
        body = format!(r#"<xsl:variable name="v">{body}</xsl:variable><xsl:sequence select="1"/>"#);
    }

    body
}

fn let_meta(name: &str, value: &str) -> LetMeta {
    LetMeta {
        name: name.into(),
        value: value.into(),
    }
}

fn shape(meta: &SchematronMeta) -> Shape<'_> {
    meta.patterns
        .iter()
        .map(|pattern| {
            let rules = pattern.rules.iter().map(|rule| {
                let tests = rule
                    .tests
                    .iter()
                    .map(|x| x.id.as_deref().unwrap_or(&x.test))
                    .collect();

                (rule.context.as_str(), tests)
            });

            (pattern.id.as_deref(), rules.collect())
        })
        .collect()
}

/// Loads `path` with its includes and resolves it; the entry of the file at `path`.
fn resolve(path: &str) -> Result<SchematronMeta, Box<dyn StdError>> {
    let schemas = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file(format!("{RESOLVE}/{path}"))?
        .finish();
    let (mut types, _) = Interpreter::new(&schemas).finish()?;
    let id = schemas
        .schematrons()
        .find(|(_, info)| {
            info.location
                .as_ref()
                .is_some_and(|x| x.path().ends_with(path))
        })
        .map(|(id, _)| *id)
        .ok_or("file not loaded")?;

    Ok(types.schematrons.remove(&id).ok_or("no resolved schema")?)
}

/// The resolve error of `path`.
fn resolve_error(path: &str) -> Result<ResolveErrorKind, Box<dyn StdError>> {
    let parser = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file(format!("{RESOLVE}/{path}"))?;

    kind(&parser.finish())
}

/// The same for inline text (no includes).
fn resolve_str(text: &str) -> Result<SchematronMeta, Box<dyn StdError>> {
    let schemas = Parser::new().add_schematron_from_str(text)?.finish();
    let (types, _) = Interpreter::new(&schemas).finish()?;

    Ok(types
        .schematrons
        .into_values()
        .next()
        .ok_or("no resolved schema")?)
}

fn resolve_str_error(text: &str) -> Result<ResolveErrorKind, Box<dyn StdError>> {
    let parser = Parser::new().add_schematron_from_str(text)?;

    kind(&parser.finish())
}

fn kind(schemas: &Schemas) -> Result<ResolveErrorKind, Box<dyn StdError>> {
    match Interpreter::new(schemas).finish() {
        Err(Error::Schematron(error)) => Ok(error.kind),
        Err(error) => Err(format!("expected a resolve error, got {error}").into()),
        Ok(_) => Err("expected a resolve error, got a resolved schema".into()),
    }
}

fn construct(kind: ResolveErrorKind) -> Result<String, Box<dyn StdError>> {
    match kind {
        ResolveErrorKind::Unsupported { construct, .. } => Ok(construct),
        kind => Err(format!("expected Unsupported, got {kind:?}").into()),
    }
}
