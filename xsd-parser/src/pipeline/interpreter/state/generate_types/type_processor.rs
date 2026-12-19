use std::collections::{HashMap, HashSet, VecDeque};
use std::{borrow::Cow, collections::btree_map::Entry};

use tracing::instrument;
use xsd_parser_runtime::{misc::Namespace, xml::QName};

use crate::models::meta::{
    BuildInMeta, MetaType, MetaTypeVariant, MetaTypes, ReferenceMeta, WhiteSpace,
};
use crate::models::schema::{
    xs::{FormChoiceType, Schema},
    NamespaceId, SchemaId, Schemas,
};
use crate::models::{IdentCache, IdentType, Name, TypeIdent};
use crate::traits::{NameBuilder, NameBuilderExt as _};

use super::super::{parse_qname, Error, Node, NodeCache, NodeCacheEntry, NodeDependencyKey};
use super::{NameBuilderExt as _, StackEntry, VariantProcessor};

pub(super) struct TypeProcessor<'state, 'schema> {
    stack: Vec<StackEntry<'state, 'schema>>,
    pending_nodes: VecDeque<(TypeIdent, &'state NodeCacheEntry<'schema>, Node<'schema>)>,

    schemas: &'schema Schemas,

    types: &'state mut MetaTypes,
    dynamic_types: &'state HashSet<TypeIdent>,
    node_cache: &'state NodeCache<'schema>,
    ident_cache: &'state mut IdentCache,
}

impl<'state, 'schema> TypeProcessor<'state, 'schema> {
    pub(super) fn new(
        schemas: &'schema Schemas,
        types: &'state mut MetaTypes,
        dynamic_types: &'state HashSet<TypeIdent>,
        node_cache: &'state NodeCache<'schema>,
        ident_cache: &'state mut IdentCache,
    ) -> Self {
        Self {
            stack: Vec::new(),
            pending_nodes: VecDeque::new(),

            schemas,
            types,
            dynamic_types,
            node_cache,
            ident_cache,
        }
    }

    pub(super) fn process_ident(&mut self, ident: TypeIdent) -> Result<(), Error> {
        let Some(entry) = self.node_cache.get(&ident) else {
            return Ok(());
        };

        let ns = ident.ns;
        self.push_stack(StackEntry::NodeEntry { ns, entry });
        self.process_node(ident, entry.node)?;
        self.pop_stack();

        while let Some((ident, entry, node)) = self.pending_nodes.pop_front() {
            let ns = ident.ns;
            self.push_stack(StackEntry::NodeEntry { ns, entry });
            self.process_node(ident, node)?;
            self.pop_stack();
        }

        Ok(())
    }

    pub(super) fn process_node(
        &mut self,
        ident: TypeIdent,
        node: Node<'schema>,
    ) -> Result<(), Error> {
        match node {
            Node::Element(ty) => {
                self.create_type(ident, |processor| processor.apply_element(ty, true))?;
            }
            Node::Attribute(ty) => {
                self.create_type(ident, |processor| processor.apply_attribute(ty))?;
            }
            Node::SimpleType(ty) => {
                self.create_type(ident, |processor| processor.apply_simple_type(ty))?;
            }
            Node::ComplexType(ty) => {
                self.create_type(ident, |processor| processor.apply_complex_type(ty))?;
            }
            Node::Group(_) | Node::AttributeGroup(_) => (),
        }

        Ok(())
    }

    #[instrument(level = "trace", skip(self))]
    pub(super) fn get_substitution_group_element_mut(
        &mut self,
        ident: &TypeIdent,
    ) -> Result<&mut MetaType, Error> {
        self.get_type_mut(ident)
    }

    /// Get the effective whitespace handling of the already processed type
    /// with the passed `ident`.
    ///
    /// The built-in types of the XML schema namespace define the start of each
    /// derivation chain: `xs:string` and `xs:anySimpleType` preserve
    /// whitespace, `xs:normalizedString` replaces it and every other built-in
    /// type collapses it. Lists always collapse whitespace. Any other type
    /// carries its effective whitespace handling in
    /// [`MetaType::whitespace`].
    pub(super) fn get_whitespace(&self, ident: &TypeIdent) -> WhiteSpace {
        let mut ident = ident;
        let mut visit = Vec::new();

        loop {
            if visit.contains(&ident) {
                return WhiteSpace::Preserve;
            }
            visit.push(ident);

            let is_xs = self
                .types
                .modules
                .get(&ident.ns)
                .and_then(|module| module.namespace.as_ref())
                .is_some_and(|ns| *ns == Namespace::XS);
            if is_xs {
                return match ident.name.as_str() {
                    "string" | "anySimpleType" => WhiteSpace::Preserve,
                    "normalizedString" => WhiteSpace::Replace,
                    _ => WhiteSpace::Collapse,
                };
            }

            let Some(ty) = self.types.items.get(ident) else {
                return WhiteSpace::Preserve;
            };

            match &ty.variant {
                MetaTypeVariant::Reference(x) if !x.is_single() => return WhiteSpace::Collapse,
                MetaTypeVariant::Reference(x) => ident = &x.type_,
                _ => return ty.whitespace,
            }
        }
    }

    #[instrument(level = "trace", skip(self))]
    pub(super) fn get_simple_type_variant(
        &mut self,
        ident: &TypeIdent,
    ) -> Result<Option<Cow<'_, MetaTypeVariant>>, Error> {
        let ret = match self.get_variant(ident)? {
            ty if ty.is_mixed(self.types) && ty.is_emptiable(self.types) => {
                Some(Cow::Owned(MetaTypeVariant::BuildIn(BuildInMeta::String)))
            }
            MetaTypeVariant::BuildIn(_) | MetaTypeVariant::Custom(_) => Some(Cow::Owned(
                MetaTypeVariant::Reference(ReferenceMeta::new(ident.clone())),
            )),
            MetaTypeVariant::ComplexType(_)
            | MetaTypeVariant::All(_)
            | MetaTypeVariant::Choice(_)
            | MetaTypeVariant::Sequence(_)
            | MetaTypeVariant::Dynamic(_) => None,
            ty @ (MetaTypeVariant::Enumeration(_)
            | MetaTypeVariant::Union(_)
            | MetaTypeVariant::Reference(_)
            | MetaTypeVariant::SimpleType(_)) => Some(Cow::Borrowed(ty)),
        };

        Ok(ret)
    }

    #[instrument(level = "trace", skip(self))]
    pub(super) fn get_complex_type_variant(
        &mut self,
        ident: &TypeIdent,
    ) -> Result<Option<&MetaTypeVariant>, Error> {
        let mut ident = Cow::Borrowed(ident);

        loop {
            match self.types.get_variant(&ident) {
                None => return Err(Error::UnknownType(ident.into_owned())),
                Some(
                    MetaTypeVariant::Enumeration(_)
                    | MetaTypeVariant::BuildIn(_)
                    | MetaTypeVariant::Custom(_)
                    | MetaTypeVariant::Union(_)
                    | MetaTypeVariant::Reference(_)
                    | MetaTypeVariant::SimpleType(_),
                ) => return Ok(None),
                Some(
                    ty @ (MetaTypeVariant::ComplexType(_)
                    | MetaTypeVariant::All(_)
                    | MetaTypeVariant::Choice(_)
                    | MetaTypeVariant::Sequence(_)),
                ) => return Ok(Some(ty)),
                Some(MetaTypeVariant::Dynamic(dt)) => {
                    ident = Cow::Owned(dt.type_.clone().expect("Dynamic type to have base type"));
                }
            }
        }
    }

    pub(super) fn create_type<F>(&mut self, ident: TypeIdent, f: F) -> Result<(), Error>
    where
        F: FnOnce(&mut VariantProcessor<'_, 'state, 'schema>) -> Result<(), Error>,
    {
        if self.types.items.contains_key(&ident) || self.type_is_active(&ident) {
            return Ok(());
        }

        self.push_stack(StackEntry::Type {
            ident,
            group_cache: HashMap::new(),
        });

        let mut variant_processor = VariantProcessor::new(self);
        let ret = f(&mut variant_processor).and_then(|()| variant_processor.finish());

        let StackEntry::Type { ident, .. } = self.pop_stack() else {
            unreachable!("Unexpected stack entry");
        };

        let mut type_ = ret?;

        // Global element declarations are always in the target namespace of their schema,
        // independent of `elementFormDefault`.
        if self.is_global_element(&ident) {
            type_.form = Some(FormChoiceType::Qualified);
        }

        self.add_type(ident, type_, false)?;

        Ok(())
    }

    pub(super) fn get_type(&self, ident: &TypeIdent) -> Result<&MetaType, Error> {
        self.types
            .items
            .get(ident)
            .ok_or_else(|| Error::UnknownType(ident.clone()))
    }

    pub(super) fn get_type_mut(&mut self, ident: &TypeIdent) -> Result<&mut MetaType, Error> {
        self.types
            .items
            .get_mut(ident)
            .ok_or_else(|| Error::UnknownType(ident.clone()))
    }

    pub(super) fn get_variant(&self, ident: &TypeIdent) -> Result<&MetaTypeVariant, Error> {
        Ok(&self.get_type(ident)?.variant)
    }

    pub(super) fn add_type(
        &mut self,
        ident: TypeIdent,
        type_: MetaType,
        allow_overwrite: bool,
    ) -> Result<(), Error> {
        let entry = self.types.items.entry(ident);
        if !allow_overwrite && matches!(&entry, Entry::Occupied(_)) {
            return Err(Error::TypeAlreadyDefined(entry.key().clone()));
        }

        let ident = entry.key().clone();
        self.ident_cache.insert(ident);

        match entry {
            Entry::Vacant(e) => {
                e.insert(type_);
            }
            Entry::Occupied(mut e) => {
                e.insert(type_);
            }
        }

        Ok(())
    }

    pub(super) fn stack(&self) -> &[StackEntry<'state, 'schema>] {
        &self.stack
    }

    pub(super) fn push_stack(&mut self, entry: StackEntry<'state, 'schema>) {
        self.stack.push(entry);
    }

    pub(super) fn pop_stack(&mut self) -> StackEntry<'state, 'schema> {
        self.stack.pop().unwrap()
    }

    pub(super) fn type_is_active(&self, ident: &TypeIdent) -> bool {
        self.stack
            .iter()
            .any(|x| matches!(x, StackEntry::Type { ident: x, .. } if x == ident))
    }

    pub(super) fn is_mixed(&self) -> bool {
        self.stack
            .iter()
            .rev()
            .find_map(|x| {
                if let StackEntry::Mixed { mixed } = x {
                    Some(*mixed)
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    pub(super) fn is_dynamic(&self, ident: &TypeIdent) -> bool {
        self.dynamic_types.contains(ident)
    }

    pub(super) fn group_cache(&self) -> Option<&HashMap<TypeIdent, TypeIdent>> {
        self.stack.iter().rev().find_map(|x| {
            if let StackEntry::Type { group_cache, .. } = x {
                Some(group_cache)
            } else {
                None
            }
        })
    }

    pub(super) fn group_cache_mut(&mut self) -> Option<&mut HashMap<TypeIdent, TypeIdent>> {
        self.stack.iter_mut().rev().find_map(|x| {
            if let StackEntry::Type { group_cache, .. } = x {
                Some(group_cache)
            } else {
                None
            }
        })
    }

    pub(super) fn named_group(&self) -> Option<String> {
        if let StackEntry::GroupRef {
            ident,
            name: prefix,
        } = self.stack.last()?
        {
            let name = ident.name.as_str();
            if let Some(prefix) = prefix {
                Some(format!("{prefix}:{name}"))
            } else {
                Some(name.to_owned())
            }
        } else {
            None
        }
    }

    pub(super) fn current_ident(&self) -> &TypeIdent {
        self.stack
            .iter()
            .rev()
            .find_map(|entry| match entry {
                StackEntry::Type { ident, .. } => Some(ident),
                _ => None,
            })
            .expect("Unable to get current type")
    }

    pub(super) fn current_ns_id(&self) -> NamespaceId {
        self.current_ident().ns
    }

    /// Target namespace of the schema that contains the current node. Inside of
    /// a referenced group this is the schema of the group.
    pub(super) fn current_target_namespace(&self) -> Option<&'schema Namespace> {
        let ns = self.stack.iter().rev().find_map(|entry| match entry {
            StackEntry::NodeEntry { ns, .. } => Some(ns),
            _ => None,
        })?;

        self.schemas.get_namespace_info(ns)?.namespace.as_ref()
    }

    pub(super) fn current_schema_id(&self) -> SchemaId {
        self.current_ident().schema
    }

    pub(super) fn current_schema(&self) -> &Schema {
        let id = self.current_schema_id();
        let info = self
            .schemas
            .get_schema(&id)
            .expect("Unable to get current schema info");

        &info.schema
    }

    pub(super) fn get_node_entry(&self, ident: &TypeIdent) -> &'state NodeCacheEntry<'schema> {
        let Some(entry) = self.node_cache.get(ident) else {
            panic!("Unable to get node node entry for {ident}");
        };

        entry
    }

    pub(super) fn current_node_entry(&self) -> &'state NodeCacheEntry<'schema> {
        self.stack
            .iter()
            .rev()
            .find_map(|entry| match entry {
                StackEntry::NodeEntry { entry, .. } => Some(*entry),
                _ => None,
            })
            .expect("Unable to get current node entry")
    }

    pub(super) fn resolve_type_ident(
        &self,
        qname: &QName,
        ident_type: IdentType,
    ) -> Result<TypeIdent, Error> {
        let ns = self.current_ns_id();
        let (ns, name) = parse_qname(qname, ns, self.schemas)?;
        let key = NodeDependencyKey::Named(ns, ident_type, name);

        Ok(self.resolve_type_ident_with_key(&key))
    }

    pub(super) fn resolve_type_ident_with_key(&self, key: &NodeDependencyKey) -> TypeIdent {
        let entry = self.current_node_entry();

        match entry.dependencies.get(key) {
            Some(dep) => TypeIdent::clone(dep),
            None => {
                // All dependencies should have been processed by the node cache
                // and should be available in the current context
                panic!("Unable to resolve type ident for key: {key:?}");
            }
        }
    }

    pub(super) fn resolve_xs_type(&self, name: Name) -> Result<TypeIdent, Error> {
        let ns = self
            .schemas
            .resolve_namespace(&Some(Namespace::XS))
            .ok_or_else(|| Error::UnknownNamespace(Namespace::XS.clone()))?;

        let ident = TypeIdent {
            ns,
            schema: SchemaId::UNKNOWN,
            name,
            type_: IdentType::Type,
        };

        self.ident_cache.resolve(ident)
    }

    pub(super) fn name_builder(&self) -> Box<dyn NameBuilder> {
        self.types.name_builder()
    }

    pub(super) fn make_content_name(&mut self) -> Name {
        self.name_builder()
            .auto_extend(&self.stack)
            .content_type_name()
            .shared_name("Content")
            .finish()
    }

    /// Returns `true` if the passed `ident` is a global element or the inline
    /// type of a global element.
    fn is_global_element(&self, ident: &TypeIdent) -> bool {
        if !matches!(ident.type_, IdentType::Element | IdentType::ElementType) {
            return false;
        }

        let element = ident.clone().with_type(IdentType::Element);

        self.node_cache
            .get(&element)
            .is_some_and(|entry| entry.global)
    }
}
