//! The core both builders fill the arena with.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use xsd_parser_xpath::{NodeKind, QName};

use super::document::{lookup_namespace, NodeData, NodeRef};
use super::{BuildError, Document, Node, NodeId};

/// Fills a [`Document`] with the elements, attributes and text of start, text and end calls.
///
/// It resolves namespace prefixes itself, so the caller passes raw (prefixed) names and the
/// `xmlns` attributes as they appear in the source. There is exactly one root element and text
/// outside of it must be whitespace. Adjacent text is merged into one text node. A namespace
/// declaration applies to the element that carries it and its descendants, an undeclared prefix
/// is an error.
#[derive(Debug)]
pub(crate) struct ArenaBuilder {
    /// The document filled so far, its nodes in document order.
    doc: Document,
    /// The id the next node gets.
    next: usize,
    /// The elements that are started but not yet ended, innermost last.
    open: Vec<OpenElement>,
    /// Whether the root element has been started.
    root_seen: bool,
    /// The shared copy of each expanded name.
    names: HashSet<Arc<QName>>,
}

impl ArenaBuilder {
    /// Creates a builder holding only the document node.
    pub(crate) fn new() -> Self {
        let document = NodeData::new(NodeKind::Document, None, None, None);

        Self {
            doc: Document {
                nodes: vec![document],
            },
            next: 1,
            open: Vec::new(),
            root_seen: false,
            names: HashSet::new(),
        }
    }

    /// Opens an element with all its attributes. `attributes` may contain `xmlns` and `xmlns:p`
    /// declarations.
    pub(crate) fn start_element(
        &mut self,
        name: &str,
        attributes: &[(&str, &str)],
    ) -> Result<(), BuildError> {
        let start = self.resolve_start(name, attributes)?;

        self.open_element(start, true)
    }

    /// Checks and resolves an element start without adding it: a second root element and
    /// undeclared prefixes are errors.
    pub(crate) fn resolve_start<'s>(
        &self,
        name: &'s str,
        attributes: &[(&'s str, &'s str)],
    ) -> Result<Start<'s>, BuildError> {
        if self.open.is_empty() && self.root_seen {
            return Err(BuildError::MultipleRoots);
        }

        let (namespaces, plain) = split_declarations(attributes);

        let (prefix, local) = split_name(name);
        let namespace = match prefix {
            Some(prefix) => Some(self.resolve_prefix(&namespaces, prefix)?),
            None => self.lookup_prefix(&namespaces, None),
        };

        let mut attribute_nodes = Vec::new();
        for (key, value) in plain {
            let (prefix, local) = split_name(key);
            let namespace = prefix
                .map(|prefix| self.resolve_prefix(&namespaces, prefix))
                .transpose()?;
            let name = QName {
                namespace,
                local: local.to_owned(),
            };

            attribute_nodes.push((prefix, name, value));
        }

        let name = QName {
            namespace,
            local: local.to_owned(),
        };

        Ok(Start {
            name,
            prefix,
            namespaces,
            attributes: attribute_nodes,
        })
    }

    /// Adds `start` as the innermost open element, with its attribute nodes only if
    /// `with_attributes`.
    pub(crate) fn open_element(
        &mut self,
        start: Start<'_>,
        with_attributes: bool,
    ) -> Result<(), BuildError> {
        self.root_seen = true;

        let parent = self.open.last().map_or(NodeRef::DOCUMENT, |open| open.node);
        let name = self.intern(start.name);
        let position = self.count_sibling(&name);
        let mut element = NodeData::new(NodeKind::Element, Some(name), start.prefix, Some(parent));
        element.namespaces = start.namespaces;
        element.position = position;
        let element = self.push(element)?;
        self.data_mut(parent).children.push(element);

        if with_attributes {
            for (prefix, name, value) in start.attributes {
                let name = self.intern(name);
                let mut attribute =
                    NodeData::new(NodeKind::Attribute, Some(name), prefix, Some(element));
                value.clone_into(&mut attribute.value);
                let attribute = self.push(attribute)?;
                self.data_mut(element).attributes.push(attribute);
            }
        }

        self.open.push(OpenElement {
            node: element,
            positions: HashMap::new(),
        });

        Ok(())
    }

    /// Adds text to the open element. Adjacent text is merged into one text node.
    pub(crate) fn text(&mut self, text: &str) -> Result<(), BuildError> {
        let Some(current) = self.open.last().map(|open| open.node) else {
            return if text.trim_ascii().is_empty() {
                Ok(())
            } else {
                Err(BuildError::TextOutsideRoot)
            };
        };

        if text.is_empty() {
            return Ok(());
        }

        let last = self.data_mut(current).children.last().copied();
        match last {
            Some(last) if self.data_mut(last).kind == NodeKind::Text => {
                self.data_mut(last).value.push_str(text);
            }
            _ => {
                let mut node = NodeData::new(NodeKind::Text, None, None, Some(current));
                text.clone_into(&mut node.value);
                let node = self.push(node)?;
                self.data_mut(current).children.push(node);
            }
        }

        Ok(())
    }

    /// Closes the innermost open element.
    pub(crate) fn end_element(&mut self) -> Result<(), BuildError> {
        let element = self.open.pop().ok_or(BuildError::UnexpectedEnd)?;
        let end = NodeId::try_from(self.next)?;
        self.data_mut(element.node).end = end;

        Ok(())
    }

    /// Ends the document: no element may be open and there has to be a root element. Gives the
    /// document node its extent; calling it again changes nothing.
    pub(crate) fn end_document(&mut self) -> Result<(), BuildError> {
        if !self.open.is_empty() {
            return Err(BuildError::UnclosedElements(self.open.len()));
        }

        if !self.root_seen {
            return Err(BuildError::MissingRoot);
        }

        let end = NodeId::try_from(self.next)?;
        self.data_mut(NodeRef::DOCUMENT).end = end;

        Ok(())
    }

    /// Finishes the document, see [`end_document`](Self::end_document).
    pub(crate) fn finish(mut self) -> Result<Document, BuildError> {
        self.end_document()?;

        Ok(self.doc)
    }

    /// The arena built so far. Closed elements have their final `end`, open ones do not.
    pub(crate) fn document(&self) -> &Document {
        &self.doc
    }

    /// The innermost open element.
    pub(crate) fn current(&self) -> Option<NodeId> {
        self.open.last().map(|open| open.node.id)
    }

    /// The innermost open element as a node.
    pub(crate) fn open_node(&self) -> Option<Node<'_>> {
        self.open.last().map(|open| open.node.resolve(&self.doc))
    }

    /// Number of nodes in the arena.
    pub(crate) fn len(&self) -> usize {
        self.doc.nodes.len()
    }

    /// Removes every node with an id from `from` on that is not in `keep`, a sorted list of ids,
    /// and drops the removed nodes from the child and attribute lists of the others. The parent
    /// of the first node loses only trailing children, so `from` has to be its last child.
    ///
    /// The ids of the kept nodes do not change and the removed ids are not handed out again. All
    /// elements from `from` on must be closed, and the ancestors of a kept node must be kept
    /// too unless they lie before `from`.
    pub(crate) fn compact(&mut self, from: NodeId, keep: &[NodeId]) {
        let start = self.doc.nodes.partition_point(|node| node.id < from);
        let parent = self.doc.nodes.get(start).and_then(|node| node.parent);
        let mut tail = self.doc.nodes.split_off(start);
        tail.retain(|node| keep.binary_search(&node.id).is_ok());
        for node in &mut tail {
            node.children
                .retain_mut(|node| node.remap(from, start, keep));
            node.attributes
                .retain_mut(|node| node.remap(from, start, keep));
            if let Some(parent) = &mut node.parent {
                parent.remap(from, start, keep);
            }
        }

        self.doc.nodes.append(&mut tail);

        let children = parent
            .and_then(|parent| self.doc.nodes.get_mut(parent.slot))
            .map(|parent| &mut parent.children);
        if let Some(children) = children {
            while children
                .last()
                .is_some_and(|last| last.id >= from && keep.binary_search(&last.id).is_err())
            {
                children.pop();
            }
        }
    }

    /// Counts an element named `name` among the children of the innermost open element and
    /// returns its position. The root element is the only child of the document node.
    fn count_sibling(&mut self, name: &Arc<QName>) -> u32 {
        let Some(parent) = self.open.last_mut() else {
            return 1;
        };

        let count = parent
            .positions
            .entry(Arc::as_ptr(name).addr())
            .or_insert(0);
        *count = count.saturating_add(1);

        *count
    }

    /// The shared copy of `name`, stored on first use.
    fn intern(&mut self, name: QName) -> Arc<QName> {
        if let Some(name) = self.names.get(&name) {
            return Arc::clone(name);
        }

        let name = Arc::new(name);
        self.names.insert(Arc::clone(&name));

        name
    }

    /// The namespace bound to `prefix`: the declarations of the element being opened first, then
    /// what the open elements declare. An empty URI undeclares the binding.
    fn lookup_prefix(
        &self,
        declared: &[(Option<String>, String)],
        prefix: Option<&str>,
    ) -> Option<String> {
        match declared
            .iter()
            .find(|(bound, _)| bound.as_deref() == prefix)
        {
            Some((_, uri)) => Some(uri.clone()).filter(|uri| !uri.is_empty()),
            None => lookup_namespace(self.open_node(), prefix).map(str::to_owned),
        }
    }

    /// Like [`lookup_prefix`](Self::lookup_prefix) for a prefix that has to be declared.
    fn resolve_prefix(
        &self,
        declared: &[(Option<String>, String)],
        prefix: &str,
    ) -> Result<String, BuildError> {
        self.lookup_prefix(declared, Some(prefix))
            .ok_or_else(|| BuildError::UnknownPrefix(prefix.to_owned()))
    }

    fn push(&mut self, mut node: NodeData) -> Result<NodeRef, BuildError> {
        let id = NodeId::try_from(self.next)?;
        node.id = id;
        self.next += 1;
        node.end = NodeId::try_from(self.next)?;
        let slot = self.doc.nodes.len();
        self.doc.nodes.push(node);

        Ok(NodeRef { id, slot })
    }

    fn data_mut(&mut self, node: NodeRef) -> &mut NodeData {
        // A reference to an open or just pushed node points into `nodes`: compaction moves only
        // closed nodes.
        &mut self.doc.nodes[node.slot]
    }
}

/// An element start resolved against the open elements, not yet added to the document.
#[derive(Debug)]
pub(crate) struct Start<'s> {
    /// The expanded name of the element.
    pub(crate) name: QName,
    /// The prefix the name was written with.
    prefix: Option<&'s str>,
    /// The namespace declarations of the element.
    namespaces: Declarations,
    /// The attributes as `(prefix, name, value)`.
    attributes: Vec<(Option<&'s str>, QName, &'s str)>,
}

/// An element that is started but not yet ended.
#[derive(Debug)]
struct OpenElement {
    /// The element in the arena.
    node: NodeRef,
    /// The children seen so far, keyed by the address of the name's shared copy in `names`.
    positions: HashMap<usize, u32>,
}

/// The namespace declarations of one element as `(prefix, uri)`, `None` is the default namespace.
type Declarations = Vec<(Option<String>, String)>;

/// Splits `attributes` into the namespace declarations and the other attributes.
fn split_declarations<'a>(
    attributes: &[(&'a str, &'a str)],
) -> (Declarations, Vec<(&'a str, &'a str)>) {
    let mut declared = Vec::new();
    let mut plain = Vec::new();
    for &(key, value) in attributes {
        if key == "xmlns" {
            declared.push((None, value.to_owned()));
        } else if let Some(prefix) = key.strip_prefix("xmlns:") {
            declared.push((Some(prefix.to_owned()), value.to_owned()));
        } else {
            plain.push((key, value));
        }
    }

    (declared, plain)
}

/// Splits a name as written into its prefix and its local part.
fn split_name(name: &str) -> (Option<&str>, &str) {
    match name.split_once(':') {
        Some((prefix, local)) => (Some(prefix), local),
        None => (None, name),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::ptr::eq;

    use xsd_parser_xpath::XNode;

    use super::{ArenaBuilder, Node, NodeId};

    #[test]
    fn compact_drops_the_unlisted_tail_and_the_references() -> Result<(), Box<dyn Error>> {
        let mut b = ArenaBuilder::new();
        b.start_element("r", &[])?;
        b.start_element("keep", &[("a", "1")])?;
        b.end_element()?;
        b.start_element("drop", &[("b", "2")])?;
        b.text("x")?;
        b.end_element()?;
        let before = b.len();
        b.compact(NodeId(4), &[]); // r=1, keep=2, @a=3, drop=4

        assert_eq!(before, 7);
        assert_eq!(b.len(), 4);
        let r = b
            .document()
            .root_node()
            .children()
            .next()
            .ok_or("missing")?;
        assert_eq!(r.children().count(), 1);
        b.end_element()?;
        let doc = b.finish()?;
        assert_eq!(doc.root_node().string_value(), "");

        Ok(())
    }

    #[test]
    fn compact_keeps_the_listed_nodes_under_their_ids() -> Result<(), Box<dyn Error>> {
        let mut b = ArenaBuilder::new();
        b.start_element("r", &[])?;
        b.start_element("e", &[("a", "1"), ("b", "2")])?;
        b.start_element("x", &[])?;
        b.end_element()?;
        b.start_element("y", &[])?;
        b.end_element()?;
        b.end_element()?;
        b.compact(NodeId(2), &[NodeId(2), NodeId(4), NodeId(6)]); // e=2, @a=3, @b=4, x=5, y=6
        b.start_element("late", &[])?;
        b.end_element()?;
        b.end_element()?;
        let doc = b.finish()?;

        let e = doc.node(NodeId(2)).ok_or("missing")?;
        let attributes: Vec<_> = e.attributes().map(Node::id).collect();
        let children: Vec<_> = e.children().map(Node::id).collect();
        assert_eq!(attributes, [NodeId(4)]);
        assert_eq!(children, [NodeId(6)]);
        assert_eq!(doc.node(NodeId(6)).ok_or("missing")?.parent(), Some(e));
        assert!(doc.node(NodeId(3)).is_none());
        assert_eq!(
            doc.node(NodeId(7))
                .ok_or("missing")?
                .qname()
                .ok_or("missing")?
                .local,
            "late"
        );
        assert_eq!(e.subtree_end(), NodeId(7));

        Ok(())
    }

    #[test]
    fn ids_are_not_reused_and_are_found_after_a_gap() -> Result<(), Box<dyn Error>> {
        let mut b = ArenaBuilder::new();
        b.start_element("r", &[])?;
        b.start_element("drop", &[("b", "2")])?;
        b.end_element()?;
        b.compact(NodeId(2), &[]); // r=1, drop=2, @b=3
        b.start_element("late", &[])?;
        b.end_element()?;
        b.end_element()?;
        let doc = b.finish()?;

        let r = doc.node(NodeId(1)).ok_or("missing")?;
        let late = r.children().next().ok_or("missing")?;
        assert_eq!(late.id(), NodeId(4));
        assert_eq!(late.qname().ok_or("missing")?.local, "late");
        assert_eq!(late.parent(), Some(r));
        assert_eq!(doc.node(NodeId(4)), Some(late));
        assert!(doc.node(NodeId(2)).is_none());
        assert!(doc.node(NodeId(5)).is_none());
        assert_eq!(r.subtree_end(), NodeId(5));

        Ok(())
    }

    #[test]
    fn repeated_names_are_stored_once() -> Result<(), Box<dyn Error>> {
        let mut b = ArenaBuilder::new();
        b.start_element("r", &[])?;
        b.start_element("a", &[("b", "1")])?;
        b.end_element()?;
        b.start_element("a", &[("b", "2")])?;
        b.end_element()?;
        b.start_element("p:a", &[("xmlns:p", "urn:p")])?;
        b.end_element()?;
        b.start_element("c", &[])?;
        b.end_element()?;
        b.end_element()?;
        let doc = b.finish()?;

        let r = doc.root_node().children().next().ok_or("missing")?;
        let children: Vec<_> = r.children().collect();
        let first = children[0].qname().ok_or("missing")?;
        let second = children[1].qname().ok_or("missing")?;
        let namespaced = children[2].qname().ok_or("missing")?;
        assert!(eq(first, second));
        assert_ne!(first, namespaced);

        let attributes = children[..2]
            .iter()
            .map(|child| child.attributes().next().and_then(Node::qname))
            .collect::<Option<Vec<_>>>()
            .ok_or("missing")?;
        assert!(eq(attributes[0], attributes[1]));

        Ok(())
    }
}
