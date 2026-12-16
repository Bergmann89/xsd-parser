//! Validates an XML document against a Schematron file and prints every finding.
//!
//! The example shows the whole way from a `.sch` file to a list of findings: the [`Parser`] loads
//! the file with everything it includes, the [`Interpreter`] resolves it into a `SchematronMeta`,
//! `rule_set` compiles its rules, and a [`RuleStream`] runs them while the document is read. It
//! exits with an error if there is a finding.
//!
//! Without arguments it checks the small invoice next to this file, which has a wrong total:
//!
//! ```sh
//! cargo run --example validate_schematron --features validator
//! cargo run --example validate_schematron --features validator -- rules.sch document.xml
//! ```
//!
//! See the `rule_stream` example of `xsd-parser-types` for rules that are built by hand.

use std::path::PathBuf;

use anyhow::{bail, Context, Error};
use clap::Parser as ClapParser;
use quick_xml::events::Event;
use quick_xml::Reader;
use xsd_parser::{Interpreter, Parser};
use xsd_parser_types::quick_xml::validator::{FileResolver, Finding, FindingKind, RuleStream};

#[derive(ClapParser)]
struct Args {
    /// The Schematron file with the rules.
    #[arg(default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/validate_schematron/invoice.sch"))]
    schema: PathBuf,

    /// The XML document to validate.
    #[arg(default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/validate_schematron/invoice.xml"))]
    document: PathBuf,
}

fn main() -> Result<(), Error> {
    let args = Args::parse();

    // Load the Schematron file. The default resolver reads the files it includes from disk.
    let schemas = Parser::new()
        .with_default_resolver()
        .add_schematron_from_file(&args.schema)?
        .finish();

    // Resolve includes, abstract rules and abstract patterns.
    let (types, _) = Interpreter::new(&schemas).finish()?;
    let schema = types
        .schematrons
        .values()
        .next()
        .context("the file contains no Schematron schema")?;

    // Compile the rules. Rules that call `document()` get their files from the resolver, add them
    // with `with_document`. `true` computes sums and counts while the document is read, so even
    // very large documents need little memory. `None` selects the default phase of the schema.
    let resolver = FileResolver::new(args.schema.parent().context("not a file")?);
    let rules = schema.rule_set(&resolver, true, None)?;

    // Feed the events of the document to the rules and collect what they find.
    let mut reader = Reader::from_file(&args.document)?;
    let mut stream = RuleStream::new(&rules, Some(&resolver), Vec::<Finding>::new());
    let mut buffer = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer)? {
            Event::Eof => break,
            event => stream.event(&event)?,
        }

        buffer.clear();
    }
    let findings = stream.finish()?;

    for finding in &findings {
        match &finding.kind {
            FindingKind::Fired { info, message, .. } => {
                let id = info.id.as_deref().unwrap_or("-");
                let flag = info.flag.as_deref().unwrap_or("error");

                println!("{}: {flag} [{id}]: {message}", finding.path);
            }
            FindingKind::Failed { error, .. } => {
                println!("{}: the rule could not be evaluated: {error}", finding.path);
            }
            _ => println!("{}: {:?}", finding.path, finding.kind),
        }
    }

    if !findings.is_empty() {
        bail!("{} finding(s)", findings.len());
    }

    println!("The document is valid");

    Ok(())
}
