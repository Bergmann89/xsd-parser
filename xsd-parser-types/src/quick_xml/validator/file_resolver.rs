//! `document()` for rules that read code lists from files.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Error as IoError};
use std::path::{Path, PathBuf};

use thiserror::Error;
use xsd_parser_document::{BuildError, Document, Node};
use xsd_parser_xpath::{
    DynamicContext, EvalError, FunctionResolver, FunctionSignatures, QName, Sequence, FN_NAMESPACE,
};

/// `document(uri)` for rules that read code lists: holds the named files of a base directory,
/// loaded at construction as arena [`Document`]s.
#[derive(Debug)]
pub struct FileResolver {
    /// The directory the files are read from.
    base: PathBuf,
    /// The documents by the name `document()` is called with.
    documents: HashMap<String, Document>,
}

impl FileResolver {
    /// Creates a resolver without documents that reads relative names from `base_dir`.
    pub fn new<TPath>(base_dir: TPath) -> Self
    where
        TPath: Into<PathBuf>,
    {
        Self {
            base: base_dir.into(),
            documents: HashMap::new(),
        }
    }

    /// Loads `base_dir.join(name)` and makes it available as `document(name)`.
    ///
    /// # Errors
    ///
    /// Returns [`FileResolverError`] if the file cannot be read or is not well-formed XML.
    pub fn with_document(self, name: &str) -> Result<Self, FileResolverError> {
        self.with_document_at(name, name)
    }

    /// Loads the file at `path` and makes it available as `document(uri)`. A relative `path` is
    /// joined to the base directory, an absolute one replaces it.
    ///
    /// # Errors
    ///
    /// Returns [`FileResolverError`] if the file cannot be read or is not well-formed XML.
    pub fn with_document_at<TPath>(
        mut self,
        uri: &str,
        path: TPath,
    ) -> Result<Self, FileResolverError>
    where
        TPath: AsRef<Path>,
    {
        let path = self.base.join(path);
        let file = File::open(&path).map_err(|source| FileResolverError::Io {
            path: path.clone(),
            source,
        })?;

        let document = Document::from_reader(BufReader::new(file))
            .map_err(|source| FileResolverError::Xml { path, source })?;
        self.documents.insert(uri.to_owned(), document);

        Ok(self)
    }
}

impl FunctionSignatures for FileResolver {
    fn has_function(&self, name: &QName, arity: usize) -> bool {
        *name == QName::new(FN_NAMESPACE, "document") && arity == 1
    }
}

impl<'a> FunctionResolver<'a, Node<'a>> for FileResolver {
    fn call(
        &'a self,
        _name: &QName,
        args: &[Sequence<Node<'a>>],
        _ctx: &DynamicContext<'a, Node<'a>>,
    ) -> Result<Sequence<Node<'a>>, EvalError> {
        let [uri] = args else {
            return Err(EvalError::new("XPST0017", "document() takes one argument"));
        };

        match uri.atomize().as_slice() {
            [] => Ok(Sequence::new()),
            [uri] => {
                let uri = uri.to_string();

                self.documents
                    .get(&uri)
                    .map(|document| Sequence::from(document.root_node()))
                    .ok_or_else(|| {
                        EvalError::new("FODC0002", format!("document `{uri}` was not loaded"))
                    })
            }
            _ => Err(EvalError::new(
                "XPTY0004",
                "document() takes a single uri, found a sequence of several",
            )),
        }
    }
}

/// Error returned by [`FileResolver::with_document`] and [`FileResolver::with_document_at`].
#[derive(Debug, Error)]
pub enum FileResolverError {
    /// The file could not be opened or read.
    #[error("{}: {source}", path.display())]
    Io {
        /// The path that was opened.
        path: PathBuf,

        /// The underlying error.
        source: IoError,
    },

    /// The file is not well-formed XML.
    #[error("{}: {source}", path.display())]
    Xml {
        /// The path that was read.
        path: PathBuf,

        /// The underlying error.
        source: BuildError,
    },
}
