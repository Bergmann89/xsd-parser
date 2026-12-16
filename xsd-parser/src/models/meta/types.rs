use std::collections::BTreeMap;

use inflector::Inflector;
use quote::format_ident;
use xsd_parser_runtime::misc::Namespace;

use crate::models::{
    code::IdentPath,
    data::PathData,
    schema::{xs::FormChoiceType, NamespaceId, SchemaId},
    Name, Naming, TypeIdent,
};
use crate::traits::{NameBuilder as NameBuilderTrait, Naming as NamingTrait};

use super::{MetaType, MetaTypeVariant};

#[cfg(feature = "validator")]
use crate::models::schema::SchematronId;

#[cfg(feature = "validator")]
use super::SchematronMeta;

/// Intermediate representation of all resolved type and module metadata.
///
/// This structure is created by the [`Interpreter`](crate::Interpreter)
/// from the parsed [`Schemas`](crate::Schemas). It contains the full set of
/// interpreted types, along with module-to-namespace mappings.
///
/// This type acts as the canonical source of truth for all derived type definitions,
/// which can be passed to the [`Optimizer`](crate::Optimizer) for post-processing,
/// or used directly by the code [`Generator`](crate::Generator).
#[derive(Debug)]
pub struct MetaTypes {
    /// Map of the different types.
    pub items: BTreeMap<TypeIdent, MetaType>,

    /// Map of the different namespaces.
    pub modules: BTreeMap<NamespaceId, ModuleMeta>,

    /// Map of the different schemas.
    pub schemas: BTreeMap<SchemaId, SchemaMeta>,

    /// Map of the resolved Schematron schemas, one per loaded file with a `schema` root.
    #[cfg(feature = "validator")]
    pub schematrons: BTreeMap<SchematronId, SchematronMeta>,

    /// Trait to control how name generation is done in `xsd_parser`.
    pub naming: Box<dyn NamingTrait>,
}

/// Represents a module used by type information in the [`MetaTypes`] structure.
#[derive(Debug)]
pub struct ModuleMeta {
    /// Name of the module.
    pub name: Option<Name>,

    /// Prefix of the modules namespace.
    pub prefix: Option<Name>,

    /// Namespace of the module.
    pub namespace: Option<Namespace>,

    /// Id of the namespace the module was created from.
    pub namespace_id: NamespaceId,

    /// Number of schemas assigned to this module/namespace.
    pub schema_count: usize,
}

/// Represents a schema used by type information in the [`MetaTypes`] structure.
#[derive(Debug)]
pub struct SchemaMeta {
    /// Name of the schema.
    pub name: Option<Name>,

    /// Id of the namespace this schema belongs to.
    pub namespace: NamespaceId,
}

impl MetaTypes {
    /// Create a new boxed [`NameBuilder`](NameBuilderTrait), that can be used to build type names.
    #[must_use]
    pub fn name_builder(&self) -> Box<dyn NameBuilderTrait> {
        self.naming.builder()
    }

    /// Get the form of the passed `ident` falling back to [`FormChoiceType::Unqualified`]
    /// if the type could not be found or the form was not set for the type.
    #[must_use]
    pub fn get_form(&self, ident: &TypeIdent) -> FormChoiceType {
        self.items
            .get(ident)
            .and_then(|x| x.form)
            .unwrap_or(FormChoiceType::Unqualified)
    }

    /// Get the identifier and the type of the passed `ident` with all single
    /// type references resolved.
    ///
    /// Tries to find the type specified by the passed `ident` and resolve simple
    /// type definitions to the very base type. If the type could not be found `None`
    /// is returned.
    #[must_use]
    pub fn get_resolved<'a>(
        &'a self,
        ident: &'a TypeIdent,
    ) -> Option<(&'a TypeIdent, &'a MetaType)> {
        let mut visit = Vec::new();

        get_resolved_impl(self, ident, &mut visit)
    }

    /// Get the type of the passed `ident` with all single type references resolved.
    ///
    /// Like [`get_resolved`](Self::get_resolved), but instead of returning the identifier and
    /// the type it will return only the resolved type.
    #[must_use]
    pub fn get_resolved_type<'a>(&'a self, ident: &'a TypeIdent) -> Option<&'a MetaType> {
        self.get_resolved(ident).map(|(_ident, ty)| ty)
    }

    /// Get the type ident of the passed `ident` with all single type references resolved.
    ///
    /// Like [`get_resolved`](Self::get_resolved), but instead of returning the identifier and
    /// the type it will return only the identifier of the resolved type.
    #[must_use]
    pub fn get_resolved_ident<'a>(&'a self, ident: &'a TypeIdent) -> Option<&'a TypeIdent> {
        self.get_resolved(ident).map(|(ident, _ty)| ident)
    }

    /// Return the [`MetaTypeVariant`] of corresponding type for the passed identifier.
    ///
    /// This is a shorthand for `self.get(ident).map(|ty| &type.variant)`.
    #[inline]
    #[must_use]
    pub fn get_variant(&self, ident: &TypeIdent) -> Option<&MetaTypeVariant> {
        self.items.get(ident).map(|ty| &ty.variant)
    }

    /// Return the [`MetaTypeVariant`] of corresponding type for the passed identifier.
    ///
    /// This is a shorthand for `self.get_mut(ident).map(|ty| &type.variant)`.
    #[inline]
    #[must_use]
    pub fn get_variant_mut(&mut self, ident: &TypeIdent) -> Option<&mut MetaTypeVariant> {
        self.items.get_mut(ident).map(|ty| &mut ty.variant)
    }

    /// Returns `true` if the passed type is a dynamic type, or a plain
    /// (single) reference to one.
    pub(crate) fn is_dynamic(&self, ident: &TypeIdent) -> bool {
        let mut visited = Vec::new();
        let mut ident = ident;

        while !visited.contains(&ident) {
            visited.push(ident);

            let Some(ty) = self.items.get(ident) else {
                return false;
            };

            match &ty.variant {
                MetaTypeVariant::Dynamic(_) => return true,
                MetaTypeVariant::ComplexType(ci) => return ci.is_dynamic,
                MetaTypeVariant::Reference(x) if x.is_single() => ident = &x.type_,
                _ => return false,
            }
        }

        false
    }
}

impl Default for MetaTypes {
    fn default() -> Self {
        Self {
            items: Default::default(),
            modules: Default::default(),
            schemas: Default::default(),
            #[cfg(feature = "validator")]
            schematrons: Default::default(),
            naming: Box::new(Naming::default()),
        }
    }
}

impl ModuleMeta {
    /// Get the name or the prefix of the module.
    #[must_use]
    pub fn name(&self) -> Option<&Name> {
        self.name.as_ref().or(self.prefix.as_ref())
    }

    /// Get the prefix or the name of the module.
    #[must_use]
    pub fn prefix(&self) -> Option<&Name> {
        self.prefix.as_ref().or(self.name.as_ref())
    }

    /// Create a path to the contstant that represents the namespace of this module.
    #[must_use]
    pub fn make_ns_const(&self) -> Option<PathData> {
        self.namespace.as_ref()?;
        let name = self.name().map_or_else(
            || format!("UNNAMED_{}", self.namespace_id.0),
            |name| name.as_str().to_screaming_snake_case(),
        );
        let ident = format_ident!("NS_{name}");
        let path = IdentPath::from_parts([], ident);

        Some(PathData::from_path(path))
    }

    /// Create a path to the contstant that represents the prefix of this module.
    #[must_use]
    pub fn make_prefix_const(&self) -> Option<PathData> {
        self.namespace.as_ref()?;
        let name = self.name()?;
        let name = name.as_str().to_screaming_snake_case();
        let ident = format_ident!("PREFIX_{name}");
        let path = IdentPath::from_parts([], ident);

        Some(PathData::from_path(path))
    }
}

fn get_resolved_impl<'a>(
    types: &'a MetaTypes,
    ident: &'a TypeIdent,
    visited: &mut Vec<&'a TypeIdent>,
) -> Option<(&'a TypeIdent, &'a MetaType)> {
    if visited.contains(&ident) {
        let chain = visited
            .iter()
            .map(ToString::to_string)
            .chain(Some(ident.to_string()))
            .collect::<Vec<_>>()
            .join(" >> ");

        tracing::debug!("Detected type reference loop: {chain}");

        return None;
    }

    let ty = types.items.get(ident)?;

    match &ty.variant {
        MetaTypeVariant::Reference(x) if x.is_simple() => {
            visited.push(ident);

            let ret = match get_resolved_impl(types, &x.type_, visited) {
                None => Some((ident, ty)),
                Some((ident, ty)) => Some((ident, ty)),
            };

            visited.pop();

            ret
        }
        _ => Some((ident, ty)),
    }
}
