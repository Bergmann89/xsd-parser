use crate::models::{
    meta::{
        EnumerationMeta, EnumerationMetaVariant, MetaTypeVariant, UnionMeta, UnionMetaType,
        WhiteSpace,
    },
    TypeIdent,
};
use crate::traits::VecHelper;

use super::{Error, Optimizer};

impl Optimizer {
    /// This will flatten the union identified by `ident` to one single union.
    ///
    /// This will merge the nested union and enum types of the union identified
    /// by `ident` to one single enum type.
    ///
    /// # Errors
    ///
    /// Returns an error if the passed `ident` could not be found,
    /// or is not an union.
    ///
    /// # Examples
    ///
    /// Consider the following XML schema.
    /// ```xml
    #[doc = include_str!("../../../tests/optimizer/union_flatten.xsd")]
    /// ```
    ///
    /// Without this optimization this will result in the following code:
    /// ```rust
    #[doc = include_str!("../../../tests/optimizer/expected0/merge_enum_unions.rs")]
    /// ```
    ///
    /// With this optimization the following code is generated:
    /// ```rust
    #[doc = include_str!("../../../tests/optimizer/expected1/merge_enum_unions.rs")]
    /// ```
    pub fn merge_enum_union(mut self, ident: TypeIdent) -> Result<Self, Error> {
        tracing::debug!("merge_enum_union(ident={ident:?})");

        let Some(variant) = self.types.get_variant(&ident) else {
            return Err(Error::UnknownType(ident));
        };

        let MetaTypeVariant::Union(_) = variant else {
            return Err(Error::ExpectedUnion(ident));
        };

        let mut next = None;
        let mut whitespace = None;

        self.merge_enum_union_impl(&ident, None, &mut next, &mut whitespace);

        if let Some(next) = next {
            let ty = self.types.items.get_mut(&ident).unwrap();
            ty.variant = next;

            if let Some(whitespace) = whitespace {
                ty.whitespace = whitespace;
            }
        }

        Ok(self)
    }

    /// This will flatten all enumeration and union types.
    ///
    /// For details see [`merge_enum_union`](Self::merge_enum_union).
    pub fn merge_enum_unions(self) -> Self {
        self.merge_enum_unions_impl(false)
    }

    /// Like [`merge_enum_unions`](Self::merge_enum_unions), but only merge
    /// unions whose members are all enumerations.
    ///
    /// Merging a union with a non-enumeration member (for example
    /// `xs:string`) creates a typed fallback variant in the merged enum.
    /// Serde cannot derive such a variant (`#[serde(other)]` requires a
    /// unit variant), so code generated with serde support would not
    /// compile. Leaving those unions unmerged keeps the generated code
    /// compilable.
    pub fn merge_pure_enum_unions(self) -> Self {
        self.merge_enum_unions_impl(true)
    }

    fn merge_enum_unions_impl(mut self, pure_only: bool) -> Self {
        tracing::debug!("merge_enum_unions(pure_only={pure_only})");

        let idents = self
            .types
            .items
            .iter()
            .filter_map(|(ident, type_)| {
                if matches!(&type_.variant, MetaTypeVariant::Union(_)) {
                    Some(ident)
                } else {
                    None
                }
            })
            .cloned()
            .collect::<Vec<_>>();

        for ident in idents {
            if pure_only && !self.is_pure_enum_union(&ident, &mut Vec::new()) {
                continue;
            }

            self = self.merge_enum_union(ident).unwrap();
        }

        self
    }

    /// Whether merging the union identified by `ident` would only produce
    /// unit variants, i.e. every member is (possibly through nested unions
    /// or simple references) an enumeration.
    fn is_pure_enum_union(&self, ident: &TypeIdent, visited: &mut Vec<TypeIdent>) -> bool {
        if visited.contains(ident) {
            return true;
        }
        visited.push(ident.clone());

        let Some(type_) = self.types.items.get(ident) else {
            return false;
        };

        match &type_.variant {
            MetaTypeVariant::Union(x) => x
                .types
                .iter()
                .all(|t| self.is_pure_enum_union(&t.type_, visited)),
            MetaTypeVariant::Enumeration(x) => x.variants.0.iter().all(|v| v.type_.is_none()),
            MetaTypeVariant::Reference(x) if x.is_simple() => {
                self.is_pure_enum_union(&x.type_, visited)
            }
            _ => false,
        }
    }

    fn merge_enum_union_impl(
        &self,
        ident: &TypeIdent,
        display_name: Option<&str>,
        next: &mut Option<MetaTypeVariant>,
        whitespace: &mut Option<WhiteSpace>,
    ) {
        let Some(type_) = self.types.items.get(ident) else {
            return;
        };

        match &type_.variant {
            MetaTypeVariant::Union(x) => {
                for t in &*x.types {
                    self.merge_enum_union_impl(
                        &t.type_,
                        t.display_name.as_deref(),
                        next,
                        whitespace,
                    );
                }
            }
            MetaTypeVariant::Enumeration(x) => {
                // The merged enum can only normalize the values of its
                // variants if all merged enums agree on how to do it.
                *whitespace = match *whitespace {
                    Some(ws) if ws != type_.whitespace => Some(WhiteSpace::Preserve),
                    _ => Some(type_.whitespace),
                };

                *next = match next.take() {
                    None => Some(MetaTypeVariant::Enumeration(EnumerationMeta::default())),
                    Some(MetaTypeVariant::Enumeration(ei)) => {
                        Some(MetaTypeVariant::Enumeration(ei))
                    }
                    Some(MetaTypeVariant::Union(ui)) => {
                        let mut ei = EnumerationMeta::default();

                        for t in ui.types.0 {
                            let var =
                                ei.variants
                                    .find_or_insert(t.type_.to_property_ident(), |ident| {
                                        EnumerationMetaVariant::new(ident)
                                            .with_type(Some(t.type_.clone()))
                                    });
                            var.display_name = t.display_name;
                        }

                        Some(MetaTypeVariant::Enumeration(ei))
                    }
                    _ => crate::unreachable!(),
                };

                let Some(MetaTypeVariant::Enumeration(ei)) = next else {
                    crate::unreachable!();
                };

                for var in &*x.variants {
                    let new_var = ei.variants.find_or_insert(var.ident.clone(), |ident| {
                        EnumerationMetaVariant::new(ident).with_type(var.type_.clone())
                    });
                    new_var.display_name.clone_from(&var.display_name);
                }
            }
            MetaTypeVariant::Reference(x) if x.is_simple() => {
                self.merge_enum_union_impl(&x.type_, display_name, next, whitespace);
            }
            _ => {
                if next.is_none() {
                    *next = Some(MetaTypeVariant::Union(UnionMeta::default()));
                }

                match next {
                    Some(MetaTypeVariant::Union(ui)) => {
                        let mut ti = UnionMetaType::new(ident.clone());
                        ti.display_name = display_name.map(ToOwned::to_owned);

                        ui.types.push(ti);
                    }
                    Some(MetaTypeVariant::Enumeration(ei)) => {
                        let var = ei.variants.find_or_insert(ident.to_property_ident(), |x| {
                            EnumerationMetaVariant::new(x).with_type(Some(ident.clone()))
                        });
                        var.display_name = display_name.map(ToOwned::to_owned);
                    }
                    _ => crate::unreachable!(),
                }
            }
        }
    }
}
