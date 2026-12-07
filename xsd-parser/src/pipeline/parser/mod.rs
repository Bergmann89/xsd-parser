//! XML Schema (XSD) parser and resolver infrastructure.
//!
//! This module defines the [`Parser`] type and supporting logic for loading,
//! resolving, and parsing XML Schema documents (`.xsd`) into structured [`Schemas`].
//!
//! The parser supports various input sources (e.g., files, strings, URLs) and
//! handles `<import>` and `<include>` logic using pluggable [`Resolver`] implementations.
//!
//! Parsed schemas can be passed to the [`Interpreter`](crate::Interpreter) for
//! further transformation into semantic types.
//!
//! # Example
//! ```rust,ignore
//! let schemas = Parser::new()
//!     .with_default_resolver()
//!     .add_schema_from_file("schema.xsd")?
//!     .finish();
//! ```

pub mod resolver;

mod error;

use std::borrow::Cow;
use std::collections::{btree_map::Entry, BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt::Debug;
use std::io::BufRead;
use std::mem::take;
use std::path::Path;

use quick_xml::events::{BytesStart, Event};
use resolver::{FileResolver, NoOpResolver, ResolveRequest};
use tracing::instrument;
use url::Url;

use xsd_parser_types::misc::{Namespace, NamespacePrefix};
use xsd_parser_types::quick_xml::{
    DeserializeSync, Error as QuickXmlError, ErrorKind, IoReader, RawByteStr, SliceReader,
    XmlReader, XmlReaderSync,
};

use crate::models::schema::{
    sch::{
        DiagnosticsContent, PatternContent, PhaseContent, RuleContent, Schema as SchematronSchema,
        SchemaContent as SchematronContent, NS_SCH,
    },
    xs::{Import, Schema, SchemaContent},
    NamespaceId, NamespaceInfo, Schemas,
};
use crate::models::schema::{Dependency, SchemaId, SchemaInfo, SchematronId, SchematronInfo};
use crate::pipeline::parser::resolver::ResolveRequestType;

pub use self::error::{Error, XmlErrorWithLocation};
pub use self::resolver::Resolver;

/// The [`Parser`] is responsible for loading and parsing XML Schema documents into
/// a structured [`Schemas`] representation.
///
/// It supports resolution of schema references such as `<import>` and `<include>`
/// using a pluggable [`Resolver`], and can read schema content from strings, files,
/// or URLs.
///
/// Internally, the parser maintains a queue of pending schema loads and a cache
/// to prevent duplicate resolutions. Once all schemas are processed, the
/// [`finish`](Self::finish) method returns the final [`Schemas`] collection.
///
/// A generic resolver type `TResolver` controls how external schemas are fetched.
/// By default, a no-op resolver is used, but file-based or custom resolvers can
/// be injected using [`with_resolver`](Self::with_resolver).
#[must_use]
#[derive(Default, Debug)]
pub struct Parser<TResolver = NoOpResolver> {
    cache: HashMap<(SchemaKind, Url), CacheEntry>,
    entries: Vec<ParserEntry>,
    pending: VecDeque<(TempSchemaId, SchemaKind, ResolveRequest)>,
    next_temp_id: TempSchemaId,

    resolver: TResolver,
    resolve_includes: bool,
    generate_prefixes: bool,
    alternative_prefixes: bool,
}

#[derive(Default, Debug, Clone, Copy, Hash, Eq, PartialEq, Ord, PartialOrd)]
struct TempSchemaId(usize);

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
enum ParserEntry {
    AnonymousNamespace,
    Namespace {
        prefix: NamespacePrefix,
        namespace: Namespace,
    },
    Schema {
        id: TempSchemaId,
        name: Option<String>,
        schema: Schema,
        location: Option<Url>,
        target_ns: Option<Namespace>,
        namespaces: Namespaces,
        dependencies: BTreeMap<String, Dependency<TempSchemaId>>,
    },
    Schematron {
        name: Option<String>,
        location: Option<Url>,
        schema: SchematronSchema,
    },
}

#[derive(Debug)]
struct SchemasBuilder {
    schemas: Schemas,
    entries: Vec<ParserEntry>,

    id_cache: HashMap<TempSchemaId, SchemaId>,
    prefix_cache: HashMap<Option<Namespace>, PrefixEntry>,
    location_cache: HashMap<(SchemaKind, Url), CacheEntry>,

    generate_prefixes: bool,
    alternative_prefixes: bool,
}

/// The kind of document a location is loaded as.
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
enum SchemaKind {
    Xsd,
    Schematron,
}

/// Parsed instances of one schema location, keyed by effective target namespace.
#[derive(Debug)]
struct CacheEntry {
    declared_ns: Option<Namespace>,
    ids: HashMap<Option<Namespace>, HashSet<TempSchemaId>>,
}

#[derive(Default, Debug)]
struct PrefixEntry {
    prefix: Option<NamespacePrefix>,
    alt_prefixes: HashSet<NamespacePrefix>,
}

impl Parser {
    /// Create a new [`Parser`] instance.
    pub fn new() -> Self {
        Self::default()
    }
}

impl<TResolver> Parser<TResolver> {
    /// Set the default resolver for this parser.
    ///
    /// The default resolver is just a simple [`FileResolver`].
    pub fn with_default_resolver(self) -> Parser<FileResolver> {
        self.with_resolver(FileResolver)
    }

    /// Set a custom defined resolver for this parser.
    pub fn with_resolver<XResolver: Resolver + 'static>(
        self,
        resolver: XResolver,
    ) -> Parser<XResolver> {
        let Self { entries, .. } = self;

        let cache = HashMap::new();
        let pending = VecDeque::new();

        Parser {
            cache,
            entries,
            pending,
            next_temp_id: TempSchemaId(0),

            resolver,
            resolve_includes: true,
            generate_prefixes: true,
            alternative_prefixes: true,
        }
    }

    /// Enable or disable resolving includes of parsed XML schemas.
    pub fn resolve_includes(mut self, value: bool) -> Self {
        self.resolve_includes = value;

        self
    }

    /// Instructs the parser to generate unique prefixes for a certain namespace
    /// if its actual prefix is already used.
    pub fn generate_prefixes(mut self, value: bool) -> Self {
        self.generate_prefixes = value;

        self
    }

    /// Instructs the parser to use alternate prefixes known from other
    /// schemas for a certain namespace if its actual prefix is unknown or
    /// already used.
    pub fn alternative_prefixes(mut self, value: bool) -> Self {
        self.alternative_prefixes = value;

        self
    }

    /// Finish the parsing process by returning the generated [`Schemas`] instance
    /// containing all parsed schemas.
    pub fn finish(self) -> Schemas {
        let builder = SchemasBuilder {
            schemas: Schemas::default(),
            entries: self.entries,

            id_cache: HashMap::new(),
            prefix_cache: HashMap::new(),
            location_cache: self.cache,

            generate_prefixes: self.generate_prefixes,
            alternative_prefixes: self.alternative_prefixes,
        };

        builder.build()
    }
}

impl<TResolver> Parser<TResolver>
where
    TResolver: Resolver,
{
    /// Add the default namespaces to this parser.
    ///
    /// The default namespaces are:
    /// - The anonymous namespace
    /// - [`NamespacePrefix::XS`] [`Namespace::XS`]
    /// - [`NamespacePrefix::XML`] [`Namespace::XML`]
    ///
    /// # Errors
    ///
    /// Forwards the errors from [`with_namespace`](Self::with_namespace).
    pub fn with_default_namespaces(self) -> Self {
        self.with_anonymous_namespace()
            .with_namespace(NamespacePrefix::XS, Namespace::XS)
            .with_namespace(NamespacePrefix::XML, Namespace::XML)
            .with_namespace(NamespacePrefix::XSI, Namespace::XSI)
    }

    /// Add a new namespace to this parser.
    ///
    /// This method will add a new namespace to the parser. This can be useful to
    /// pre-heat the prefixes for known namespace, or to define namespaces for
    /// custom defined types.
    ///
    /// This will not add any schema information. It's just a namespace definition.
    ///
    /// # Errors
    ///
    /// Will return an error if a problem or mismatch with the already existing
    /// namespaces was encountered.
    pub fn with_namespace(mut self, prefix: NamespacePrefix, namespace: Namespace) -> Self {
        self.entries
            .push(ParserEntry::Namespace { prefix, namespace });

        self
    }

    /// Adds the anonymous namespace to the resulting [`Schemas`] structure.
    ///
    /// The anonymous namespace does not have a namespace prefix, or a namespace
    /// URI. It is used for type definitions and schemas that do not provide a
    /// target namespace. Additionally it can be used to provide user defined types.
    pub fn with_anonymous_namespace(mut self) -> Self {
        self.entries.push(ParserEntry::AnonymousNamespace);

        self
    }
}

impl<TResolver> Parser<TResolver>
where
    TResolver: Resolver,
    TResolver::Buffer: BufRead,
{
    /// Add a new XML schema from the passed string.
    ///
    /// This will parse the XML schema represented by the provided string and add
    /// all schema information to the resulting [`Schemas`] structure.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the parser could not parse the provided
    /// schema.
    #[instrument(err, level = "trace", skip(self, schema))]
    pub fn add_schema_from_str(self, schema: &str) -> Result<Self, Error<TResolver::Error>> {
        self.add_named_schema_from_str_impl(None, schema)
    }

    /// Add a new XML schema from the passed string.
    ///
    /// This will parse the XML schema represented by the provided string and add
    /// all schema information to the resulting [`Schemas`] structure using the
    /// passed `name` for the schema.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the parser could not parse the provided
    /// schema.
    #[instrument(err, level = "trace", skip(self, schema))]
    pub fn add_named_schema_from_str(
        self,
        name: String,
        schema: &str,
    ) -> Result<Self, Error<TResolver::Error>> {
        self.add_named_schema_from_str_impl(Some(name), schema)
    }

    #[instrument(err, level = "trace", skip(self, schema))]
    fn add_named_schema_from_str_impl(
        mut self,
        name: Option<String>,
        schema: &str,
    ) -> Result<Self, Error<TResolver::Error>> {
        let reader = SliceReader::new(schema);
        let mut reader = SchemaReader::new(reader);

        let schema = Schema::deserialize(&mut reader).map_err(XmlErrorWithLocation::from)?;
        let id = self.temp_schema_id();

        self.add_schema(id, name, schema, None, reader.namespaces);
        self.resolve_pending()?;

        Ok(self)
    }

    /// Add a new XML schema from the passed `reader`.
    ///
    /// This will parse the XML schema represented by the provided reader and add
    /// all schema information to the resulting [`Schemas`] structure.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the parser could not read the data from
    /// the reader, or parse the schema provided by the reader.
    pub fn add_schema_from_reader<R: BufRead>(
        self,
        reader: R,
    ) -> Result<Self, Error<TResolver::Error>> {
        self.add_named_schema_from_reader_impl(None, reader)
    }

    /// Add a new XML schema from the passed `reader`.
    ///
    /// This will parse the XML schema represented by the provided reader and add
    /// all schema information to the resulting [`Schemas`] structure using the
    /// passed `name` as name for the schema.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the parser could not read the data from
    /// the reader, or parse the schema provided by the reader.
    pub fn add_named_schema_from_reader<R: BufRead>(
        self,
        name: String,
        reader: R,
    ) -> Result<Self, Error<TResolver::Error>> {
        self.add_named_schema_from_reader_impl(Some(name), reader)
    }

    #[instrument(err, level = "trace", skip(self, reader))]
    fn add_named_schema_from_reader_impl<R: BufRead>(
        mut self,
        name: Option<String>,
        reader: R,
    ) -> Result<Self, Error<TResolver::Error>> {
        let reader = IoReader::new(reader);
        let mut reader = SchemaReader::new(reader);

        let schema = Schema::deserialize(&mut reader).map_err(XmlErrorWithLocation::from)?;
        let id = self.temp_schema_id();

        self.add_schema(id, name, schema, None, reader.namespaces);
        self.resolve_pending()?;

        Ok(self)
    }

    /// Add a new XML schema from the passed file `path`.
    ///
    /// This will parse the XML schema represented by the provided filepath and
    /// add all schema information to the resulting [`Schemas`] structure.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the parser could not read the data from
    /// the file, or parse the schema content.
    #[instrument(err, level = "trace", skip(self))]
    pub fn add_schema_from_file<P: AsRef<Path> + Debug>(
        self,
        path: P,
    ) -> Result<Self, Error<TResolver::Error>> {
        let url = Self::file_url(path.as_ref())?;

        self.add_schema_from_url(url)
    }

    /// Add multiple XML schemas from the passed paths iterator.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the parser could not read the data from
    /// any file, or parse the schema content.
    #[instrument(err, level = "trace", skip(self))]
    pub fn add_schema_from_files<I>(mut self, paths: I) -> Result<Self, Error<TResolver::Error>>
    where
        I: IntoIterator + Debug,
        I::Item: AsRef<Path> + Debug,
    {
        for path in paths {
            self = self.add_schema_from_file(path)?;
        }

        Ok(self)
    }

    /// Add a new XML schema from the passed file `url`.
    ///
    /// This will parse the XML schema represented by the provided url and
    /// add all schema information to the resulting [`Schemas`] structure.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the parser could not resolve the URL
    /// using the provided resolver or the data from the resolver could not be
    /// parsed.
    #[instrument(err, level = "trace", skip(self))]
    pub fn add_schema_from_url(mut self, url: Url) -> Result<Self, Error<TResolver::Error>> {
        let req = ResolveRequest::new(url, ResolveRequestType::UserDefined);
        let id = self.temp_schema_id();

        self.resolve_location(id, SchemaKind::Xsd, req)?;
        self.resolve_pending()?;

        Ok(self)
    }

    /// Add a new Schematron schema from the passed string.
    ///
    /// The Schematron schema is stored in [`Schemas::schematrons`] without a name
    /// or location.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the string could not be parsed or the
    /// schema uses a construct that is not supported.
    #[instrument(err, level = "trace", skip(self, schematron))]
    pub fn add_schematron_from_str(
        self,
        schematron: &str,
    ) -> Result<Self, Error<TResolver::Error>> {
        self.add_named_schematron_from_str_impl(None, schematron)
    }

    /// Add a new Schematron schema from the passed string.
    ///
    /// The Schematron schema is stored in [`Schemas::schematrons`] using the
    /// passed `name` for the schema.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the string could not be parsed or the
    /// schema uses a construct that is not supported.
    #[instrument(err, level = "trace", skip(self, schematron))]
    pub fn add_named_schematron_from_str(
        self,
        name: String,
        schematron: &str,
    ) -> Result<Self, Error<TResolver::Error>> {
        self.add_named_schematron_from_str_impl(Some(name), schematron)
    }

    #[instrument(err, level = "trace", skip(self, schematron))]
    fn add_named_schematron_from_str_impl(
        mut self,
        name: Option<String>,
        schematron: &str,
    ) -> Result<Self, Error<TResolver::Error>> {
        let schema = SchemaReader::read_schematron(SliceReader::new(schematron))
            .map_err(XmlErrorWithLocation::from)?;

        self.add_schematron(name, None, schema)?;

        Ok(self)
    }

    /// Add a new Schematron schema from the passed `reader`.
    ///
    /// The Schematron schema is stored in [`Schemas::schematrons`] without a name
    /// or location.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the reader could not be read, the data
    /// could not be parsed or the schema uses a construct that is not supported.
    pub fn add_schematron_from_reader<R: BufRead>(
        self,
        reader: R,
    ) -> Result<Self, Error<TResolver::Error>> {
        self.add_named_schematron_from_reader_impl(None, reader)
    }

    /// Add a new Schematron schema from the passed `reader`.
    ///
    /// The Schematron schema is stored in [`Schemas::schematrons`] using the
    /// passed `name` for the schema.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the reader could not be read, the data
    /// could not be parsed or the schema uses a construct that is not supported.
    pub fn add_named_schematron_from_reader<R: BufRead>(
        self,
        name: String,
        reader: R,
    ) -> Result<Self, Error<TResolver::Error>> {
        self.add_named_schematron_from_reader_impl(Some(name), reader)
    }

    #[instrument(err, level = "trace", skip(self, reader))]
    fn add_named_schematron_from_reader_impl<R: BufRead>(
        mut self,
        name: Option<String>,
        reader: R,
    ) -> Result<Self, Error<TResolver::Error>> {
        let schema = SchemaReader::read_schematron(IoReader::new(reader))
            .map_err(XmlErrorWithLocation::from)?;

        self.add_schematron(name, None, schema)?;

        Ok(self)
    }

    /// Add a new Schematron schema from the passed file `path`.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the file could not be read, the data
    /// could not be parsed or the schema uses a construct that is not supported.
    #[instrument(err, level = "trace", skip(self))]
    pub fn add_schematron_from_file<P: AsRef<Path> + Debug>(
        self,
        path: P,
    ) -> Result<Self, Error<TResolver::Error>> {
        let url = Self::file_url(path.as_ref())?;

        self.add_schematron_from_url(url)
    }

    /// Add multiple Schematron schemas from the passed paths iterator.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if any file could not be read, parsed or
    /// uses a construct that is not supported.
    #[instrument(err, level = "trace", skip(self))]
    pub fn add_schematron_from_files<I>(mut self, paths: I) -> Result<Self, Error<TResolver::Error>>
    where
        I: IntoIterator + Debug,
        I::Item: AsRef<Path> + Debug,
    {
        for path in paths {
            self = self.add_schematron_from_file(path)?;
        }

        Ok(self)
    }

    /// Add a new Schematron schema from the passed `url`.
    ///
    /// A location that was already loaded as Schematron is not added a second
    /// time. The same location can still be loaded once as XML schema too.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the URL could not be resolved, the data
    /// could not be parsed or the schema uses a construct that is not supported.
    #[instrument(err, level = "trace", skip(self))]
    pub fn add_schematron_from_url(mut self, url: Url) -> Result<Self, Error<TResolver::Error>> {
        let req = ResolveRequest::new(url, ResolveRequestType::UserDefined);
        let id = self.temp_schema_id();

        self.resolve_location(id, SchemaKind::Schematron, req)?;
        self.resolve_pending()?;

        Ok(self)
    }

    fn file_url(path: &Path) -> Result<Url, Error<TResolver::Error>> {
        let path = path
            .canonicalize()
            .map_err(|_| Error::InvalidFilePath(path.to_path_buf()))?;

        Url::from_file_path(&path).map_err(|()| Error::InvalidFilePath(path))
    }

    fn add_schematron(
        &mut self,
        name: Option<String>,
        location: Option<Url>,
        schema: SchematronSchema,
    ) -> Result<(), Error<TResolver::Error>> {
        if let Some(construct) = unsupported_schematron(&schema) {
            return Err(Error::UnsupportedSchematron {
                location,
                construct,
            });
        }

        self.entries.push(ParserEntry::Schematron {
            name,
            location,
            schema,
        });

        Ok(())
    }

    fn temp_schema_id(&mut self) -> TempSchemaId {
        let id = self.next_temp_id;

        self.next_temp_id.0 = self.next_temp_id.0.wrapping_add(1);

        id
    }

    fn add_pending(&mut self, kind: SchemaKind, req: ResolveRequest) -> TempSchemaId {
        tracing::debug!("Add pending resolve request: {req:#?}");

        let id = self.temp_schema_id();

        self.pending.push_back((id, kind, req));

        id
    }

    fn resolve_pending(&mut self) -> Result<(), Error<TResolver::Error>> {
        while let Some((id, kind, req)) = self.pending.pop_front() {
            self.resolve_location(id, kind, req)?;
        }

        Ok(())
    }

    #[instrument(err, level = "trace", skip(self))]
    fn resolve_location(
        &mut self,
        id: TempSchemaId,
        kind: SchemaKind,
        req: ResolveRequest,
    ) -> Result<(), Error<TResolver::Error>> {
        tracing::debug!("Process resolve request: {req:#?}");

        let Some((name, location, buffer)) =
            self.resolver.resolve(&req).map_err(Error::resolver)?
        else {
            return Err(Error::UnableToResolve(Box::new(req)));
        };

        let key = (kind, location);
        if let Some(entry) = self.cache.get_mut(&key) {
            let target_ns = match kind {
                SchemaKind::Xsd => Self::effective_ns(&key.1, &req, entry.declared_ns.as_ref())?,
                SchemaKind::Schematron => None,
            };

            if let Some(ids) = entry.ids.get_mut(&target_ns) {
                ids.insert(id);

                return Ok(());
            }
        }

        let (declared_ns, target_ns) = match kind {
            SchemaKind::Xsd => self.load_xsd(id, name, &key.1, &req, buffer)?,
            SchemaKind::Schematron => {
                self.load_schematron(name, &key.1, buffer)?;

                (None, None)
            }
        };

        self.cache
            .entry(key)
            .or_insert_with(|| CacheEntry {
                declared_ns,
                ids: HashMap::new(),
            })
            .ids
            .entry(target_ns)
            .or_default()
            .insert(id);

        Ok(())
    }

    /// Parses the Schematron schema from `buffer` and adds it.
    fn load_schematron(
        &mut self,
        name: Option<String>,
        location: &Url,
        buffer: TResolver::Buffer,
    ) -> Result<(), Error<TResolver::Error>> {
        let schema = SchemaReader::read_schematron(IoReader::new(buffer)).map_err(|error| {
            XmlErrorWithLocation {
                error,
                location: Some(location.clone()),
            }
        })?;

        self.add_schematron(name, Some(location.clone()), schema)
    }

    /// Parses the XML schema from `buffer`, adds it and returns its declared and
    /// effective target namespace.
    fn load_xsd(
        &mut self,
        id: TempSchemaId,
        name: Option<String>,
        location: &Url,
        req: &ResolveRequest,
        buffer: TResolver::Buffer,
    ) -> Result<DeclaredAndTargetNs, Error<TResolver::Error>> {
        let reader = IoReader::new(buffer);
        let reader = SchemaReader::new(reader);
        let mut reader = reader.with_error_info();

        let mut schema =
            Schema::deserialize(&mut reader).map_err(|error| XmlErrorWithLocation {
                error,
                location: Some(location.clone()),
            })?;

        let declared_ns = schema
            .target_namespace
            .as_deref()
            .map(|ns| Namespace::from(ns.as_bytes().to_owned()));
        let target_ns = Self::effective_ns(location, req, declared_ns.as_ref())?;

        if declared_ns.is_none() {
            schema.target_namespace = target_ns.as_ref().map(ToString::to_string);
        }

        let reader = reader.into_inner();

        self.add_schema(id, name, schema, Some(location.clone()), reader.namespaces);

        Ok((declared_ns, target_ns))
    }

    /// Returns the namespace a schema of `location` gets for `req`: its declared
    /// namespace or, for a chameleon include, the namespace of the including schema.
    fn effective_ns(
        location: &Url,
        req: &ResolveRequest,
        declared_ns: Option<&Namespace>,
    ) -> Result<Option<Namespace>, Error<TResolver::Error>> {
        let include_ns = (req.request_type == ResolveRequestType::IncludeRequest)
            .then_some(req.current_ns.as_ref())
            .flatten();

        match (declared_ns, include_ns) {
            (Some(found), Some(expected)) if found != expected => {
                Err(Error::MismatchingTargetNamespace {
                    location: location.clone(),
                    found: found.clone(),
                    expected: expected.clone(),
                })
            }
            (Some(ns), _) | (None, Some(ns)) => Ok(Some(ns.clone())),
            (None, None) => Ok(None),
        }
    }

    fn add_schema(
        &mut self,
        id: TempSchemaId,
        name: Option<String>,
        schema: Schema,
        location: Option<Url>,
        namespaces: Namespaces,
    ) {
        tracing::debug!(
            "Process schema (location={:?}, target_namespace={:?}",
            location.as_ref().map(Url::as_str),
            &schema.target_namespace
        );

        let target_ns = schema
            .target_namespace
            .as_deref()
            .map(|ns| Namespace::from(ns.as_bytes().to_owned()));
        let mut dependencies = BTreeMap::new();

        if self.resolve_includes {
            for content in &schema.content {
                match content {
                    SchemaContent::Import(x) => {
                        if let Some(req) = import_req(x, target_ns.clone(), location.as_ref()) {
                            let location = req.requested_location.clone();
                            let id = self.add_pending(SchemaKind::Xsd, req);
                            dependencies.insert(location, Dependency::Import(id));
                        }
                    }
                    SchemaContent::Include(x) => {
                        let req =
                            include_req(&x.schema_location, target_ns.clone(), location.as_ref());
                        let location = req.requested_location.clone();
                        let id = self.add_pending(SchemaKind::Xsd, req);
                        dependencies.insert(location, Dependency::Include(id));
                    }
                    SchemaContent::Redefine(x) => {
                        let req =
                            include_req(&x.schema_location, target_ns.clone(), location.as_ref());
                        let location = req.requested_location.clone();
                        let id = self.add_pending(SchemaKind::Xsd, req);
                        dependencies.insert(location, Dependency::Redefine(id));
                    }
                    SchemaContent::Override(x) => {
                        let req =
                            include_req(&x.schema_location, target_ns.clone(), location.as_ref());
                        let location = req.requested_location.clone();
                        let id = self.add_pending(SchemaKind::Xsd, req);
                        dependencies.insert(location, Dependency::Override(id));
                    }
                    _ => (),
                }
            }
        }

        self.entries.push(ParserEntry::Schema {
            id,
            name,
            schema,
            location,
            target_ns,
            namespaces,
            dependencies,
        });
    }
}

/// The declared and the effective target namespace of a loaded schema.
type DeclaredAndTargetNs = (Option<Namespace>, Option<Namespace>);

struct SchemaReader<R> {
    inner: R,
    namespaces: Namespaces,
    root_name: Option<(Namespace, String)>,
}

type Namespaces = BTreeMap<Option<Namespace>, Vec<NamespacePrefix>>;

impl<R> SchemaReader<R> {
    fn new(inner: R) -> Self {
        Self {
            inner,
            namespaces: BTreeMap::new(),
            root_name: None,
        }
    }

    /// Reads a Schematron schema; the root element must be the Schematron `schema` element.
    fn read_schematron<'a>(reader: R) -> Result<SchematronSchema, QuickXmlError>
    where
        R: XmlReaderSync<'a>,
    {
        let mut reader = Self::new(reader).with_error_info();
        let schema = SchematronSchema::deserialize(&mut reader)?;
        reader.into_inner().check_schematron_root()?;

        Ok(schema)
    }

    /// Fails if the root element read so far is not the Schematron `schema` element.
    fn check_schematron_root(&self) -> Result<(), QuickXmlError> {
        if matches!(&self.root_name, Some((ns, local)) if *ns == NS_SCH && local == "schema") {
            return Ok(());
        }

        let name = format!("{{{NS_SCH}}}schema");

        Err(ErrorKind::MissingElement(RawByteStr::from_slice(name.as_bytes())).into())
    }
}

impl<R> XmlReader for SchemaReader<R>
where
    R: XmlReader,
{
    fn extend_error(&self, error: QuickXmlError) -> QuickXmlError {
        self.inner.extend_error(error)
    }
}

impl<'a, R> XmlReaderSync<'a> for SchemaReader<R>
where
    R: XmlReaderSync<'a>,
{
    fn read_event(&mut self) -> Result<Event<'a>, QuickXmlError> {
        let event = self.inner.read_event()?;

        if let Event::Start(x) | Event::Empty(x) = &event {
            if self.root_name.is_none() {
                self.root_name = Some(root_name(x)?);
            }

            for a in x.attributes() {
                let a = a?;
                if matches!(a.key.prefix(), Some(x) if x.as_ref() == "xmlns") {
                    let prefix =
                        NamespacePrefix::new(a.key.local_name().as_ref().as_bytes().to_owned());
                    let namespace = Namespace::new(a.value.into_owned().into_bytes());

                    self.namespaces
                        .entry(Some(namespace))
                        .or_default()
                        .push(prefix);
                }
            }
        }

        Ok(event)
    }
}

/// Returns the namespace and the local name of the root element `x`.
fn root_name(x: &BytesStart<'_>) -> Result<(Namespace, String), QuickXmlError> {
    let name = x.name();
    let local = name.local_name().as_ref().to_owned();
    let prefix = name.prefix().map(|prefix| prefix.as_ref().to_owned());

    for a in x.attributes() {
        let a = a?;
        let declared = match &prefix {
            Some(prefix) => {
                matches!(a.key.prefix(), Some(x) if x.as_ref() == "xmlns")
                    && a.key.local_name().as_ref() == prefix
            }
            None => a.key.as_ref() == "xmlns",
        };

        if declared {
            return Ok((Namespace::new(a.value.into_owned().into_bytes()), local));
        }
    }

    Ok((Namespace::EMPTY, local))
}

fn unsupported_schematron(schema: &SchematronSchema) -> Option<&'static str> {
    let has_include = schema.content.iter().any(|item| match item {
        SchematronContent::Include(_) => true,
        SchematronContent::Phase(x) => x
            .content
            .iter()
            .any(|x| matches!(x, PhaseContent::Include(_))),
        SchematronContent::Diagnostics(x) => x
            .content
            .iter()
            .any(|x| matches!(x, DiagnosticsContent::Include(_))),
        SchematronContent::Pattern(x) => x.content.iter().any(|x| match x {
            PatternContent::Include(_) => true,
            PatternContent::Rule(x) => x
                .content
                .iter()
                .any(|x| matches!(x, RuleContent::Include(_))),
            _ => false,
        }),
        _ => false,
    });

    if has_include {
        return Some("include");
    }

    let has_extends_href = schema.content.iter().any(|item| match item {
        SchematronContent::Pattern(x) => x.content.iter().any(|x| match x {
            PatternContent::Rule(x) => x
                .content
                .iter()
                .any(|x| matches!(x, RuleContent::Extends(x) if x.href.is_some())),
            _ => false,
        }),
        _ => false,
    });

    has_extends_href.then_some("extends href")
}

impl SchemasBuilder {
    fn build(mut self) -> Schemas {
        self.build_id_cache();
        self.build_prefix_cache();

        for entry in take(&mut self.entries) {
            match entry {
                ParserEntry::AnonymousNamespace => {
                    self.get_or_create_namespace_info_mut(None);
                }
                ParserEntry::Namespace { namespace, .. } => {
                    self.get_or_create_namespace_info_mut(Some(namespace));
                }
                ParserEntry::Schema {
                    id,
                    name,
                    schema,
                    location,
                    target_ns,
                    namespaces: _,
                    dependencies,
                } => {
                    self.add_schema(id, target_ns, name, location, schema, dependencies);
                }
                ParserEntry::Schematron {
                    name,
                    location,
                    schema,
                } => {
                    let id = SchematronId(self.schemas.schematrons.len());

                    self.schemas.schematrons.insert(
                        id,
                        SchematronInfo {
                            name,
                            location,
                            schema,
                        },
                    );
                }
            }
        }

        self.determine_prefixes();

        self.schemas
    }

    fn build_id_cache(&mut self) {
        for entry in &self.entries {
            if let ParserEntry::Schema {
                id: temp_id,
                location,
                target_ns,
                ..
            } = entry
            {
                let id = self.schemas.next_schema_id();
                self.id_cache.insert(*temp_id, id);

                if let Some(alternative_ids) = location
                    .as_ref()
                    .and_then(|x| self.location_cache.get(&(SchemaKind::Xsd, x.clone())))
                    .and_then(|x| x.ids.get(target_ns))
                {
                    for temp_id in alternative_ids {
                        self.id_cache.insert(*temp_id, id);
                    }
                }
            }
        }
    }

    fn build_prefix_cache(&mut self) {
        for entry in &self.entries {
            match entry {
                ParserEntry::AnonymousNamespace => {
                    self.prefix_cache.entry(None).or_default();
                }
                ParserEntry::Namespace { prefix, namespace } => {
                    self.prefix_cache
                        .entry(Some(namespace.clone()))
                        .or_default()
                        .prefix = Some(prefix.clone());
                }
                ParserEntry::Schematron { .. } => (),
                ParserEntry::Schema {
                    target_ns,
                    namespaces,
                    ..
                } => {
                    let prefix = namespaces
                        .get(target_ns)
                        .and_then(|prefixes| prefixes.first())
                        .cloned();
                    let entry = self.prefix_cache.entry(target_ns.clone()).or_default();

                    if entry.prefix.is_none() {
                        entry.prefix = prefix;
                    } else if let Some(prefix) = prefix {
                        entry.alt_prefixes.insert(prefix);
                    }

                    for (namespace, prefixes) in namespaces {
                        for prefix in prefixes {
                            self.prefix_cache
                                .entry(namespace.clone())
                                .or_default()
                                .alt_prefixes
                                .insert(prefix.clone());
                        }
                    }
                }
            }
        }
    }

    fn add_schema(
        &mut self,
        id: TempSchemaId,
        namespace: Option<Namespace>,
        name: Option<String>,
        location: Option<Url>,
        schema: Schema,
        dependencies: BTreeMap<String, Dependency<TempSchemaId>>,
    ) {
        self.schemas.last_schema_id = self.schemas.last_schema_id.wrapping_add(1);
        let schema_id = *self.id_cache.get(&id).unwrap();

        let (namespace_id, namespace_info) = self.get_or_create_namespace_info_mut(namespace);
        namespace_info.schemas.push(schema_id);

        let dependencies = dependencies
            .into_iter()
            .filter_map(|(location, dep)| {
                let id = *self.id_cache.get(&*dep)?;
                let dep = dep.map(|_| id);
                Some((location, dep))
            })
            .collect();

        match self.schemas.schemas.entry(schema_id) {
            Entry::Vacant(e) => e.insert(SchemaInfo {
                name,
                schema,
                location,
                namespace_id,
                dependencies,
            }),
            Entry::Occupied(_) => crate::unreachable!(),
        };
    }

    fn get_or_create_namespace_info_mut(
        &mut self,
        namespace: Option<Namespace>,
    ) -> (NamespaceId, &mut NamespaceInfo) {
        match self.schemas.known_namespaces.entry(namespace) {
            Entry::Occupied(e) => {
                let id = *e.get();
                let info = self.schemas.namespace_infos.get_mut(&id).unwrap();

                (id, info)
            }
            Entry::Vacant(e) => {
                let id = if e.key().is_none() {
                    NamespaceId::ANONYMOUS
                } else {
                    self.schemas.last_namespace_id = self.schemas.last_namespace_id.wrapping_add(1);

                    NamespaceId(self.schemas.last_namespace_id)
                };

                let namespace = e.key().clone();
                e.insert(id);

                let info = match self.schemas.namespace_infos.entry(id) {
                    Entry::Vacant(e) => e.insert(NamespaceInfo::new(namespace)),
                    Entry::Occupied(_) => crate::unreachable!(),
                };

                (id, info)
            }
        }
    }

    fn determine_prefixes(&mut self) {
        // Insert main prefixes
        for (id, info) in &mut self.schemas.namespace_infos {
            if info.prefix.is_some() {
                continue;
            }

            let entry = &mut self.prefix_cache.get(&info.namespace).unwrap();
            if let Some(prefix) = &entry.prefix {
                if let Entry::Vacant(e) = self.schemas.known_prefixes.entry(prefix.clone()) {
                    info.prefix = Some(e.key().clone());
                    e.insert(*id);
                }
            }
        }

        // Fallback to alternate prefixes
        if self.alternative_prefixes {
            for (id, info) in &mut self.schemas.namespace_infos {
                if info.prefix.is_some() {
                    continue;
                }

                let entry = &mut self.prefix_cache.get(&info.namespace).unwrap();
                for alt in &entry.alt_prefixes {
                    if let Entry::Vacant(e) = self.schemas.known_prefixes.entry(alt.clone()) {
                        info.prefix = Some(e.key().clone());
                        e.insert(*id);
                    }
                }
            }
        }

        // Fallback to generated prefix
        if self.generate_prefixes {
            for (id, info) in &mut self.schemas.namespace_infos {
                if info.prefix.is_some() {
                    continue;
                }

                let entry = &mut self.prefix_cache.get(&info.namespace).unwrap();
                let prefix = entry
                    .prefix
                    .clone()
                    .or_else(|| entry.alt_prefixes.iter().next().cloned());
                if let Some(prefix) = prefix {
                    let ext = format!("_{}", id.0);
                    let ext = ext.as_bytes();

                    let mut p = prefix.0.into_owned();
                    p.extend_from_slice(ext);

                    let prefix = NamespacePrefix(Cow::Owned(p));
                    info.prefix = Some(prefix.clone());
                    self.schemas.known_prefixes.insert(prefix, *id);
                }
            }
        }
    }
}

fn import_req(
    import: &Import,
    current_ns: Option<Namespace>,
    current_location: Option<&Url>,
) -> Option<ResolveRequest> {
    let location = import.schema_location.as_ref()?;

    let mut req = ResolveRequest::new(location, ResolveRequestType::ImportRequest);

    if let Some(ns) = current_ns {
        req = req.current_ns(ns);
    }

    if let Some(ns) = &import.namespace {
        req = req.requested_ns(Namespace::from(ns.as_bytes().to_owned()));
    }

    if let Some(current_location) = current_location {
        req = req.current_location(current_location.clone());
    }

    Some(req)
}

fn include_req(
    schema_location: &str,
    current_ns: Option<Namespace>,
    current_location: Option<&Url>,
) -> ResolveRequest {
    let mut req = ResolveRequest::new(schema_location, ResolveRequestType::IncludeRequest);

    if let Some(ns) = current_ns {
        req = req.current_ns(ns);
    }

    if let Some(current_location) = current_location {
        req = req.current_location(current_location.clone());
    }

    req
}
