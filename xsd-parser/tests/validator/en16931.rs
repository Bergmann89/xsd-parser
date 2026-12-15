//! The resolved CEN EN16931 rules against CEN's own preprocessed form of them.

use std::error::Error;
use std::fs::{read_dir, read_to_string};
use std::path::{Path, PathBuf};

use roxmltree::Document as RoxDocument;

use xsd_parser::models::meta::{LetMeta, MessagePart, SchematronError, SchematronMeta};
use xsd_parser_types::document::Node;
use xsd_parser_types::quick_xml::validator::{Finding, FindingKind};
use xsd_parser_xpath::{
    CompileError, DynamicContext, EvalError, FunctionResolver, FunctionSignatures, QName, RoxNode,
    Sequence, XNode, XS_NAMESPACE,
};

use crate::utils::validator::backend::{check_no_findings, findings, Documents};
use crate::utils::validator::schematron::load_schematron;
use crate::utils::validator::RESOLVER;

const CEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/schema/en16931/1.3.17");

const SCHEMATRON: &str = "http://purl.oclc.org/dsdl/schematron";

const VEFA: &str = "http://difi.no/xsd/vefa/validator/1.0";

/// Stand-in for `xs:date` until the value-types run (ROADMAP point "Value types"), which removes
/// it. CEN dates are `YYYY-MM-DD` without a timezone, so comparing the strings orders them like
/// dates. It does not validate: a real `xs:date` raises `FORG0001` on bad input. CEN has no
/// `document()` call, so it serves nothing else.
struct CenResolver;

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
fn the_ubl_rules_need_the_xs_date_stand_in() -> Result<(), Box<dyn Error>> {
    let meta = load_schematron(&schema_path("ubl", false))?;

    let Err(SchematronError::Compile {
        source: CompileError::UnknownFunction { name, arity },
        ..
    }) = meta.rule_set(&*RESOLVER, false, None)
    else {
        panic!("the UBL rules compile without xs:date, the stand-in is not needed any more");
    };
    assert_eq!(name, QName::new(XS_NAMESPACE, "date"));
    assert_eq!(arity, 1);
    meta.rule_set(&CenResolver, false, None)?;

    Ok(())
}

#[test]
fn vefa_test_sets_pass_for_cii() -> Result<(), Box<dyn Error>> {
    assert_eq!(check_vefa_sets("cii", &["cii"])?, 9);

    Ok(())
}

#[test]
fn vefa_test_sets_pass_for_ubl() -> Result<(), Box<dyn Error>> {
    let dirs = ["Invoice-unit-UBL", "CreditNote-unit-UBL"];
    assert_eq!(check_vefa_sets("ubl", &dirs)?, 1131);

    Ok(())
}

#[test]
fn cen_examples_have_no_findings() -> Result<(), Box<dyn Error>> {
    let documents = Documents {
        stream: &CenResolver,
        oracle: &CenResolver,
    };
    let mut count = 0;
    for (syntax, expected) in [("cii", 15), ("ubl", 18)] {
        let meta = load_schematron(&schema_path(syntax, false))?;
        let files = xml_files(&Path::new(CEN).join(syntax).join("examples"))?;
        assert_eq!(files.len(), expected, "{syntax}");
        for file in files {
            let name = file.display().to_string();
            check_no_findings(&meta, &read_to_string(&file)?, &name, documents)?;
            count += 1;
        }
    }

    assert_eq!(count, 33);

    Ok(())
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
                MessagePart::Text { .. } | MessagePart::Name { path: None } => {}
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

/// Runs the vefa test sets of the directories `dirs` of the CEN release against the rules of
/// `syntax` and returns the number of tests.
fn check_vefa_sets(syntax: &str, dirs: &[&str]) -> Result<usize, Box<dyn Error>> {
    let set = load_schematron(&schema_path(syntax, false))?.rule_set(&CenResolver, false, None)?;
    let mut count = 0;
    for dir in dirs {
        for file in xml_files(&Path::new(CEN).join("test").join(dir))? {
            let text = read_to_string(&file)?;
            let sets = RoxDocument::parse(&text)?;
            let tests = sets
                .root_element()
                .children()
                .filter(|n| n.has_tag_name((VEFA, "test")));
            for test in tests {
                let invoice = test
                    .children()
                    .find(|n| n.is_element() && !n.has_tag_name((VEFA, "assert")))
                    .ok_or("test without an invoice")?;
                let found = findings(&set, &CenResolver, &text[invoice.range()])?;
                let expectations = test
                    .children()
                    .filter(|n| n.has_tag_name((VEFA, "assert")))
                    .flat_map(|assert| assert.children().filter(roxmltree::Node::is_element));
                for expectation in expectations {
                    let id = expectation.text().unwrap_or_default().trim();
                    let flags = fired_flags(&found, id);
                    let at = file.display();
                    match expectation.tag_name().name() {
                        "error" => assert!(
                            flags.contains(&Some("fatal")),
                            "{at}: no fatal {id}, got {flags:?}"
                        ),
                        "warning" => assert!(
                            flags.contains(&Some("warning")),
                            "{at}: no warning {id}, got {flags:?}"
                        ),
                        "success" => {
                            assert!(flags.is_empty(), "{at}: unexpected {id}, got {flags:?}");
                        }
                        _ => {}
                    }
                }
                count += 1;
            }
        }
    }

    Ok(count)
}

/// The flags of the fired findings with the id `id`.
fn fired_flags<'a>(findings: &'a [Finding], id: &str) -> Vec<Option<&'a str>> {
    findings
        .iter()
        .filter_map(|finding| match &finding.kind {
            FindingKind::Fired { info, .. } if info.id.as_deref() == Some(id) => {
                Some(info.flag.as_deref())
            }
            _ => None,
        })
        .collect()
}

/// The `.xml` files of `dir` (any case of the extension), sorted.
fn xml_files(dir: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut files = read_dir(dir)?
        .map(|entry| Ok(entry?.path()))
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
    files.retain(|path| {
        path.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("xml"))
    });
    files.sort();

    Ok(files)
}

impl FunctionSignatures for CenResolver {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(XS_NAMESPACE, "date") && arity == 1
    }
}

impl<'a> FunctionResolver<'a, Node<'a>> for CenResolver {
    fn call(
        &'a self,
        _name: &QName,
        args: &[Sequence<Node<'a>>],
        _ctx: &DynamicContext<'a, Node<'a>>,
    ) -> Result<Sequence<Node<'a>>, EvalError> {
        Ok(trimmed(args))
    }
}

impl<'a, 'input: 'a> FunctionResolver<'a, RoxNode<'a, 'input>> for CenResolver {
    fn call(
        &'a self,
        _name: &QName,
        args: &[Sequence<RoxNode<'a, 'input>>],
        _ctx: &DynamicContext<'a, RoxNode<'a, 'input>>,
    ) -> Result<Sequence<RoxNode<'a, 'input>>, EvalError> {
        Ok(trimmed(args))
    }
}

/// The first argument as `xs:string` without XML whitespace around it, like `cast_lexical`, `()`
/// for `()`.
fn trimmed<'a, N: XNode<'a>>(args: &[Sequence<N>]) -> Sequence<N> {
    args.iter()
        .flat_map(Sequence::atomize)
        .next()
        .map_or_else(Sequence::new, |value| {
            Sequence::from(
                value
                    .to_string()
                    .trim_matches([' ', '\t', '\r', '\n'])
                    .to_owned(),
            )
        })
}
