#![cfg(not(feature = "update-expectations"))]

use std::error::Error as StdError;
use std::fs::read_to_string;
use std::io::ErrorKind;
use std::path::Path;

use url::Url;

use xsd_parser::models::schema::sch::{
    DiagnosticsContent, PContent, PatternContent, PhaseContent, RuleContent, SchemaContent,
};
use xsd_parser::models::schema::{SchematronId, SchematronInfo, SchematronRoot};
use xsd_parser::pipeline::parser::Error;
use xsd_parser::{Parser, Schemas};
use xsd_parser_runtime::quick_xml::ErrorKind as XmlErrorKind;
use xsd_parser_runtime::xml::Text;

mod resolve;

const ISO: &str = "http://purl.oclc.org/dsdl/schematron";
const RESOLVE: &str = "tests/feature/schematron/resolve";

#[test]
fn mixed_text_survives_per_type() -> Result<(), Box<dyn StdError>> {
    let xml = r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron" queryBinding="xslt2">
        <title>T-title <dir value="ltr">T-dir</dir></title>
        <p>T-p <emph>T-emph</emph> <span class="c">T-span</span></p>
        <phase id="ph"><active pattern="pa">T-active</active></phase>
        <pattern id="pa"><rule context="/r">
            <assert test="true()" diagnostics="d" properties="pr">T-assert <name/> x</assert>
            <report test="false()">T-report <value-of select="1"/> y</report>
        </rule></pattern>
        <diagnostics><diagnostic id="d">T-diagnostic</diagnostic></diagnostics>
        <properties><property id="pr">T-property</property></properties>
    </schema>"#;
    let schemas = Parser::new().add_schematron_from_str(xml)?.finish();
    let (_, info) = schemas.schematrons().next().ok_or("no Schematron file")?;
    let SchematronRoot::Schema(schema) = &info.root else {
        return Err("the root is no schema".into());
    };

    let [SchemaContent::Title(title), SchemaContent::P(p), SchemaContent::Phase(phase), SchemaContent::Pattern(pattern), SchemaContent::Diagnostics(diagnostics), SchemaContent::Properties(properties)] =
        schema.content.as_slice()
    else {
        return Err("unexpected content of the schema".into());
    };

    let [PContent::Emph(emph), PContent::Span(span)] = p.content.as_slice() else {
        return Err("unexpected content of the p".into());
    };

    let [PhaseContent::Active(active)] = phase.content.as_slice() else {
        return Err("unexpected content of the phase".into());
    };

    let [PatternContent::Rule(rule)] = pattern.content.as_slice() else {
        return Err("unexpected content of the pattern".into());
    };

    let [RuleContent::Assert(assert), RuleContent::Report(report)] = rule.content.as_slice() else {
        return Err("unexpected content of the rule".into());
    };

    let [DiagnosticsContent::Diagnostic(diagnostic)] = diagnostics.content.as_slice() else {
        return Err("unexpected content of the diagnostics".into());
    };

    assert_eq!(text_of(title.text_before.as_ref()), Some("T-title "));
    let dir = title.dir.first().ok_or("no dir")?;
    assert_eq!(text_of(dir.value.text_before.as_ref()), Some("T-dir"));
    assert_eq!(text_of(p.text_before.as_ref()), Some("T-p "));
    assert_eq!(text_of(emph.value.text.as_ref()), Some("T-emph"));
    assert_eq!(text_of(span.value.text_before.as_ref()), Some("T-span"));
    assert_eq!(text_of(active.text_before.as_ref()), Some("T-active"));
    assert_eq!(text_of(assert.text_before.as_ref()), Some("T-assert "));
    assert_eq!(text_of(report.text_before.as_ref()), Some("T-report "));
    assert_eq!(
        text_of(diagnostic.text_before.as_ref()),
        Some("T-diagnostic")
    );
    let property = properties.property.first().ok_or("no property")?;
    assert_eq!(text_of(property.text_before.as_ref()), Some("T-property"));

    Ok(())
}

#[test]
fn message_text_keeps_entities_and_cdata() -> Result<(), Box<dyn StdError>> {
    let xml = r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron"><pattern><rule context="/r">
        <assert test="true()">a &lt; b <![CDATA[x&y]]></assert>
    </rule></pattern></schema>"#;
    let schemas = Parser::new().add_schematron_from_str(xml)?.finish();
    let (_, info) = schemas.schematrons().next().ok_or("no Schematron file")?;
    let SchematronRoot::Schema(schema) = &info.root else {
        return Err("the root is no schema".into());
    };

    let [SchemaContent::Pattern(pattern)] = schema.content.as_slice() else {
        return Err("unexpected content of the schema".into());
    };

    let [PatternContent::Rule(rule)] = pattern.content.as_slice() else {
        return Err("unexpected content of the pattern".into());
    };

    let [RuleContent::Assert(assert)] = rule.content.as_slice() else {
        return Err("unexpected content of the rule".into());
    };

    assert_eq!(text_of(assert.text_before.as_ref()), Some("a < b x&y"));

    Ok(())
}

#[test]
fn str_and_reader_load_without_name() -> Result<(), Box<dyn StdError>> {
    let text = read_to_string("tests/feature/schematron/schema.sch")?;

    let schemas = Parser::new()
        .add_schematron_from_str(&text)?
        .add_schematron_from_reader(text.as_bytes())?
        .finish();

    let ids: Vec<_> = schemas.schematrons().map(|(id, _)| *id).collect();
    assert_eq!(ids, [SchematronId(0), SchematronId(1)]);

    for (_, info) in schemas.schematrons() {
        assert_eq!((&info.name, &info.location), (&None, &None));
        assert_eq!(count_patterns(info), 2);
    }

    Ok(())
}

#[test]
fn named_str_and_reader_keep_the_name() -> Result<(), Box<dyn StdError>> {
    let text = read_to_string("tests/feature/schematron/schema.sch")?;

    let schemas = Parser::new()
        .add_named_schematron_from_str("from_str".into(), &text)?
        .add_named_schematron_from_reader("from_reader".into(), text.as_bytes())?
        .finish();

    assert_eq!(names(&schemas), [Some("from_str"), Some("from_reader")]);
    for (_, info) in schemas.schematrons() {
        assert_eq!(info.location, None);
        assert_eq!(count_patterns(info), 2);
    }

    Ok(())
}

#[test]
fn file_loads_with_name_and_location() -> Result<(), Box<dyn StdError>> {
    let schemas = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file("tests/feature/schematron/schema.sch")?
        .finish();

    let infos: Vec<_> = schemas.schematrons().collect();
    assert_eq!(infos.len(), 1);

    let info = infos[0].1;
    assert_eq!(info.name.as_deref(), Some("schema"));

    let location = info.location.as_ref().ok_or("the info has no location")?;
    assert_eq!(location.scheme(), "file");
    assert!(location.path().ends_with("schema.sch"), "{location}");

    Ok(())
}

#[test]
fn files_load_with_their_includes() -> Result<(), Box<dyn StdError>> {
    let parser = Parser::new()
        .with_default_resolver()
        .add_schematron_from_files([
            "tests/feature/schematron/schema.sch",
            "tests/feature/schematron/include_schema.sch",
        ])?;

    assert_eq!(
        names(&parser.finish()),
        [Some("schema"), Some("include_schema"), Some("other")]
    );

    Ok(())
}

#[test]
fn an_unresolvable_url_is_a_resolver_error() -> Result<(), Box<dyn StdError>> {
    let url = Url::parse("file:///schema.sch")?;

    let result = Parser::new().add_schematron_from_url(url);

    let Err(Error::Resolver(error)) = result else {
        return Err(format!("expected a resolver error, got {result:?}").into());
    };

    assert_eq!(error.kind(), ErrorKind::NotFound);

    Ok(())
}

#[test]
fn the_same_location_loads_once() -> Result<(), Box<dyn StdError>> {
    let path = Path::new("tests/feature/schematron/schema.sch");
    let url = Url::from_file_path(path.canonicalize()?).map_err(|()| "the path is not absolute")?;

    let schemas = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file(path)?
        .add_schematron_from_file(path)?
        .finish();
    assert_eq!(names(&schemas), [Some("schema")]);

    let schemas = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file(path)?
        .add_schematron_from_url(url)?
        .finish();
    assert_eq!(names(&schemas), [Some("schema")]);

    Ok(())
}

#[test]
fn an_xsd_is_an_xml_error_with_location() -> Result<(), Box<dyn StdError>> {
    let result = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file("tests/feature/element_without_type/schema.xsd");

    let Err(Error::XmlError(error)) = result else {
        return Err(format!("expected an XML error, got {result:?}").into());
    };

    assert!(error.location.is_some());

    Ok(())
}

#[test]
fn a_location_loaded_as_xsd_is_read_again_as_schematron() -> Result<(), Box<dyn StdError>> {
    let path = "tests/feature/any_type/schema.xsd";

    let result = Parser::new()
        .with_default_resolver()
        .add_schema_from_file(path)
        .and_then(|parser| parser.add_schematron_from_file(path));

    let Err(Error::XmlError(error)) = result else {
        return Err(format!("expected an XML error, got {result:?}").into());
    };

    assert!(error.location.is_some());

    Ok(())
}

#[test]
fn every_include_root_loads() -> Result<(), Box<dyn StdError>> {
    let roots = [
        ("schema", "Schema"),
        ("pattern", "Pattern"),
        ("rule context=\"r\"", "Rule"),
        ("phase id=\"p\"", "Phase"),
        ("diagnostics", "Diagnostics"),
        ("diagnostic id=\"d\"", "Diagnostic"),
        ("properties", "Properties"),
        ("property id=\"p\"", "Property"),
        ("let name=\"a\" value=\"1\"", "Let"),
        ("ns prefix=\"a\" uri=\"urn:a\"", "Ns"),
        ("title", "Title"),
        ("p", "P"),
        ("param name=\"a\" value=\"1\"", "Param"),
        ("active pattern=\"p\"", "Active"),
        ("assert test=\"1\"", "Assert"),
        ("report test=\"1\"", "Report"),
        ("extends rule=\"r\"", "Extends"),
    ];

    for (root, variant) in roots {
        let text = format!(r#"<sch:{root} xmlns:sch="{ISO}"/>"#);

        assert_eq!(root_variant(&text)?, variant, "{text}");
    }

    let text = format!(
        "<?xml version=\"1.0\"?><!-- c --><?pi x?>\n  <rule xmlns=\"{ISO}\" context=\"r\"/>"
    );
    assert_eq!(root_variant(&text)?, "Rule", "{text}");

    for text in [
        "<schema/>".to_owned(),
        r#"<schema xmlns="urn:other"/>"#.to_owned(),
        r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"/>"#.to_owned(),
        format!(r#"<sch:unknown xmlns:sch="{ISO}"/>"#),
    ] {
        let result = Parser::new().add_schematron_from_str(&text);

        assert!(
            matches!(&result, Err(Error::XmlError(e)) if matches!(e.error.kind, XmlErrorKind::UnexpectedEvent(_))),
            "{text}: {result:?}"
        );
    }

    Ok(())
}

#[test]
fn included_files_load_once_each() -> Result<(), Box<dyn StdError>> {
    for (path, count) in [
        ("cycle_a.sch", 2),
        ("self.sch", 1),
        ("back_a.sch", 2),
        ("cen/root.sch", 4),
        ("nested/root.sch", 3),
        ("twice/root.sch", 2),
        ("ext_cycle.sch", 3),
        ("mixed_ext.sch", 2),
    ] {
        assert_eq!(
            load(&format!("{RESOLVE}/{path}"))?.schematrons().count(),
            count,
            "{path}"
        );
    }

    Ok(())
}

#[test]
fn include_loads_at_each_site() -> Result<(), Box<dyn StdError>> {
    for name in [
        "include_schema",
        "include_pattern",
        "include_rule",
        "include_phase",
        "include_diagnostics",
        "extends_href",
    ] {
        let schemas = load(&format!("tests/feature/schematron/{name}.sch"))?;
        let (other, _) = find(&schemas, "other.sch")?;
        let (_, info) = find(&schemas, &format!("{name}.sch"))?;

        assert_eq!(schemas.schematrons().count(), 2, "{name}");
        assert_eq!(info.dependencies.get("other.sch"), Some(&other), "{name}");
    }

    Ok(())
}

#[test]
fn the_same_file_included_twice_and_loaded_top_level_is_one_id() -> Result<(), Box<dyn StdError>> {
    let dir = "tests/feature/schematron";
    let schemas = Parser::new()
        .with_default_resolver()
        .add_schematron_from_files([
            format!("{dir}/include_schema.sch"),
            format!("{dir}/include_pattern.sch"),
            format!("{dir}/other.sch"),
        ])?
        .finish();
    let (other, _) = find(&schemas, "other.sch")?;

    assert_eq!(schemas.schematrons().count(), 3);
    for name in ["include_schema", "include_pattern"] {
        let (_, info) = find(&schemas, &format!("{name}.sch"))?;

        assert_eq!(info.dependencies.get("other.sch"), Some(&other), "{name}");
    }

    Ok(())
}

#[test]
fn cyclic_includes_point_back() -> Result<(), Box<dyn StdError>> {
    let schemas = load(&format!("{RESOLVE}/cycle_a.sch"))?;
    let (a, info_a) = find(&schemas, "cycle_a.sch")?;
    let (b, info_b) = find(&schemas, "cycle_b.sch")?;

    assert_eq!(info_a.dependencies.get("cycle_b.sch"), Some(&b));
    assert_eq!(info_b.dependencies.get("cycle_a.sch#p"), Some(&a));

    let schemas = load(&format!("{RESOLVE}/self.sch"))?;
    let (id, info) = find(&schemas, "self.sch")?;

    assert_eq!(info.dependencies.get("self.sch#p"), Some(&id));

    let schemas = load(&format!("{RESOLVE}/mixed_ext.sch"))?;
    let (a, _) = find(&schemas, "mixed_a.sch")?;
    let (_, info) = find(&schemas, "mixed_ext.sch")?;

    assert_eq!(info.dependencies.get("mixed_a.sch#r1"), Some(&a));

    Ok(())
}

#[test]
fn a_cen_shaped_schema_loads_its_fragments() -> Result<(), Box<dyn StdError>> {
    let schemas = load(&format!("{RESOLVE}/cen/root.sch"))?;
    let (_, root) = find(&schemas, "cen/root.sch")?;

    assert_eq!(root.dependencies.len(), 3);
    for (href, suffix) in [
        ("abstract/a.sch", "cen/abstract/a.sch"),
        ("rules/r.sch", "cen/rules/r.sch"),
        ("codes/d.sch", "cen/codes/d.sch"),
    ] {
        let (id, _) = find(&schemas, suffix)?;

        assert_eq!(root.dependencies.get(href), Some(&id), "{href}");
    }

    Ok(())
}

#[test]
fn nested_relative_includes_resolve_against_the_including_file() -> Result<(), Box<dyn StdError>> {
    let schemas = load(&format!("{RESOLVE}/nested/root.sch"))?;
    let (leaf, _) = find(&schemas, "nested/leaf.sch")?;
    let (_, mid) = find(&schemas, "nested/sub/mid.sch")?;

    assert_eq!(mid.dependencies.get("../leaf.sch"), Some(&leaf));

    Ok(())
}

#[test]
fn one_file_under_two_hrefs_is_one_id() -> Result<(), Box<dyn StdError>> {
    let schemas = load(&format!("{RESOLVE}/twice/root.sch"))?;
    let (lib, _) = find(&schemas, "twice/lib.sch")?;
    let (_, root) = find(&schemas, "twice/root.sch")?;

    assert_eq!(root.dependencies.len(), 2);
    assert_eq!(root.dependencies.get("lib.sch"), Some(&lib));
    assert_eq!(root.dependencies.get("./lib.sch"), Some(&lib));

    Ok(())
}

#[test]
fn a_relative_include_from_a_string_does_not_resolve() -> Result<(), Box<dyn StdError>> {
    let text = read_to_string("tests/feature/schematron/include_schema.sch")?;
    let result = Parser::new()
        .with_default_resolver()
        .add_schematron_from_str(&text);

    assert!(
        matches!(result, Err(Error::UnableToResolve(_))),
        "{result:?}"
    );

    let other =
        Url::from_file_path(Path::new("tests/feature/schematron/other.sch").canonicalize()?)
            .map_err(|()| "the path is not absolute")?;
    let text = text.replace("other.sch", other.as_str());
    let parser = Parser::new()
        .with_default_resolver()
        .add_schematron_from_str(&text)?;

    assert_eq!(parser.finish().schematrons().count(), 2);

    Ok(())
}

/// Loads the Schematron file at `path` with its includes.
fn load(path: &str) -> Result<Schemas, Box<dyn StdError>> {
    let parser = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file(path)?;

    Ok(parser.finish())
}

/// The id and the info of the loaded file whose location ends with `suffix`.
fn find<'a>(
    schemas: &'a Schemas,
    suffix: &str,
) -> Result<(SchematronId, &'a SchematronInfo), Box<dyn StdError>> {
    let (id, info) = schemas
        .schematrons()
        .find(|(_, info)| {
            info.location
                .as_ref()
                .is_some_and(|x| x.path().ends_with(suffix))
        })
        .ok_or_else(|| format!("no loaded file ends with {suffix}"))?;

    Ok((*id, info))
}

/// The name of the `SchematronRoot` variant that `text` loads as.
fn root_variant(text: &str) -> Result<&'static str, Box<dyn StdError>> {
    let schemas = Parser::new().add_schematron_from_str(text)?.finish();
    let (_, info) = schemas.schematrons().next().ok_or("no file loaded")?;

    Ok(match &info.root {
        SchematronRoot::Schema(_) => "Schema",
        SchematronRoot::Pattern(_) => "Pattern",
        SchematronRoot::Rule(_) => "Rule",
        SchematronRoot::Phase(_) => "Phase",
        SchematronRoot::Diagnostics(_) => "Diagnostics",
        SchematronRoot::Diagnostic(_) => "Diagnostic",
        SchematronRoot::Properties(_) => "Properties",
        SchematronRoot::Property(_) => "Property",
        SchematronRoot::Let(_) => "Let",
        SchematronRoot::Ns(_) => "Ns",
        SchematronRoot::Title(_) => "Title",
        SchematronRoot::P(_) => "P",
        SchematronRoot::Param(_) => "Param",
        SchematronRoot::Active(_) => "Active",
        SchematronRoot::Assert(_) => "Assert",
        SchematronRoot::Report(_) => "Report",
        SchematronRoot::Extends(_) => "Extends",
    })
}

/// The string of an optional text.
fn text_of(text: Option<&Text>) -> Option<&str> {
    text.map(|text| text.0.as_str())
}

fn names(schemas: &Schemas) -> Vec<Option<&str>> {
    schemas
        .schematrons()
        .map(|(_, info)| info.name.as_deref())
        .collect()
}

fn count_patterns(info: &SchematronInfo) -> usize {
    let Some(schema) = info.root.as_schema() else {
        return 0;
    };

    schema
        .content
        .iter()
        .filter(|item| matches!(item, SchemaContent::Pattern(_)))
        .count()
}
