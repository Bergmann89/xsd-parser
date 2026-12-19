use std::collections::HashSet;
use std::mem::take;

use smallvec::{smallvec, SmallVec};

use crate::{
    models::{
        meta::{ElementMeta, MetaTypeVariant},
        schema::MaxOccurs,
        ElementIdent, TypeIdent,
    },
    Name,
};

use super::{Error, Optimizer};

impl Optimizer {
    /// This will simplify the mixed content of type identified by `ident` if it
    /// matches the requirements.
    ///
    /// Basically this applies two different operations:
    /// - Mixed complex choice types with a unbound content, will get a suitable
    ///   `Text` variant in the content type, to store the mixed text.
    /// - Mixed complex sequences, where all elements have a max count of 1 will
    ///   get a suitable text field between each normal element to store the
    ///   mixed text.
    ///
    /// Both operations make the text content explicit, so the mixed flag is cleared
    /// on the complex type and on its content group afterwards.
    ///
    /// # Errors
    ///
    /// Returns an error if the type identified by `ident` could not be found,
    /// or does not match the expectations.
    ///
    /// # Examples
    ///
    /// Consider the following XML schema.
    /// ```xml
    #[doc = include_str!("../../../tests/optimizer/simplify_mixed_types.xsd")]
    /// ```
    ///
    /// Without this optimization this will result in the following code:
    /// ```rust
    #[doc = include_str!("../../../tests/optimizer/expected0/simplify_mixed_types.rs")]
    /// ```
    ///
    /// With this optimization the following code is generated:
    /// ```rust
    #[doc = include_str!("../../../tests/optimizer/expected1/simplify_mixed_types.rs")]
    /// ```
    pub fn simplify_mixed_type(mut self, ident: TypeIdent) -> Result<Self, Error> {
        tracing::debug!("simplify_mixed_type(ident={ident:?})");

        let Some(ty) = self.types.items.get(&ident) else {
            return Err(Error::UnknownType(ident));
        };

        let MetaTypeVariant::ComplexType(ci) = &ty.variant else {
            return Err(Error::ExpectedComplexType(ident));
        };

        let max_occurs = ci.max_occurs;
        let Some(content_ident) = ci.content.clone() else {
            return Err(Error::MissingContentType(ident));
        };

        let Some(content) = self.types.items.get_mut(&content_ident) else {
            return Err(Error::MissingContentType(ident));
        };

        match &mut content.variant {
            MetaTypeVariant::Choice(gi) => {
                if max_occurs != MaxOccurs::Unbounded {
                    return Err(Error::ExpectedUnboundContent(ident));
                }

                let need_text_element = !gi.elements.iter().any(ElementMeta::is_text);
                if need_text_element {
                    gi.elements
                        .push(ElementMeta::text(ElementIdent::named("text")));
                }

                gi.is_mixed = false;
            }
            MetaTypeVariant::Sequence(gi) => {
                let mut text_before = ElementMeta::text(ElementIdent::named("text_before"));
                text_before.min_occurs = 0;

                let mut used_names = HashSet::new();
                let pairs = take(&mut gi.elements.0).into_iter().map(
                    |e| -> SmallVec<[Result<ElementMeta, Error>; 2]> {
                        if e.min_occurs > 1 || e.max_occurs != MaxOccurs::Bounded(1) {
                            return smallvec![Err(Error::UnexpectedElementInContent(
                                ident.clone()
                            ))];
                        }

                        // Elements with equal names only differ in their display name.
                        let mut name = e.ident.name.as_str();
                        if !used_names.insert(name.to_owned()) {
                            name = e.display_name.as_deref().unwrap_or(name);
                        }

                        let name = Name::new_named(format!("text_after_{name}"));
                        let ident = ElementIdent::new(name);

                        let mut text_after = ElementMeta::text(ident);
                        text_after.min_occurs = 0;

                        smallvec![Ok(e), Ok(text_after)]
                    },
                );

                gi.elements.0 = Some(Ok(text_before))
                    .into_iter()
                    .chain(pairs.flatten())
                    .collect::<Result<Vec<_>, _>>()?;

                gi.is_mixed = false;
            }
            _ => return Err(Error::UnexpectedContentType(ident)),
        }

        if let MetaTypeVariant::ComplexType(ci) =
            &mut self.types.items.get_mut(&ident).unwrap().variant
        {
            ci.is_mixed = false;
        }

        Ok(self)
    }

    /// This will simplify all suitable mixed types.
    ///
    /// For details see [`simplify_mixed_type`](Self::simplify_mixed_type).
    pub fn simplify_mixed_types(mut self) -> Self {
        tracing::debug!("simplify_mixed_types");

        let idents = self
            .types
            .items
            .iter()
            .filter_map(|(ident, type_)| {
                if let MetaTypeVariant::ComplexType(ci) = &type_.variant {
                    if ci.is_mixed {
                        match ci.content_meta(&self.types).map(|x| &x.variant) {
                            Some(MetaTypeVariant::Sequence(x))
                                if x.elements.iter().all(|e| {
                                    e.min_occurs <= 1 && e.max_occurs == MaxOccurs::Bounded(1)
                                }) =>
                            {
                                return Some(ident)
                            }
                            Some(MetaTypeVariant::Choice(_))
                                if ci.max_occurs == MaxOccurs::Unbounded =>
                            {
                                return Some(ident)
                            }
                            _ => (),
                        }
                    }
                }

                None
            })
            .cloned()
            .collect::<HashSet<_>>();

        for ident in idents {
            self = self.simplify_mixed_type(ident).unwrap();
        }

        self
    }
}

#[cfg(test)]
mod tests {
    use crate::models::{
        meta::{
            ComplexMeta, ElementMeta, ElementMode, ElementsMeta, GroupMeta, MetaType,
            MetaTypeVariant, MetaTypes,
        },
        schema::{xs::FormChoiceType, MaxOccurs},
        ElementIdent, TypeIdent,
    };
    use crate::Optimizer;

    #[test]
    fn repeated_elements_get_unique_text_names() {
        let first = make_element("a");
        let mut second = make_element("a");
        second.display_name = Some("a_2".into());

        let mut types = MetaTypes::default();
        types.items.insert(
            TypeIdent::type_("main"),
            MetaType::new(MetaTypeVariant::ComplexType(ComplexMeta {
                content: Some(TypeIdent::type_("content")),
                min_occurs: 1,
                max_occurs: MaxOccurs::Bounded(1),
                is_mixed: true,
                ..ComplexMeta::default()
            })),
        );
        types.items.insert(
            TypeIdent::type_("content"),
            MetaType::new(MetaTypeVariant::Sequence(GroupMeta {
                is_mixed: true,
                elements: ElementsMeta(vec![first, second]),
                group: None,
            })),
        );

        let types = Optimizer::new(types).simplify_mixed_types().finish();

        let content = types.get_variant(&TypeIdent::type_("content")).unwrap();
        let MetaTypeVariant::Sequence(content) = content else {
            panic!("Wrong type");
        };
        let names = content
            .elements
            .iter()
            .map(|e| e.ident.name.as_str())
            .collect::<Vec<_>>();

        assert_eq!(
            names,
            ["text_before", "a", "text_after_a", "a", "text_after_a_2"]
        );
    }

    fn make_element(name: &'static str) -> ElementMeta {
        ElementMeta::new(
            ElementIdent::named(name),
            TypeIdent::element(name),
            ElementMode::Element,
            FormChoiceType::Unqualified,
        )
    }
}
