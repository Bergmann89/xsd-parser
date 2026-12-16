//! Loading of Schematron files.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Debug;
use std::io::BufRead;
use std::mem::take;
use std::path::Path;

use quick_xml::{
    events::{BytesStart, Event},
    name::{NamespaceResolver, ResolveResult},
    Error as XmlError,
};
use tracing::instrument;
use url::Url;

use xsd_parser_runtime::{
    misc::Namespace,
    quick_xml::{
        DeserializeSync, Error as QuickXmlError, ErrorKind, IoReader, SliceReader, XmlReader,
        XmlReaderSync,
    },
};

use crate::models::schema::{
    sch::{Target, NS_SCH},
    SchematronId, SchematronInfo, SchematronRoot,
};

use super::resolver::{ResolveRequest, ResolveRequestType};
use super::{
    include_req, Error, Parser, Resolver, SchemaKind, SchemasBuilder, TargetNamespaces,
    TempSchemaId, XmlErrorWithLocation,
};

/// A loaded Schematron file, its `include` and `extends` targets are still temporary ids.
#[derive(Debug)]
pub(super) struct SchematronEntry {
    /// The temporary id of the file.
    id: TempSchemaId,
    /// The name the file was added with.
    name: Option<String>,
    /// The location the file was loaded from, `None` for a string or a reader.
    location: Option<Url>,
    /// The root element, any element an `include` can target.
    root: SchematronRoot,
    /// The temporary id of the file each `include` and `extends` `href` points to, by `href`.
    dependencies: BTreeMap<String, TempSchemaId>,
}

impl<TResolver> Parser<TResolver>
where
    TResolver: Resolver,
    TResolver::Buffer: BufRead,
{
    /// Add a new Schematron schema from the passed string.
    ///
    /// The Schematron schema is stored in
    /// [`Schemas::schematrons`](crate::Schemas::schematrons) without a name or location.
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
    /// The Schematron schema is stored in
    /// [`Schemas::schematrons`](crate::Schemas::schematrons) using the passed `name`.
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
        let root =
            RootReader::read(SliceReader::new(schematron)).map_err(XmlErrorWithLocation::from)?;
        let id = self.temp_schema_id();

        self.add_schematron(id, name, None, root);
        self.resolve_pending()?;

        Ok(self)
    }

    /// Add a new Schematron schema from the passed `reader`.
    ///
    /// The Schematron schema is stored in
    /// [`Schemas::schematrons`](crate::Schemas::schematrons) without a name or location.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the reader could not be read, the data
    /// could not be parsed or the schema uses a construct that is not supported.
    pub fn add_schematron_from_reader<TReader>(
        self,
        reader: TReader,
    ) -> Result<Self, Error<TResolver::Error>>
    where
        TReader: BufRead,
    {
        self.add_named_schematron_from_reader_impl(None, reader)
    }

    /// Add a new Schematron schema from the passed `reader`.
    ///
    /// The Schematron schema is stored in
    /// [`Schemas::schematrons`](crate::Schemas::schematrons) using the passed `name`.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the reader could not be read, the data
    /// could not be parsed or the schema uses a construct that is not supported.
    pub fn add_named_schematron_from_reader<TReader>(
        self,
        name: String,
        reader: TReader,
    ) -> Result<Self, Error<TResolver::Error>>
    where
        TReader: BufRead,
    {
        self.add_named_schematron_from_reader_impl(Some(name), reader)
    }

    #[instrument(err, level = "trace", skip(self, reader))]
    fn add_named_schematron_from_reader_impl<TReader>(
        mut self,
        name: Option<String>,
        reader: TReader,
    ) -> Result<Self, Error<TResolver::Error>>
    where
        TReader: BufRead,
    {
        let root = RootReader::read(IoReader::new(reader)).map_err(XmlErrorWithLocation::from)?;
        let id = self.temp_schema_id();

        self.add_schematron(id, name, None, root);
        self.resolve_pending()?;

        Ok(self)
    }

    /// Add a new Schematron schema from the passed file `path`.
    ///
    /// # Errors
    ///
    /// Will return an suitable error if the file could not be read, the data
    /// could not be parsed or the schema uses a construct that is not supported.
    #[instrument(err, level = "trace", skip(self))]
    pub fn add_schematron_from_file<TPath>(
        self,
        path: TPath,
    ) -> Result<Self, Error<TResolver::Error>>
    where
        TPath: AsRef<Path> + Debug,
    {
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
    pub fn add_schematron_from_files<TItems>(
        mut self,
        paths: TItems,
    ) -> Result<Self, Error<TResolver::Error>>
    where
        TItems: IntoIterator + Debug,
        TItems::Item: AsRef<Path> + Debug,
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

    /// Parses the Schematron schema from `buffer` and adds it.
    pub(super) fn load_schematron(
        &mut self,
        id: TempSchemaId,
        name: Option<String>,
        location: &Url,
        buffer: TResolver::Buffer,
    ) -> Result<TargetNamespaces, Error<TResolver::Error>> {
        let root =
            RootReader::read(IoReader::new(buffer)).map_err(|error| XmlErrorWithLocation {
                error,
                location: Some(location.clone()),
            })?;

        self.add_schematron(id, name, Some(location.clone()), root);

        Ok(TargetNamespaces::default())
    }

    /// Stores the file and queues the files its `href`s point to for loading, when includes are
    /// resolved. An `href` without a file part points into the file itself and is not queued.
    fn add_schematron(
        &mut self,
        id: TempSchemaId,
        name: Option<String>,
        location: Option<Url>,
        root: SchematronRoot,
    ) {
        let mut dependencies = BTreeMap::new();

        if self.resolve_includes {
            Target::hrefs(&root, |href| {
                let (target, _fragment) = href.split_once('#').unwrap_or((href, ""));
                if target.is_empty() || dependencies.contains_key(href) {
                    return;
                }

                let req = include_req(target, None, location.as_ref());
                let dependency = self.add_pending(SchemaKind::Schematron, req);

                dependencies.insert(href.to_owned(), dependency);
            });
        }

        self.schematrons.push(SchematronEntry {
            id,
            name,
            location,
            root,
            dependencies,
        });
    }
}

impl SchemasBuilder {
    /// Adds the Schematron files in load order and resolves their dependencies to ids. A file
    /// that was loaded twice under different temporary ids keeps one id, and a dependency that
    /// was never loaded is left out.
    pub(super) fn build_schematrons(&mut self) {
        let mut ids = HashMap::new();

        for (index, entry) in self.schematrons.iter().enumerate() {
            let id = SchematronId(index);
            ids.insert(entry.id, id);

            let alternative_ids = entry
                .location
                .as_ref()
                .and_then(|x| {
                    self.location_cache
                        .get(&(SchemaKind::Schematron, x.clone()))
                })
                .and_then(|x| x.ids.get(&None));
            for temp_id in alternative_ids.into_iter().flatten() {
                ids.insert(*temp_id, id);
            }
        }

        for entry in take(&mut self.schematrons) {
            let Some(&id) = ids.get(&entry.id) else {
                crate::unreachable!()
            };

            let dependencies = entry
                .dependencies
                .into_iter()
                .filter_map(|(href, temp_id)| Some((href, *ids.get(&temp_id)?)))
                .collect();

            self.schemas.schematrons.insert(
                id,
                SchematronInfo {
                    name: entry.name,
                    location: entry.location,
                    root: entry.root,
                    dependencies,
                },
            );
        }
    }
}

/// Reader that has read up to the root element of a Schematron file and hands the root start
/// tag out again.
struct RootReader<TReader> {
    /// The reader behind.
    inner: TReader,
    /// The root start tag, until it is handed out again.
    root: Option<Event<'static>>,
}

impl<TReader> RootReader<TReader> {
    /// Reads a Schematron file; the root element is any element an `include` can target. The
    /// root has to be in the Schematron namespace, the first start tag decides which type the
    /// rest of the file is read as.
    fn read<'a>(reader: TReader) -> Result<SchematronRoot, QuickXmlError>
    where
        TReader: XmlReaderSync<'a>,
    {
        let mut reader = Self {
            inner: reader,
            root: None,
        };

        let start = reader.peek_root()?;
        let (ns, local) = Self::root_name(&start)?;
        let mut reader = reader.with_error_info();

        let root = if ns == NS_SCH {
            match local.as_str() {
                "schema" => SchematronRoot::Schema(DeserializeSync::deserialize(&mut reader)?),
                "pattern" => SchematronRoot::Pattern(DeserializeSync::deserialize(&mut reader)?),
                "rule" => SchematronRoot::Rule(DeserializeSync::deserialize(&mut reader)?),
                "phase" => SchematronRoot::Phase(DeserializeSync::deserialize(&mut reader)?),
                "diagnostics" => {
                    SchematronRoot::Diagnostics(DeserializeSync::deserialize(&mut reader)?)
                }
                "diagnostic" => {
                    SchematronRoot::Diagnostic(DeserializeSync::deserialize(&mut reader)?)
                }
                "properties" => {
                    SchematronRoot::Properties(DeserializeSync::deserialize(&mut reader)?)
                }
                "property" => SchematronRoot::Property(DeserializeSync::deserialize(&mut reader)?),
                "let" => SchematronRoot::Let(DeserializeSync::deserialize(&mut reader)?),
                "ns" => SchematronRoot::Ns(DeserializeSync::deserialize(&mut reader)?),
                "title" => SchematronRoot::Title(DeserializeSync::deserialize(&mut reader)?),
                "p" => SchematronRoot::P(DeserializeSync::deserialize(&mut reader)?),
                "param" => SchematronRoot::Param(DeserializeSync::deserialize(&mut reader)?),
                "active" => SchematronRoot::Active(DeserializeSync::deserialize(&mut reader)?),
                "assert" => SchematronRoot::Assert(DeserializeSync::deserialize(&mut reader)?),
                "report" => SchematronRoot::Report(DeserializeSync::deserialize(&mut reader)?),
                "extends" => SchematronRoot::Extends(DeserializeSync::deserialize(&mut reader)?),
                _ => return Err(ErrorKind::UnexpectedEvent(Event::Start(start)).into()),
            }
        } else {
            return Err(ErrorKind::UnexpectedEvent(Event::Start(start)).into());
        };

        Ok(root)
    }

    /// Reads up to the first start tag, which `read_event` then returns first.
    fn peek_root<'a>(&mut self) -> Result<BytesStart<'static>, QuickXmlError>
    where
        TReader: XmlReaderSync<'a>,
    {
        loop {
            let event = self.inner.read_event()?.into_owned();

            match &event {
                Event::Start(x) | Event::Empty(x) => {
                    let start = x.clone();
                    self.root = Some(event);

                    return Ok(start);
                }
                Event::Eof => return Err(ErrorKind::UnexpectedEvent(event).into()),
                _ => (),
            }
        }
    }

    /// Returns the namespace and the local name of the root element `x`, the namespace is empty
    /// if the element is not in one or its prefix is not declared on `x`.
    fn root_name(x: &BytesStart<'_>) -> Result<(Namespace, String), QuickXmlError> {
        let mut resolver = NamespaceResolver::default();
        resolver.push(x).map_err(XmlError::from)?;
        let (ns, local) = resolver.resolve_element(x.name());
        let ns = match ns {
            ResolveResult::Bound(ns) => Namespace::new(ns.into_inner().as_bytes().to_vec()),
            ResolveResult::Unbound | ResolveResult::Unknown(_) => Namespace::EMPTY,
        };

        Ok((ns, local.as_ref().to_owned()))
    }
}

impl<TReader> XmlReader for RootReader<TReader>
where
    TReader: XmlReader,
{
    fn extend_error(&self, error: QuickXmlError) -> QuickXmlError {
        self.inner.extend_error(error)
    }
}

impl<'a, TReader> XmlReaderSync<'a> for RootReader<TReader>
where
    TReader: XmlReaderSync<'a>,
{
    fn read_event(&mut self) -> Result<Event<'a>, QuickXmlError> {
        if let Some(event) = self.root.take() {
            return Ok(event);
        }

        self.inner.read_event()
    }
}
