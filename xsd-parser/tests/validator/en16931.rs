//! The resolved CEN EN16931 rules against CEN's own preprocessed form of them.

use std::error::Error;
use std::fs::read_to_string;
use std::path::PathBuf;

use roxmltree::Document as RoxDocument;

use xsd_parser::models::meta::{LetMeta, MessagePart, SchematronMeta};

use crate::utils::validator::schematron::load_schematron;

const CEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/schema/en16931/1.3.17");

const SCHEMATRON: &str = "http://purl.oclc.org/dsdl/schematron";

/// The `.sch` file of the syntax in the directory of the CEN release or in `preprocessed`.
fn schema_path(syntax: &str, preprocessed: bool) -> PathBuf {
    let upper = syntax.to_ascii_uppercase();
    let base = PathBuf::from(CEN).join(syntax).join("schematron");

    if preprocessed {
        base.join("preprocessed")
            .join(format!("EN16931-{upper}-validation-preprocessed.sch"))
    } else {
        base.join(format!("EN16931-{upper}-validation.sch"))
    }
}

#[test]
fn cen_schemas_resolve_with_their_phases() -> Result<(), Box<dyn Error>> {
    for (syntax, phases) in [("cii", 3), ("ubl", 2)] {
        let path = schema_path(syntax, false);
        let meta = load_schematron(&path)?;
        let text = read_to_string(&path)?;
        let document = RoxDocument::parse(&text)?;
        let expected = document
            .descendants()
            .filter(|n| n.has_tag_name((SCHEMATRON, "phase")))
            .map(|phase| {
                let active = phase
                    .children()
                    .filter(|n| n.has_tag_name((SCHEMATRON, "active")))
                    .filter_map(|n| n.attribute("pattern").map(str::to_owned))
                    .collect::<Vec<_>>();

                (phase.attribute("id").map(str::to_owned), active)
            })
            .collect::<Vec<_>>();
        let actual = meta
            .phases
            .iter()
            .map(|phase| (Some(phase.id.clone()), phase.active.clone()))
            .collect::<Vec<_>>();

        assert_eq!(actual.len(), phases, "{syntax}");
        assert_eq!(actual, expected, "{syntax}");
        assert!(actual.iter().all(|(_, active)| !active.is_empty()));
    }

    Ok(())
}

#[test]
fn resolved_meta_matches_the_preprocessed_form() -> Result<(), Box<dyn Error>> {
    for syntax in ["cii", "ubl"] {
        let mut resolved = load_schematron(&schema_path(syntax, false))?;
        let mut preprocessed = load_schematron(&schema_path(syntax, true))?;
        normalize(&mut resolved);
        normalize(&mut preprocessed);

        assert!(!resolved.patterns.is_empty(), "{syntax}");
        assert_eq!(resolved.phases, preprocessed.phases, "{syntax}");
        assert_eq!(
            resolved.patterns.len(),
            preprocessed.patterns.len(),
            "{syntax}"
        );
        for (actual, expected) in resolved.patterns.iter().zip(&preprocessed.patterns) {
            let id = &expected.id;
            assert!(!actual.rules.is_empty(), "{syntax} pattern {id:?}");
            assert_eq!(actual.id, expected.id, "{syntax}");
            assert_eq!(actual.documents, expected.documents, "{syntax} {id:?}");
            assert_eq!(actual.lets, expected.lets, "{syntax} {id:?}");
            assert_eq!(
                actual.rules.len(),
                expected.rules.len(),
                "{syntax} pattern {id:?}"
            );
            for (index, (actual, expected)) in actual.rules.iter().zip(&expected.rules).enumerate()
            {
                assert_eq!(actual, expected, "{syntax} pattern {id:?} rule {index}");
            }
        }

        assert_eq!(resolved.lets, preprocessed.lets, "{syntax}");
        assert_eq!(resolved.functions, preprocessed.functions, "{syntax}");
        assert_eq!(resolved.diagnostics, preprocessed.diagnostics, "{syntax}");
        assert_eq!(resolved.properties, preprocessed.properties, "{syntax}");
        assert_eq!(resolved.namespaces, preprocessed.namespaces, "{syntax}");
    }

    Ok(())
}

/// Clears the file name, turns tabs and line breaks of the expression attributes into spaces and
/// trims them. The deserializer keeps them as written, the preprocessed form has spaces there.
fn normalize(meta: &mut SchematronMeta) {
    meta.name = None;
    let space = |text: &mut String| {
        text.replace(['\t', '\r', '\n'], " ")
            .trim()
            .clone_into(text);
    };
    let lets = |lets: &mut Vec<LetMeta>| lets.iter_mut().for_each(|l| space(&mut l.value));
    let message = |parts: &mut Vec<MessagePart>| {
        for part in parts {
            match part {
                MessagePart::Text(_) | MessagePart::Name { path: None } => {}
                MessagePart::ValueOf { select: text } | MessagePart::Name { path: Some(text) } => {
                    space(text);
                }
            }
        }
    };

    lets(&mut meta.lets);
    meta.phases
        .iter_mut()
        .for_each(|phase| lets(&mut phase.lets));
    meta.diagnostics
        .iter_mut()
        .for_each(|d| message(&mut d.message));
    meta.properties
        .iter_mut()
        .for_each(|p| message(&mut p.message));
    for pattern in &mut meta.patterns {
        pattern.documents.iter_mut().for_each(space);
        lets(&mut pattern.lets);
        for rule in &mut pattern.rules {
            space(&mut rule.context);
            lets(&mut rule.lets);
            for test in &mut rule.tests {
                space(&mut test.test);
                message(&mut test.message);
            }
        }
    }
}
