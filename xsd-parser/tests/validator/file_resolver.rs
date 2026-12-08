//! `document()` over the files of a base directory.

use std::error::Error;
use std::fs::write;

use tempfile::tempdir;

use xsd_parser_types::document::Document;
use xsd_parser_types::quick_xml::validator::{FileResolver, FileResolverError};
use xsd_parser_xpath::{
    DynamicContext, EvalError, Expr, FunctionSignatures, Program, QName, StaticContext,
    FN_NAMESPACE,
};

const BASE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/validator/files/code lists"
);

#[test]
fn resolves_relative_to_the_base() -> Result<(), Box<dyn Error>> {
    let resolver = FileResolver::new(BASE).with_document("codes.xml")?;

    assert_eq!(
        eval(&resolver, "count(document('codes.xml')//code)"),
        Ok(vec!["3".into()])
    );

    Ok(())
}

#[test]
fn two_calls_give_the_same_node() -> Result<(), Box<dyn Error>> {
    let resolver = FileResolver::new(BASE).with_document("codes.xml")?;

    assert_eq!(
        eval(&resolver, "document('codes.xml') is document('codes.xml')"),
        Ok(vec!["true".into()])
    );

    Ok(())
}

#[test]
fn a_name_not_loaded_is_fodc0002() -> Result<(), Box<dyn Error>> {
    let resolver = FileResolver::new(BASE).with_document("codes.xml")?;

    let error = eval(&resolver, "document('broken.xml')").err();

    assert_eq!(error.as_ref().map(|error| error.code), Some("FODC0002"));
    assert!(error.is_some_and(|error| error.message.contains("broken.xml")));

    Ok(())
}

#[test]
fn missing_and_malformed_files_fail_at_construction() {
    let missing = FileResolver::new(BASE).with_document("missing.xml");
    let broken = FileResolver::new(BASE).with_document("broken.xml");

    assert!(matches!(
        missing,
        Err(FileResolverError::Io { path, .. }) if path.ends_with("code lists/missing.xml")
    ));
    assert!(matches!(
        broken,
        Err(FileResolverError::Xml { path, .. }) if path.ends_with("code lists/broken.xml")
    ));
}

#[test]
fn with_document_twice_replaces_the_entry() -> Result<(), Box<dyn Error>> {
    let dir = tempdir()?;
    let file = dir.path().join("codes.xml");
    write(&file, "<codes><code/></codes>")?;
    let resolver = FileResolver::new(dir.path()).with_document("codes.xml")?;
    write(&file, "<codes><code/><code/></codes>")?;

    let resolver = resolver.with_document("codes.xml")?;

    assert_eq!(
        eval(&resolver, "count(document('codes.xml')//code)"),
        Ok(vec!["2".into()])
    );

    Ok(())
}

#[test]
fn an_absolute_name_replaces_the_base() -> Result<(), Box<dyn Error>> {
    let name = format!("{BASE}/codes.xml");
    let resolver = FileResolver::new("/nonexistent").with_document(&name)?;

    assert_eq!(
        eval(&resolver, &format!("count(document('{name}')//code)")),
        Ok(vec!["3".into()])
    );

    Ok(())
}

#[test]
fn with_document_at_serves_the_file_under_the_uri() -> Result<(), Box<dyn Error>> {
    let resolver = FileResolver::new(BASE).with_document_at("urn:codes", "codes.xml")?;

    assert_eq!(
        eval(&resolver, "count(document('urn:codes')//code)"),
        Ok(vec!["3".into()])
    );
    assert_eq!(
        eval(&resolver, "count(document('codes.xml')//code)"),
        Err(EvalError::new(
            "FODC0002",
            "document `codes.xml` was not loaded"
        ))
    );

    Ok(())
}

#[test]
fn with_document_at_reports_the_path() {
    let missing = FileResolver::new(BASE).with_document_at("urn:missing", "missing.xml");
    let broken = FileResolver::new(BASE).with_document_at("urn:broken", "broken.xml");

    assert!(matches!(
        missing,
        Err(FileResolverError::Io { path, .. }) if path.ends_with("code lists/missing.xml")
    ));
    assert!(matches!(
        broken,
        Err(FileResolverError::Xml { path, .. }) if path.ends_with("code lists/broken.xml")
    ));
}

#[test]
fn empty_argument_gives_empty() -> Result<(), Box<dyn Error>> {
    let resolver = FileResolver::new(BASE).with_document("codes.xml")?;

    assert_eq!(eval(&resolver, "document(())"), Ok(vec![]));

    Ok(())
}

#[test]
fn two_items_are_xpty0004() -> Result<(), Box<dyn Error>> {
    let resolver = FileResolver::new(BASE).with_document("codes.xml")?;

    let error = eval(&resolver, "document(('a', 'b'))").err();

    assert_eq!(error.map(|error| error.code), Some("XPTY0004"));

    Ok(())
}

#[test]
fn declares_document_1_only() {
    let resolver = FileResolver::new(BASE);
    let name = |local| QName::new(FN_NAMESPACE, local);

    assert!(resolver.has_function(&name("document"), 1));
    assert!(!resolver.has_function(&name("document"), 2));
    assert!(!resolver.has_function(&name("tokenize"), 2));
}

#[test]
fn is_send_and_sync() {
    fn assert_sync<T>()
    where
        T: Send + Sync,
    {
    }

    assert_sync::<FileResolver>();
}

/// Evaluates `source` on a small document and returns the atomized items as text.
fn eval(resolver: &FileResolver, source: &str) -> Result<Vec<String>, EvalError> {
    let failed = |error: &dyn Error| EvalError::new("TEST", error.to_string());
    let ctx = StaticContext::new().resolver(resolver);
    let expr = Expr::parse(source).map_err(|error| failed(&error))?;
    let program = Program::compile(&expr, &ctx).map_err(|error| failed(&error))?;
    let document = Document::from_reader("<r/>".as_bytes()).map_err(|error| failed(&error))?;
    let dynamic = DynamicContext::new(document.root_node()).resolver(resolver);

    let items = program.evaluate(&dynamic)?;

    Ok(items.atomize().iter().map(ToString::to_string).collect())
}
