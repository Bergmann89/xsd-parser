use crate::models::meta::{DynamicMeta, GroupMeta, MetaTypeVariant};
use crate::models::schema::{NamespaceId, NamespaceInfo, Schemas};
use crate::traits::Naming;

use super::State;

impl State<'_> {
    /// Resolves naming conflicts for elements within type definitions.
    ///
    /// This method iterates through all types in the state and applies naming conflict resolution
    /// to container types (All, Choice, Sequence) and Dynamic types. This is necessary because
    /// elements with identical names but different namespaces can cause ambiguity during schema
    /// parsing and code generation.
    ///
    /// To resolve conflicts, the prefix of the namespace is added to the element name if known,
    /// or an index is appended to the name if multiple elements share the same name within the
    /// same namespace. An index that would result in an already used name is skipped.
    pub(super) fn fix_element_naming_conflicts(&mut self) {
        let naming = &*self.types.naming;

        for type_ in self.types.items.values_mut() {
            match &mut type_.variant {
                MetaTypeVariant::All(x)
                | MetaTypeVariant::Choice(x)
                | MetaTypeVariant::Sequence(x) => {
                    fix_naming_conflicts(naming, self.schemas, x);
                }
                MetaTypeVariant::Dynamic(x) => fix_naming_conflicts(naming, self.schemas, x),
                _ => {}
            }
        }
    }
}

fn fix_naming_conflicts<X>(naming: &dyn Naming, schemas: &Schemas, meta: &mut X)
where
    X: IdentSlice,
{
    let len = meta.len();
    for i in 0..len {
        // Repeated elements are renamed together with the first one.
        if is_repeated(meta, i) {
            continue;
        }

        let mut index = 2;
        let mut ns_renamed = false;

        for j in i + 1..len {
            let ident_i = &meta.get_ident(i);
            let ident_j = &meta.get_ident(j);
            if ident_i.1 == ident_j.1 {
                if ident_i.0 == ident_j.0 {
                    let display_name = make_index_display_name(naming, meta, ident_j.1, &mut index);
                    meta.set_display_name(j, Some(display_name));
                } else {
                    ns_renamed = true;

                    if !is_repeated(meta, j) {
                        let display_name = make_ns_display_name(ident_j.0, ident_j.1, schemas);
                        meta.set_display_name(j, display_name);
                    }
                }
            }
        }

        if ns_renamed {
            let ident = meta.get_ident(i);
            let display_name = make_ns_display_name(ident.0, ident.1, schemas);
            meta.set_display_name(i, display_name);
        }
    }
}

/// Returns `true` if an element before `index` has the same identifier.
fn is_repeated<X>(meta: &X, index: usize) -> bool
where
    X: IdentSlice,
{
    (0..index).any(|i| meta.get_ident(i) == meta.get_ident(index))
}

fn make_ns_display_name(ns: NamespaceId, name: &str, schemas: &Schemas) -> Option<String> {
    let prefix = schemas
        .get_namespace_info(&ns)
        .and_then(NamespaceInfo::name);

    prefix.map(|prefix| format!("{prefix}_{name}"))
}

fn make_index_display_name<X>(
    naming: &dyn Naming,
    meta: &X,
    name: &str,
    index: &mut usize,
) -> String
where
    X: IdentSlice,
{
    loop {
        let display_name = format!("{name}_{index}");
        *index += 1;

        if !is_name_used(naming, meta, &display_name) {
            return display_name;
        }
    }
}

/// Returns `true` if any element has the same name as `name` in the generated
/// code. Different names may be equal after they were formatted, e.g. `a2` and `a_2`.
fn is_name_used<X>(naming: &dyn Naming, meta: &X, name: &str) -> bool
where
    X: IdentSlice,
{
    let field = naming.format_element_field_name(name);
    let variant = naming.format_variant_name(name);

    (0..meta.len()).any(|i| {
        let used = meta.get_name(i);

        naming.format_element_field_name(used) == field
            || naming.format_variant_name(used) == variant
    })
}

trait IdentSlice {
    fn len(&self) -> usize;
    fn get_ident(&self, index: usize) -> (NamespaceId, &str);
    fn get_name(&self, index: usize) -> &str;
    fn set_display_name(&mut self, index: usize, display_name: Option<String>);
}

impl IdentSlice for GroupMeta {
    fn len(&self) -> usize {
        self.elements.len()
    }

    fn get_ident(&self, index: usize) -> (NamespaceId, &str) {
        let el = &self.elements[index];
        (el.ident.ns, el.ident.name.as_str())
    }

    fn get_name(&self, index: usize) -> &str {
        let el = &self.elements[index];
        el.display_name.as_deref().unwrap_or(el.ident.name.as_str())
    }

    fn set_display_name(&mut self, index: usize, display_name: Option<String>) {
        self.elements[index].display_name = display_name;
    }
}

impl IdentSlice for DynamicMeta {
    fn len(&self) -> usize {
        self.derived_types.len()
    }

    fn get_ident(&self, index: usize) -> (NamespaceId, &str) {
        let type_ = self.derived_types.as_slice().get_index(index).unwrap().0;
        (type_.ns, type_.name.as_str())
    }

    fn get_name(&self, index: usize) -> &str {
        let display_name = self.derived_types[index].display_name.as_deref();
        display_name.unwrap_or(self.get_ident(index).1)
    }

    fn set_display_name(&mut self, index: usize, display_name: Option<String>) {
        self.derived_types[index].display_name = display_name;
    }
}

#[cfg(test)]
mod tests {
    use crate::models::meta::{ElementMeta, ElementMode, ElementsMeta, GroupMeta, MetaTypes};
    use crate::models::schema::{xs::FormChoiceType, NamespaceId, Schemas};
    use crate::models::{ElementIdent, Name, TypeIdent};

    use super::fix_naming_conflicts;

    #[test]
    fn repeated_names_get_unused_numbers() {
        let mut group = make_group(&[(1, "a"), (1, "a"), (1, "a"), (1, "a_2")]);

        fix_naming_conflicts(
            &*MetaTypes::default().naming,
            &Schemas::default(),
            &mut group,
        );

        assert_eq!(
            display_names(&group),
            [None, Some("a_3"), Some("a_4"), None]
        );
    }

    #[test]
    fn repeated_names_are_unique_after_formatting() {
        let mut group = make_group(&[(1, "a"), (1, "a"), (1, "a2"), (1, "A_3")]);

        fix_naming_conflicts(
            &*MetaTypes::default().naming,
            &Schemas::default(),
            &mut group,
        );

        // `a_2` and `a2` are both formatted as variant `A2`, `a_3` and `A_3` as field `a_3`.
        assert_eq!(display_names(&group), [None, Some("a_4"), None, None]);
    }

    #[test]
    fn repeated_names_of_different_namespaces_keep_their_numbers() {
        let mut group = make_group(&[(1, "a"), (2, "a"), (1, "a"), (2, "a")]);

        fix_naming_conflicts(
            &*MetaTypes::default().naming,
            &Schemas::default(),
            &mut group,
        );

        // The namespaces have no prefix, so only the repeated names change.
        assert_eq!(
            display_names(&group),
            [None, None, Some("a_2"), Some("a_3")]
        );
    }

    fn make_group(idents: &[(usize, &'static str)]) -> GroupMeta {
        let elements = idents
            .iter()
            .map(|(ns, name)| {
                ElementMeta::new(
                    ElementIdent::new(Name::new_named(*name)).with_ns(NamespaceId(*ns)),
                    TypeIdent::type_("type"),
                    ElementMode::Element,
                    FormChoiceType::Unqualified,
                )
            })
            .collect();

        GroupMeta {
            elements: ElementsMeta(elements),
            ..GroupMeta::default()
        }
    }

    fn display_names(group: &GroupMeta) -> Vec<Option<&str>> {
        group
            .elements
            .iter()
            .map(|element| element.display_name.as_deref())
            .collect()
    }
}
