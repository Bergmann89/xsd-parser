#![cfg(not(feature = "update-expectations"))]

use std::error::Error as StdError;
use std::fs::read_to_string;
use std::io::ErrorKind;
use std::path::Path;

use url::Url;

use xsd_parser::models::schema::sch::{PatternContent, RuleContent, SchemaContent};
use xsd_parser::models::schema::{SchematronId, SchematronInfo};
use xsd_parser::pipeline::parser::Error;
use xsd_parser::{Parser, Schemas};
use xsd_parser_types::quick_xml::ErrorKind as XmlErrorKind;

mod resolve;

const ISO: &str = "http://purl.oclc.org/dsdl/schematron";
const RESOLVE: &str = "tests/feature/schematron/resolve";

const FACTUR_X_SCHEMAS: [&str; 5] = [
    "tests/schema/factur_x/schema/0 1.09.2 MINIMUM/FACTUR-X_MINIMUM.sch",
    "tests/schema/factur_x/schema/1 1.09.2 BASICWL/FACTUR-X_BASIC-WL.sch",
    "tests/schema/factur_x/schema/2 1.09.2 BASIC/FACTUR-X_BASIC.sch",
    "tests/schema/factur_x/schema/3 1.09.2 EN16931/FACTUR-X_EN16931.sch",
    "tests/schema/factur_x/schema/4 1.09.2 EXTENDED/FACTUR-X_EXTENDED.sch",
];

#[test]
fn factur_x_schematron_deserializes() -> Result<(), Box<dyn StdError>> {
    let mut patterns = 0;
    let mut rules = 0;
    let mut lets = 0;
    let mut asserts = 0;
    let mut reports = 0;
    let mut namespaces = 0;
    let mut xslt2 = 0;

    let schemas = Parser::new()
        .with_default_resolver()
        .add_schematron_from_files(FACTUR_X_SCHEMAS)?
        .finish();

    for (_, info) in schemas.schematrons() {
        let Some(schema) = info.root.as_schema() else {
            continue;
        };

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
        (263, 1821, 366, 2094, 872, 20, 5)
    );

    Ok(())
}

#[test]
fn mixed_text_survives_per_type() -> Result<(), Box<dyn StdError>> {
    let text = r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron" queryBinding="xslt2">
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
    let schemas = Parser::new().add_schematron_from_str(text)?.finish();
    let (_, info) = schemas.schematrons().next().ok_or("no Schematron file")?;
    let debug = format!("{info:?}");

    for marker in [
        "T-assert ",
        "T-report ",
        "T-diagnostic",
        "T-property",
        "T-active",
        "T-p ",
        "T-title ",
        "T-dir",
        "T-span",
        "T-emph",
    ] {
        assert!(debug.contains(marker), "text {marker:?} is lost");
    }

    Ok(())
}

#[test]
fn message_text_keeps_entities_and_cdata() -> Result<(), Box<dyn StdError>> {
    let text = r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron"><pattern><rule context="/r">
        <assert test="true()">a &lt; b <![CDATA[x&y]]></assert>
    </rule></pattern></schema>"#;
    let schemas = Parser::new().add_schematron_from_str(text)?.finish();
    let (_, info) = schemas.schematrons().next().ok_or("no Schematron file")?;
    let debug = format!("{info:?}");

    assert!(debug.contains("a < b "), "{debug}");
    assert!(debug.contains("x&y"), "{debug}");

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
fn files_load_two() -> Result<(), Box<dyn StdError>> {
    let schemas = Parser::new()
        .with_default_resolver()
        .add_schematron_from_files([
            "tests/feature/schematron/schema.sch",
            "tests/feature/schematron/other.sch",
        ])?
        .finish();

    assert_eq!(names(&schemas), [Some("schema"), Some("other")]);

    Ok(())
}

#[test]
fn files_load_with_their_includes() {
    let result = Parser::new()
        .with_default_resolver()
        .add_schematron_from_files([
            "tests/feature/schematron/schema.sch",
            "tests/feature/schematron/include_schema.sch",
        ]);

    let Ok(parser) = result else {
        panic!("expected to load, got {result:?}");
    };
    assert_eq!(
        names(&parser.finish()),
        [Some("schema"), Some("include_schema"), Some("other")]
    );
}

#[test]
fn an_unresolvable_url_is_a_resolver_error() -> Result<(), Box<dyn StdError>> {
    let url = Url::parse("file:///schema.sch")?;

    let result = Parser::new().add_schematron_from_url(url);

    let Err(Error::Resolver(error)) = result else {
        panic!("expected a resolver error, got {result:?}");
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
fn an_xsd_is_an_xml_error_with_location() {
    let result = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file("tests/feature/element_without_type/schema.xsd");

    let Err(Error::XmlError(error)) = result else {
        panic!("expected an XML error, got {result:?}");
    };
    assert!(error.location.is_some());
}

#[test]
fn a_location_loaded_as_xsd_is_read_again_as_schematron() {
    let path = "tests/feature/any_type/schema.xsd";

    let result = Parser::new()
        .with_default_resolver()
        .add_schema_from_file(path)
        .and_then(|parser| parser.add_schematron_from_file(path));

    let Err(Error::XmlError(error)) = result else {
        panic!("expected an XML error, got {result:?}");
    };
    assert!(error.location.is_some());
}

#[test]
fn every_include_root_loads() {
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

        assert_eq!(root_variant(&text), variant, "{text}");
    }

    let text = format!(
        "<?xml version=\"1.0\"?><!-- c --><?pi x?>\n  <rule xmlns=\"{ISO}\" context=\"r\"/>"
    );
    assert_eq!(root_variant(&text), "Rule", "{text}");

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
}

#[test]
fn included_files_load_once_each() {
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
            load(&format!("{RESOLVE}/{path}")).schematrons().count(),
            count,
            "{path}"
        );
    }
}

#[test]
fn include_loads_at_each_site() {
    for name in [
        "include_schema",
        "include_pattern",
        "include_rule",
        "include_phase",
        "include_diagnostics",
    ] {
        let schemas = load(&format!("tests/feature/schematron/{name}.sch"));
        let (other, _) = find(&schemas, "other.sch");
        let (_, info) = find(&schemas, &format!("{name}.sch"));

        assert_eq!(schemas.schematrons().count(), 2, "{name}");
        assert_eq!(info.dependencies.get("other.sch"), Some(&other), "{name}");
    }
}

#[test]
fn extends_href_loads() {
    let schemas = load("tests/feature/schematron/extends_href.sch");
    let (other, _) = find(&schemas, "other.sch");
    let (_, info) = find(&schemas, "extends_href.sch");

    assert_eq!(schemas.schematrons().count(), 2);
    assert_eq!(info.dependencies.get("other.sch"), Some(&other));
}

#[test]
fn the_same_file_included_twice_and_loaded_top_level_is_one_id() {
    let dir = "tests/feature/schematron";
    let result = Parser::new()
        .with_default_resolver()
        .add_schematron_from_files([
            format!("{dir}/include_schema.sch"),
            format!("{dir}/include_pattern.sch"),
            format!("{dir}/other.sch"),
        ]);
    let Ok(parser) = result else {
        panic!("expected to load, got {result:?}");
    };
    let schemas = parser.finish();
    let (other, _) = find(&schemas, "other.sch");

    assert_eq!(schemas.schematrons().count(), 3);
    for name in ["include_schema", "include_pattern"] {
        let (_, info) = find(&schemas, &format!("{name}.sch"));

        assert_eq!(info.dependencies.get("other.sch"), Some(&other), "{name}");
    }
}

#[test]
fn cyclic_includes_point_back() {
    let schemas = load(&format!("{RESOLVE}/cycle_a.sch"));
    let (a, info_a) = find(&schemas, "cycle_a.sch");
    let (b, info_b) = find(&schemas, "cycle_b.sch");

    assert_eq!(info_a.dependencies.get("cycle_b.sch"), Some(&b));
    assert_eq!(info_b.dependencies.get("cycle_a.sch#p"), Some(&a));

    let schemas = load(&format!("{RESOLVE}/self.sch"));
    let (id, info) = find(&schemas, "self.sch");

    assert_eq!(info.dependencies.get("self.sch#p"), Some(&id));

    let schemas = load(&format!("{RESOLVE}/mixed_ext.sch"));
    let (a, _) = find(&schemas, "mixed_a.sch");
    let (_, info) = find(&schemas, "mixed_ext.sch");

    assert_eq!(info.dependencies.get("mixed_a.sch#r1"), Some(&a));
}

#[test]
fn a_cen_shaped_schema_loads_its_fragments() {
    let schemas = load(&format!("{RESOLVE}/cen/root.sch"));
    let (_, root) = find(&schemas, "cen/root.sch");

    assert_eq!(root.dependencies.len(), 3);
    for (href, suffix) in [
        ("abstract/a.sch", "cen/abstract/a.sch"),
        ("rules/r.sch", "cen/rules/r.sch"),
        ("codes/d.sch", "cen/codes/d.sch"),
    ] {
        let (id, _) = find(&schemas, suffix);

        assert_eq!(root.dependencies.get(href), Some(&id), "{href}");
    }
}

#[test]
fn nested_relative_includes_resolve_against_the_including_file() {
    let schemas = load(&format!("{RESOLVE}/nested/root.sch"));
    let (leaf, _) = find(&schemas, "nested/leaf.sch");
    let (_, mid) = find(&schemas, "nested/sub/mid.sch");

    assert_eq!(mid.dependencies.get("../leaf.sch"), Some(&leaf));
}

#[test]
fn one_file_under_two_hrefs_is_one_id() {
    let schemas = load(&format!("{RESOLVE}/twice/root.sch"));
    let (lib, _) = find(&schemas, "twice/lib.sch");
    let (_, root) = find(&schemas, "twice/root.sch");

    assert_eq!(root.dependencies.len(), 2);
    assert_eq!(root.dependencies.get("lib.sch"), Some(&lib));
    assert_eq!(root.dependencies.get("./lib.sch"), Some(&lib));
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
    let result = Parser::new()
        .with_default_resolver()
        .add_schematron_from_str(&text);

    let Ok(parser) = result else {
        panic!("expected to load, got {result:?}");
    };
    assert_eq!(parser.finish().schematrons().count(), 2);

    Ok(())
}

#[test]
fn extends_rule_loads() -> Result<(), Box<dyn StdError>> {
    let schemas = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file("tests/feature/schematron/extends_rule.sch")?
        .finish();

    assert_eq!(schemas.schematrons().count(), 1);

    Ok(())
}

/// Loads the Schematron file at `path` with its includes.
fn load(path: &str) -> Schemas {
    let result = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file(path);

    let Ok(parser) = result else {
        panic!("{path}: expected to load, got {result:?}");
    };

    parser.finish()
}

/// The id and the info of the loaded file whose location ends with `suffix`.
fn find<'a>(schemas: &'a Schemas, suffix: &str) -> (SchematronId, &'a SchematronInfo) {
    let found = schemas.schematrons().find(|(_, info)| {
        info.location
            .as_ref()
            .is_some_and(|x| x.path().ends_with(suffix))
    });
    let Some((id, info)) = found else {
        panic!("no loaded file ends with {suffix}");
    };

    (*id, info)
}

/// The name of the `SchematronRoot` variant that `text` loads as.
fn root_variant(text: &str) -> String {
    let result = Parser::new().add_schematron_from_str(text);
    let Ok(parser) = result else {
        panic!("{text}: expected to load, got {result:?}");
    };
    let schemas = parser.finish();
    let Some((_, info)) = schemas.schematrons().next() else {
        panic!("{text}: no file loaded");
    };
    let debug = format!("{:?}", info.root);

    debug.split('(').next().unwrap_or_default().to_owned()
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
