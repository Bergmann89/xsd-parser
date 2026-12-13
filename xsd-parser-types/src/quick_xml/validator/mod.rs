//! Streaming evaluation of `XPath` rules on a `quick-xml` event stream.
//!
//! A [`Rule`] is a context [`Pattern`](xsd_parser_xpath::stream::Pattern) with optional
//! variables and tests, all compiled `XPath` programs. A [`RuleGroup`] orders rules: for each
//! element only the first rule of a group whose context matches runs. A [`RuleSet`] bundles the
//! groups and works out which nodes of the document the rules need.
//!
//! A [`RuleStream`] is fed the events of one document. It matches every element against the
//! contexts on the stack of open elements and builds a tree of only the nodes the rules need.
//! The tests of the winning rule run on that tree as soon as everything they reach is complete,
//! usually when the context element closes, and every outcome goes to a [`RuleSink`] with the
//! location of the element, for example `/rsm:I[1]/ram:L[3]`. An evaluation error is the
//! outcome of its test and does not stop the stream, only malformed XML does.
//!
//! Rules whose paths cannot be bounded still give the same results, they only keep more of the
//! document, see [`RuleSet::class`].
//!
//! A set is planned with projection ([`RuleSet::new`]): it keeps every node a test reaches and
//! evaluates the test on that tree. [`RuleSet::with_accumulators`] computes the streamable parts
//! of a test, such as counts and existence checks, while the events pass by and evaluates only
//! the rest on the tree, which then keeps fewer nodes. Both give the same results. The rules of
//! a group run as queries that exclude the contexts of the earlier rules.
//!
//! Functions the rules call, such as `document(uri)`, come from a [`Resolver`]. A
//! [`FileResolver`] answers `document(uri)` with XML files loaded from disk.
//!
//! # Example
//!
//! ```
//! use quick_xml::events::Event;
//! use quick_xml::Reader;
//! use xsd_parser_types::quick_xml::validator::{Rule, RuleGroup, RuleResult, RuleSet, RuleStream};
//! use xsd_parser_types::xpath::stream::Pattern;
//! use xsd_parser_types::xpath::{Expr, Program, StaticContext};
//!
//! let ctx = StaticContext::new();
//! let context = Pattern::compile(&Expr::parse("//line")?, &ctx)?;
//! let test = Program::compile(&Expr::parse("xs:decimal(@price) > 0")?, &ctx)?;
//! let rules = RuleSet::new(vec![RuleGroup::new(vec![Rule::new(context).with_test(test)])]);
//!
//! let mut reader = Reader::from_str(r#"<doc><line price="1.5"/><line price="-1"/></doc>"#);
//! let mut stream = RuleStream::new(&rules, None, Vec::<RuleResult>::new());
//! loop {
//!     match reader.read_event()? {
//!         Event::Eof => break,
//!         event => stream.event(&event)?,
//!     }
//! }
//!
//! let outcomes: Vec<_> = stream
//!     .finish()?
//!     .into_iter()
//!     .map(|(_, _, location, outcome)| (location, outcome))
//!     .collect();
//! assert_eq!(
//!     outcomes,
//!     [("/doc[1]/line[1]".to_owned(), Ok(true)), ("/doc[1]/line[2]".to_owned(), Ok(false))]
//! );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod file_resolver;
mod rule;
mod sink;
mod stream;

use xsd_parser_document::Node;
use xsd_parser_xpath::FunctionResolver;

pub use self::file_resolver::{FileResolver, FileResolverError};
pub use self::rule::{
    Detail, PropertyDetail, Rule, RuleGroup, RuleId, RuleSet, Template, TemplatePart, TestInfo,
    TestKind,
};
pub use self::sink::{Finding, FindingKind, RuleResult, RuleSink, TestResult};
pub use self::stream::{RuleStream, StreamError};

/// The host function resolver of a [`RuleStream`]. The stream evaluates on short borrows of its
/// projected document, so the resolver has to work for every borrow; a resolver that owns its
/// code lists implements `impl<'a> FunctionResolver<'a, Node<'a>> for CodeLists`.
pub type Resolver = dyn for<'a> FunctionResolver<'a, Node<'a>>;
