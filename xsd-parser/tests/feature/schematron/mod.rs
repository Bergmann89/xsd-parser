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
        let schema = &info.schema;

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
fn files_stop_at_an_unsupported_one() {
    let result = Parser::new()
        .with_default_resolver()
        .add_schematron_from_files([
            "tests/feature/schematron/schema.sch",
            "tests/feature/schematron/include_schema.sch",
        ]);

    let Err(Error::UnsupportedSchematron {
        location,
        construct,
    }) = result
    else {
        panic!("expected UnsupportedSchematron, got {result:?}");
    };
    assert_eq!(construct, "include");
    assert!(location.is_some_and(|url| url.path().ends_with("include_schema.sch")));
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
fn only_the_schematron_schema_element_loads() {
    let iso = "http://purl.oclc.org/dsdl/schematron";
    let rows = [
        (format!(r#"<schema xmlns="{iso}"/>"#), true),
        (format!(r#"<sch:schema xmlns:sch="{iso}"/>"#), true),
        ("<schema/>".to_owned(), false),
        (r#"<schema xmlns="urn:other"/>"#.to_owned(), false),
        (format!(r#"<sch:pattern xmlns:sch="{iso}"/>"#), false),
    ];

    for (text, loads) in rows {
        match Parser::new().add_schematron_from_str(&text) {
            Ok(_) => assert!(loads, "{text}"),
            Err(Error::XmlError(_)) => assert!(!loads, "{text}"),
            Err(error) => panic!("{text}: expected an XML error, got {error:?}"),
        }
    }
}

#[test]
fn include_is_unsupported() {
    for name in [
        "include_schema",
        "include_pattern",
        "include_rule",
        "include_phase",
        "include_diagnostics",
    ] {
        let result = Parser::new()
            .with_default_resolver()
            .add_schematron_from_file(format!("tests/feature/schematron/{name}.sch"));

        let Err(Error::UnsupportedSchematron {
            location,
            construct,
        }) = result
        else {
            panic!("{name}: expected UnsupportedSchematron, got {result:?}");
        };
        assert_eq!(construct, "include", "{name}");
        assert!(location.is_some(), "{name}");
    }
}

#[test]
fn unsupported_constructs_in_a_string_have_no_location() -> Result<(), Box<dyn StdError>> {
    for (name, expected) in [
        ("include_schema", "include"),
        ("extends_href", "extends href"),
    ] {
        let text = read_to_string(format!("tests/feature/schematron/{name}.sch"))?;

        let result = Parser::new().add_schematron_from_str(&text);

        let Err(Error::UnsupportedSchematron {
            location,
            construct,
        }) = result
        else {
            panic!("{name}: expected UnsupportedSchematron, got {result:?}");
        };
        assert_eq!((location, construct), (None, expected), "{name}");
    }

    Ok(())
}

#[test]
fn extends_href_is_unsupported() {
    let result = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file("tests/feature/schematron/extends_href.sch");

    let Err(Error::UnsupportedSchematron { construct, .. }) = result else {
        panic!("expected UnsupportedSchematron, got {result:?}");
    };
    assert_eq!(construct, "extends href");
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

fn names(schemas: &Schemas) -> Vec<Option<&str>> {
    schemas
        .schematrons()
        .map(|(_, info)| info.name.as_deref())
        .collect()
}

fn count_patterns(info: &SchematronInfo) -> usize {
    info.schema
        .content
        .iter()
        .filter(|item| matches!(item, SchemaContent::Pattern(_)))
        .count()
}
