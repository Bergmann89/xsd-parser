use std::borrow::Cow;
use std::mem::take;

use crate::models::{
    meta::{
        ElementMeta, ElementMetaVariant, ElementMode, ElementsMeta, GroupMeta, MetaType,
        MetaTypeVariant, MetaTypes,
    },
    schema::{MaxOccurs, MinOccurs},
    TypeIdent,
};
use crate::traits::Naming;

use super::{Error, Optimizer};

impl Optimizer {
    /// This will flatten the nested groups (`xs::all`, `xs::choice` or `xs::sequence`)
    /// of the complex type identified by `ident` to one type instead of rendering
    /// nested structures.
    ///
    /// # Errors
    ///
    /// Returns an error if the passed `ident` could not be found, the referenced
    /// type is not complex type or the complex type has no content.
    ///
    /// # Examples
    ///
    /// Consider the following XML schema.
    /// ```xml
    #[doc = include_str!("../../../tests/optimizer/complex_flatten.xsd")]
    /// ```
    ///
    /// Without this optimization this will result in the following code:
    /// ```rust
    #[doc = include_str!("../../../tests/optimizer/expected0/flatten_complex_types.rs")]
    /// ```
    ///
    /// With this optimization the following code is generated:
    /// ```rust
    #[doc = include_str!("../../../tests/optimizer/expected1/flatten_complex_types.rs")]
    /// ```
    pub fn flatten_complex_type(mut self, ident: TypeIdent) -> Result<Self, Error> {
        tracing::debug!("flatten_complex_type(ident={ident:?})");

        self.flatten_complex_type_impl(ident)?;

        Ok(self)
    }

    /// This will flatten all complex types.
    ///
    /// For details see [`flatten_complex_type`](Self::flatten_complex_type).
    pub fn flatten_complex_types(mut self) -> Self {
        tracing::debug!("flatten_complex_types");

        let idents = self
            .types
            .items
            .iter()
            .filter_map(|(ident, type_)| {
                if matches!(&type_.variant, MetaTypeVariant::ComplexType(ci) if ci.has_complex_content(&self.types)) {
                    Some(ident)
                } else {
                    None
                }
            })
            .cloned()
            .collect::<Vec<_>>();

        for ident in idents {
            let _ = self.flatten_complex_type_impl(ident);
        }

        self
    }

    fn flatten_complex_type_impl(&mut self, ident: TypeIdent) -> Result<(), Error> {
        tracing::debug!("flatten_complex_type_impl(ident={ident:?})");

        let Some(ty) = self.types.items.get(&ident) else {
            return Err(Error::UnknownType(ident));
        };

        let MetaTypeVariant::ComplexType(ci) = &ty.variant else {
            return Err(Error::ExpectedComplexType(ident));
        };

        let Some(content_ident) = ci.content.clone() else {
            return Err(Error::MissingContentType(ident));
        };

        let group = content_group(&self.types, &content_ident);

        if let Some((occurs, mut variant)) = Flatten::new(&self.types, usize::MAX, true)
            .exec(&content_ident, 0)?
            .into_variant()
        {
            if let MetaTypeVariant::All(gi)
            | MetaTypeVariant::Choice(gi)
            | MetaTypeVariant::Sequence(gi) = &mut variant
            {
                gi.group = group;
                make_names_unique(&*self.types.naming, &mut gi.elements);
            }

            let type_ = MetaType::new(variant);

            self.types.items.insert(content_ident, type_);

            if let Some(MetaTypeVariant::ComplexType(ci)) = self.types.get_variant_mut(&ident) {
                ci.min_occurs *= occurs.min;
                ci.max_occurs *= occurs.max;
            }
        }

        Ok(())
    }
}

/// Returns the `xs:group` the content type `ident` was created from: either the
/// content is a copy of the group itself, or it only contains a reference to
/// such a copy.
fn content_group(types: &MetaTypes, ident: &TypeIdent) -> Option<TypeIdent> {
    let (MetaTypeVariant::All(gi) | MetaTypeVariant::Choice(gi) | MetaTypeVariant::Sequence(gi)) =
        types.get_variant(ident)?
    else {
        return None;
    };

    if gi.group.is_some() {
        return gi.group.clone();
    }

    let [element] = &gi.elements[..] else {
        return None;
    };

    match &element.variant {
        ElementMetaVariant::Type {
            type_,
            mode: ElementMode::Group,
        } => content_group(types, type_),
        _ => None,
    }
}

#[derive(Debug)]
struct Flatten<'types> {
    types: &'types MetaTypes,
    max_depth: usize,
    flatten_named_groups: bool,
}

#[derive(Debug)]
struct Builder<'types> {
    mode_old: Mode,
    mode_new: Mode,
    meta_old: &'types GroupMeta,
    meta_new: Option<GroupMeta>,
}

#[derive(Debug, Clone, Copy)]
struct Occurs {
    min: MinOccurs,
    max: MaxOccurs,
}

#[derive(Debug, Clone, Copy)]
enum Mode {
    All,
    Choice,
    Sequence,
    Mixed(Occurs),
}

impl<'types> Flatten<'types> {
    fn new(types: &'types MetaTypes, max_depth: usize, flatten_named_groups: bool) -> Self {
        Self {
            types,
            max_depth,
            flatten_named_groups,
        }
    }

    fn exec(&self, ident: &TypeIdent, depth: usize) -> Result<Builder<'types>, Error> {
        let Some(ty) = self.types.items.get(ident) else {
            return Err(Error::UnknownType(ident.clone()));
        };

        let (mode, gi) = match &ty.variant {
            MetaTypeVariant::All(gi) => (Mode::All, gi),
            MetaTypeVariant::Choice(gi) => (Mode::Choice, gi),
            MetaTypeVariant::Sequence(gi) => (Mode::Sequence, gi),
            _ => return Err(Error::ExpectedChoiceContent(ident.clone())),
        };

        let mut builder = Builder::new(mode, gi);
        if depth >= self.max_depth {
            return Ok(builder);
        }

        for (index, element) in gi.elements.0.iter().enumerate() {
            match &element.variant {
                ElementMetaVariant::Type {
                    mode: ElementMode::Element,
                    ..
                }
                | ElementMetaVariant::Any { .. }
                | ElementMetaVariant::Text => builder.add_element(true, Cow::Borrowed(element))?,
                ElementMetaVariant::Type {
                    type_,
                    mode: ElementMode::Group,
                } => {
                    let flatten = element.ident.name.is_generated() || self.flatten_named_groups;
                    if flatten {
                        let inner = self.exec(type_, depth + 1)?;

                        builder = builder.merge(element, &gi.elements[0..index], inner)?;
                    } else {
                        builder.add_element(true, Cow::Borrowed(element))?;
                    }
                }
            }
        }

        Ok(builder)
    }
}

impl<'types> Builder<'types> {
    fn new(mode: Mode, meta_old: &'types GroupMeta) -> Self {
        Self {
            mode_old: mode,
            mode_new: mode,
            meta_old,
            meta_new: None,
        }
    }

    /// Switches to a choice that accepts the elements in any order. Such a
    /// choice contains every element only once.
    fn make_mixed(&mut self) -> Result<(), Error> {
        let meta_new = self.meta_new.get_or_insert_with(|| self.meta_old.clone());

        self.mode_new = match self.mode_new {
            Mode::All | Mode::Sequence => {
                let mut occurs = Occurs {
                    min: 0,
                    max: MaxOccurs::Bounded(0),
                };

                for element in &mut *meta_new.elements {
                    occurs.min += element.min_occurs;
                    occurs.max += element.max_occurs;

                    element.reset_occurs();
                }

                Mode::Mixed(occurs)
            }
            Mode::Choice => {
                let mut occurs = Occurs {
                    min: 1,
                    max: MaxOccurs::Bounded(1),
                };

                for element in &mut *meta_new.elements {
                    occurs.min = occurs.min.min(element.min_occurs);
                    occurs.max = occurs.max.max(element.max_occurs);

                    element.reset_occurs();
                }

                Mode::Mixed(occurs)
            }
            mode => mode,
        };

        for element in take(&mut *meta_new.elements) {
            match meta_new
                .elements
                .iter()
                .find(|x| is_same_element(x, &element))
            {
                Some(existing) => check_same_variant(existing, &element)?,
                None => meta_new.elements.push(element),
            }
        }

        Ok(())
    }

    fn into_meta(self) -> (Mode, GroupMeta) {
        let Self {
            mode_old: _,
            mode_new,
            meta_old,
            meta_new,
        } = self;

        let meta = meta_new.unwrap_or_else(|| meta_old.clone());

        (mode_new, meta)
    }

    fn into_variant(self) -> Option<(Occurs, MetaTypeVariant)> {
        let Self {
            mode_old: _,
            mode_new,
            meta_old: _,
            meta_new,
        } = self;

        let meta = meta_new?;

        let variant = match &mode_new {
            Mode::All => MetaTypeVariant::All(meta),
            Mode::Sequence => MetaTypeVariant::Sequence(meta),
            Mode::Choice | Mode::Mixed(_) => MetaTypeVariant::Choice(meta),
        };

        let occurs = match mode_new {
            Mode::All | Mode::Choice | Mode::Sequence => Occurs {
                min: 1,
                max: MaxOccurs::Bounded(1),
            },
            Mode::Mixed(occurs) => occurs,
        };

        Some((occurs, variant))
    }

    fn add_element(
        &mut self,
        update_occurs: bool,
        element: Cow<'_, ElementMeta>,
    ) -> Result<(), Error> {
        let Some(meta_new) = &self.meta_new else {
            return Ok(());
        };

        // Merging a repeated element of a sequence would lose the order of the elements.
        if matches!(self.mode_new, Mode::Sequence)
            && meta_new
                .elements
                .iter()
                .any(|x| is_same_element(x, &element))
        {
            self.make_mixed()?;
        }

        let Some(meta_new) = &mut self.meta_new else {
            return Ok(());
        };

        let existing = meta_new
            .elements
            .iter_mut()
            .find(|x| is_same_element(x, &element));
        if let Some(existing) = existing {
            check_same_variant(existing, &element)?;

            if update_occurs {
                if let Mode::Mixed(occurs) = &mut self.mode_new {
                    occurs.update(&self.mode_old, element.min_occurs, element.max_occurs);
                } else {
                    existing.min_occurs += element.min_occurs;
                    existing.max_occurs += element.max_occurs;
                }
            }
        } else {
            let mut element = element.into_owned();

            if update_occurs {
                if let Mode::Mixed(occurs) = &mut self.mode_new {
                    occurs.update(&self.mode_old, element.min_occurs, element.max_occurs);
                    element.reset_occurs();
                }
            }

            meta_new.elements.push(element);
        }

        Ok(())
    }

    fn merge(
        mut self,
        el: &ElementMeta,
        prev: &[ElementMeta],
        mut other: Self,
    ) -> Result<Self, Error> {
        self.meta_new.get_or_insert_with(|| GroupMeta {
            is_mixed: self.meta_old.is_mixed,
            elements: ElementsMeta(prev.to_vec()),
            group: None,
        });

        match (self.mode_new, other.mode_new) {
            (Mode::All, Mode::All) => (),
            (Mode::Choice, Mode::Choice) if el.max_occurs <= MaxOccurs::Bounded(1) => (),
            (Mode::Sequence, Mode::Sequence) if el.max_occurs <= MaxOccurs::Bounded(1) => (),
            (_, _) => {
                self.make_mixed()?;
                other.make_mixed()?;
            }
        }

        let (mode, meta) = other.into_meta();
        let meta_new = self.meta_new.as_mut().unwrap();

        meta_new.is_mixed = meta_new.is_mixed || meta.is_mixed;

        let mixed_mode = match (&mut self.mode_new, mode) {
            (Mode::All, Mode::All)
            | (Mode::Choice, Mode::Choice)
            | (Mode::Sequence, Mode::Sequence) => false,
            (Mode::Mixed(a), Mode::Mixed(mut b)) => {
                b.min *= el.min_occurs;
                b.max *= el.max_occurs;

                a.update(&self.mode_old, b.min, b.max);

                true
            }
            (_, _) => unreachable!(),
        };

        for mut element in meta.elements.0 {
            if mixed_mode {
                element.reset_occurs();
            } else {
                element.min_occurs *= el.min_occurs;
                element.max_occurs *= el.max_occurs;
            }

            self.add_element(!mixed_mode, Cow::Owned(element))?;
        }

        Ok(self)
    }
}

impl Occurs {
    fn update(&mut self, mode: &Mode, min: MinOccurs, max: MaxOccurs) {
        match mode {
            Mode::All | Mode::Sequence => {
                self.min += min;
                self.max += max;
            }
            Mode::Choice => {
                self.min = self.min.min(min);
                self.max = self.max.max(max);
            }
            Mode::Mixed(_) => unreachable!(),
        }
    }
}

impl ElementMeta {
    fn reset_occurs(&mut self) {
        self.min_occurs = 1;
        self.max_occurs = MaxOccurs::Bounded(1);
    }
}

/// The names of the elements are only unique inside of the group they come from.
/// This adds a number to the names that are already used by another group.
fn make_names_unique(naming: &dyn Naming, elements: &mut [ElementMeta]) {
    // Different names may be equal after they were formatted, e.g. `a2` and `a_2`.
    let format = |name: &str| {
        (
            naming.format_element_field_name(name),
            naming.format_variant_name(name),
        )
    };
    let is_used = |used: &[(String, String)], (field, variant): &(String, String)| {
        used.iter().any(|(f, v)| f == field || v == variant)
    };

    let mut names = elements
        .iter()
        .map(|x| format(x.display_name.as_deref().unwrap_or(x.ident.name.as_str())))
        .collect::<Vec<_>>();

    for (i, element) in elements.iter_mut().enumerate() {
        if !is_used(&names[..i], &names[i]) {
            continue;
        }

        let mut index = 2;
        let display_name = loop {
            let name = format!("{}_{index}", element.ident.name);
            if !is_used(&names, &format(&name)) {
                break name;
            }

            index += 1;
        };

        names[i] = format(&display_name);
        element.display_name = Some(display_name);
    }
}

/// Two `xs:any` from different schemas can share an `id` and with it the
/// identifier, so they are only the same if they also accept the same names.
fn is_same_element(a: &ElementMeta, b: &ElementMeta) -> bool {
    let is_same_wildcard = match (a.as_any(), b.as_any()) {
        (Some(a), Some(b)) => a.constraint == b.constraint,
        (_, _) => true,
    };

    a.ident == b.ident && is_same_wildcard
}

/// Elements with the same identifier can only be merged if they have the same type.
fn check_same_variant(a: &ElementMeta, b: &ElementMeta) -> Result<(), Error> {
    match (&a.variant, &b.variant) {
        (ElementMetaVariant::Text, ElementMetaVariant::Text)
        | (ElementMetaVariant::Any { .. }, ElementMetaVariant::Any { .. }) => Ok(()),
        (ElementMetaVariant::Type { type_: a, .. }, ElementMetaVariant::Type { type_: b, .. })
            if a == b =>
        {
            Ok(())
        }
        (a, b) => Err(Error::Custom(format!(
            "Mismatching element variants: {a:?} != {b:?}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use xsd_parser_runtime::misc::Namespace;

    use crate::models::{
        meta::{
            AnyMeta, ElementMeta, ElementMode, ElementsMeta, MetaType, MetaTypeVariant, MetaTypes,
            NamespaceConstraint, WildcardConstraint,
        },
        schema::{
            xs::{FormChoiceType, ProcessContentsType},
            MaxOccurs, NamespaceId,
        },
        ElementIdent, TypeIdent,
    };
    use crate::Optimizer;

    macro_rules! make_type {
        ($types:expr, $name:literal, $type:ident $( $rest:tt )*) => {{
            let mut variant = MetaTypeVariant::$type(Default::default());
            let MetaTypeVariant::$type(info) = &mut variant else { unreachable!(); };
            make_type!(__init info $type $( $rest )*);
            let ty = MetaType::new(variant);
            $types.items.insert(TypeIdent::type_($name), ty);
        }};
        (__init $info:ident ComplexType($name:literal) $(,)? ) => {
            $info.content = Some(TypeIdent::type_($name));
        };
        (__init $info:ident $group:ident { $( $element:expr ),* $(,)? } $(,)? ) => {
            $info.elements = ElementsMeta(vec![
                $( $element ),*
            ]);
        };
    }

    macro_rules! max_occurs {
        (Unbounded) => {
            MaxOccurs::Unbounded
        };
        ($value:literal) => {
            MaxOccurs::Bounded($value)
        };
    }

    macro_rules! element_info {
        ($element_name:literal, $type_name:literal, $type:ident { $( $field:ident: $value:tt ),* $(,)? }) => {{
            let type_ident = element_info!(__type_ident $type $type_name);

            #[allow(unused_mut)]
            let mut element = ElementMeta::new(
                ElementIdent::named($element_name),
                type_ident,
                ElementMode::$type,
                FormChoiceType::Unqualified,
            );

            $(
                element_info!(__set_field element.$field $value);
            )*
            element
        }};
        (__type_ident Element $name:literal) => {
            TypeIdent::element($name)
        };
        (__type_ident Group $name:literal) => {
            TypeIdent::type_($name)
        };
        (__set_field $element:ident.min $value:expr) => {
            $element.min_occurs = $value;
        };
        (__set_field $element:ident.max $value:tt) => {
            $element.max_occurs = max_occurs!($value);
        };
    }

    macro_rules! assert_element {
        ($iter:expr, $name:expr, $min:literal, $max:tt) => {{
            let el = $iter.next().unwrap();
            assert_eq!(el.ident.name.to_string(), $name);
            assert_eq!(el.min_occurs, $min);
            assert_eq!(el.max_occurs, max_occurs!($max));
        }};
    }

    macro_rules! assert_type {
        ($types:expr, $main_ident:literal, $content_type:ident($content_ident:literal)) => {{
            let main = $types.get_variant(&TypeIdent::type_($main_ident)).unwrap();
            let content = $types
                .get_variant(&TypeIdent::type_($content_ident))
                .unwrap();

            let MetaTypeVariant::ComplexType(main) = main else {
                panic!("Wrong type");
            };
            let MetaTypeVariant::$content_type(content) = content else {
                panic!("Wrong type");
            };

            (main, content)
        }};
    }

    #[test]
    fn sequence_with_choice_expect_mixed() {
        let mut types = MetaTypes::default();
        make_type!(types, "main", ComplexType("content"));
        make_type!(
            types,
            "content",
            Sequence {
                element_info!("annotation", "annotation", Element { min: 0 }),
                element_info!("content", "inner-choice", Group {}),
                element_info!("extra", "extra", Element {}),
            }
        );
        make_type!(
            types,
            "inner-choice",
            Choice {
                element_info!("restriction", "restriction", Element {}),
                element_info!("list", "list", Element {}),
                element_info!("union", "union", Element {}),
            }
        );

        let types = Optimizer::new(types).flatten_complex_types().finish();

        let (main, content) = assert_type!(types, "main", Choice("content"));

        assert_eq!(main.min_occurs, 2);
        assert_eq!(main.max_occurs, MaxOccurs::Bounded(3));

        let mut it = content.elements.iter();

        assert_element!(it, "annotation", 1, 1);
        assert_element!(it, "restriction", 1, 1);
        assert_element!(it, "list", 1, 1);
        assert_element!(it, "union", 1, 1);
        assert_element!(it, "extra", 1, 1);

        assert!(it.next().is_none());
    }

    #[test]
    fn wildcards_with_the_same_id() {
        let any = |ns: Option<Namespace>| {
            let constraint = WildcardConstraint::new(NamespaceConstraint::OneOf([ns].into()));
            let meta = AnyMeta {
                id: None,
                namespace: None,
                not_q_name: None,
                not_namespace: None,
                process_contents: ProcessContentsType::Lax,
                constraint,
            };

            ElementMeta::any(ElementIdent::named("any"), meta)
        };
        let other = || Some(Namespace::new_const(b"urn:o"));
        let flatten = |a: ElementMeta, b: ElementMeta| {
            let mut types = MetaTypes::default();
            make_type!(types, "main", ComplexType("content"));
            make_type!(
                types,
                "content",
                Choice { a, element_info!("inner", "inner", Group {}) }
            );
            make_type!(types, "inner", Choice { b });

            Optimizer::new(types).flatten_complex_types().finish()
        };

        let types = flatten(any(None), any(other()));
        let (_, content) = assert_type!(types, "main", Choice("content"));
        let constraints = content
            .elements
            .iter()
            .map(|x| &x.as_any().unwrap().constraint);
        assert!(constraints.eq([
            &WildcardConstraint::new(NamespaceConstraint::OneOf([None].into())),
            &WildcardConstraint::new(NamespaceConstraint::OneOf([other()].into())),
        ]));

        let types = flatten(any(other()), any(other()));
        let (_, content) = assert_type!(types, "main", Choice("content"));
        assert_eq!(content.elements.len(), 1);
    }

    #[test]
    fn nested_sequences_expect_sequence() {
        let mut types = MetaTypes::default();
        make_type!(types, "main", ComplexType("content"));
        make_type!(
            types,
            "content",
            Sequence {
                element_info!("seq0", "seq0", Group {}),
                element_info!("seq1", "seq1", Group { min: 0 }),
            }
        );
        make_type!(
            types,
            "seq0",
            Sequence {
                element_info!("a", "a", Element { min: 0 }),
                element_info!("b", "b", Element {}),
                element_info!("c", "c", Element { max: Unbounded }),
            }
        );
        make_type!(
            types,
            "seq1",
            Sequence {
                element_info!("d", "d", Element { min: 0 }),
                element_info!("e", "e", Element {}),
                element_info!("f", "f", Element { max: Unbounded }),
            }
        );

        let types = Optimizer::new(types).flatten_complex_types().finish();

        let (main, content) = assert_type!(types, "main", Sequence("content"));

        assert_eq!(main.min_occurs, 1);
        assert_eq!(main.max_occurs, MaxOccurs::Bounded(1));

        let mut it = content.elements.iter();

        assert_element!(it, "a", 0, 1);
        assert_element!(it, "b", 1, 1);
        assert_element!(it, "c", 1, Unbounded);

        assert_element!(it, "d", 0, 1);
        assert_element!(it, "e", 0, 1);
        assert_element!(it, "f", 0, Unbounded);

        assert!(it.next().is_none());
    }

    #[test]
    fn nested_sequences_expect_mixed() {
        let mut types = MetaTypes::default();
        make_type!(types, "main", ComplexType("content"));
        make_type!(
            types,
            "content",
            Sequence {
                element_info!("seq0", "seq0", Group {}),
                element_info!("seq1", "seq1", Group { min: 0 }),
                element_info!("seq2", "seq2", Group { max: Unbounded }),
            }
        );
        make_type!(
            types,
            "seq0",
            Sequence {
                element_info!("a", "a", Element { min: 0 }),
                element_info!("b", "b", Element {}),
                element_info!("c", "c", Element { max: Unbounded }),
            }
        );
        make_type!(
            types,
            "seq1",
            Sequence {
                element_info!("d", "d", Element { min: 0 }),
                element_info!("e", "e", Element {}),
                element_info!("f", "f", Element { max: Unbounded }),
            }
        );
        make_type!(
            types,
            "seq2",
            Sequence {
                element_info!("g", "g", Element { min: 0 }),
                element_info!("h", "h", Element {}),
                element_info!("i", "i", Element { max: Unbounded }),
            }
        );

        let types = Optimizer::new(types).flatten_complex_types().finish();

        let (main, content) = assert_type!(types, "main", Choice("content"));

        assert_eq!(main.min_occurs, 4);
        assert_eq!(main.max_occurs, MaxOccurs::Unbounded);

        let mut it = content.elements.iter();

        assert_element!(it, "a", 1, 1);
        assert_element!(it, "b", 1, 1);
        assert_element!(it, "c", 1, 1);

        assert_element!(it, "d", 1, 1);
        assert_element!(it, "e", 1, 1);
        assert_element!(it, "f", 1, 1);

        assert_element!(it, "g", 1, 1);
        assert_element!(it, "h", 1, 1);
        assert_element!(it, "i", 1, 1);

        assert!(it.next().is_none());
    }

    #[test]
    fn nested_choices_expect_choice() {
        let mut types = MetaTypes::default();
        make_type!(types, "main", ComplexType("content"));
        make_type!(
            types,
            "content",
            Choice {
                element_info!("ch0", "ch0", Group {}),
                element_info!("ch1", "ch1", Group { min: 0 }),
            }
        );
        make_type!(
            types,
            "ch0",
            Choice {
                element_info!("a", "a", Element { min: 0 }),
                element_info!("b", "b", Element {}),
                element_info!("c", "c", Element { max: Unbounded }),
            }
        );
        make_type!(
            types,
            "ch1",
            Choice {
                element_info!("d", "d", Element { min: 0 }),
                element_info!("e", "e", Element {}),
                element_info!("f", "f", Element { max: Unbounded }),
            }
        );

        let types = Optimizer::new(types).flatten_complex_types().finish();

        let (main, content) = assert_type!(types, "main", Choice("content"));

        assert_eq!(main.min_occurs, 1);
        assert_eq!(main.max_occurs, MaxOccurs::Bounded(1));

        let mut it = content.elements.iter();

        assert_element!(it, "a", 0, 1);
        assert_element!(it, "b", 1, 1);
        assert_element!(it, "c", 1, Unbounded);

        assert_element!(it, "d", 0, 1);
        assert_element!(it, "e", 0, 1);
        assert_element!(it, "f", 0, Unbounded);

        assert!(it.next().is_none());
    }

    #[test]
    fn nested_choices_expect_mixed() {
        let mut types = MetaTypes::default();
        make_type!(types, "main", ComplexType("content"));
        make_type!(
            types,
            "content",
            Choice {
                element_info!("ch0", "ch0", Group {}),
                element_info!("ch1", "ch1", Group { min: 0 }),
                element_info!("ch2", "ch2", Group { max: Unbounded }),
            }
        );
        make_type!(
            types,
            "ch0",
            Choice {
                element_info!("a", "a", Element { min: 0 }),
                element_info!("b", "b", Element {}),
                element_info!("c", "c", Element { max: Unbounded }),
            }
        );
        make_type!(
            types,
            "ch1",
            Choice {
                element_info!("d", "d", Element { min: 0 }),
                element_info!("e", "e", Element {}),
                element_info!("f", "f", Element { max: Unbounded }),
            }
        );
        make_type!(
            types,
            "ch2",
            Choice {
                element_info!("g", "g", Element { min: 0 }),
                element_info!("h", "h", Element {}),
                element_info!("i", "i", Element { max: Unbounded }),
            }
        );

        let types = Optimizer::new(types).flatten_complex_types().finish();

        let (main, content) = assert_type!(types, "main", Choice("content"));

        assert_eq!(main.min_occurs, 0);
        assert_eq!(main.max_occurs, MaxOccurs::Unbounded);

        let mut it = content.elements.iter();

        assert_element!(it, "a", 1, 1);
        assert_element!(it, "b", 1, 1);
        assert_element!(it, "c", 1, 1);

        assert_element!(it, "d", 1, 1);
        assert_element!(it, "e", 1, 1);
        assert_element!(it, "f", 1, 1);

        assert_element!(it, "g", 1, 1);
        assert_element!(it, "h", 1, 1);
        assert_element!(it, "i", 1, 1);

        assert!(it.next().is_none());
    }

    #[test]
    fn group_with_mixed_content_is_referenced_twice_expect_mixed() {
        let mut types = MetaTypes::default();

        make_type!(types, "main", ComplexType("content"));
        make_type!(
            types,
            "content",
            Sequence {
                element_info!("some", "some", Element { }),
                element_info!("group_1", "group", Group { }),
                element_info!("group_2", "group", Group { }),
            }
        );
        make_type!(
            types,
            "group",
            Choice {
                element_info!("bar", "bar", Element { }),
                element_info!("baz", "baz", Element { }),
                element_info!("subgroup", "subgroup", Group { }),
            }
        );
        make_type!(
            types,
            "subgroup",
            Sequence {
                element_info!("fizz", "fizz", Element { }),
                element_info!("buzz", "buzz", Element { }),
            }
        );

        let types = Optimizer::new(types).flatten_complex_types().finish();

        let (main, content) = assert_type!(types, "main", Choice("content"));

        assert_eq!(main.min_occurs, 3);
        assert_eq!(main.max_occurs, MaxOccurs::Bounded(5));

        let mut it = content.elements.iter();

        assert_element!(it, "some", 1, 1);
        assert_element!(it, "bar", 1, 1);
        assert_element!(it, "baz", 1, 1);
        assert_element!(it, "fizz", 1, 1);
        assert_element!(it, "buzz", 1, 1);

        assert!(it.next().is_none());
    }

    #[test]
    fn repeated_name_expect_mixed() {
        let mut types = MetaTypes::default();
        make_type!(types, "main", ComplexType("content"));
        make_type!(
            types,
            "content",
            Sequence {
                element_info!("a", "a", Element {}),
                element_info!("seq0", "seq0", Group {}),
            }
        );
        make_type!(
            types,
            "seq0",
            Sequence {
                element_info!("b", "b", Element {}),
                element_info!("a", "a", Element {}),
            }
        );

        let types = Optimizer::new(types).flatten_complex_types().finish();

        let (main, content) = assert_type!(types, "main", Choice("content"));

        assert_eq!(main.min_occurs, 3);
        assert_eq!(main.max_occurs, MaxOccurs::Bounded(3));

        let mut it = content.elements.iter();

        assert_element!(it, "a", 1, 1);
        assert_element!(it, "b", 1, 1);

        assert!(it.next().is_none());
    }

    #[test]
    fn repeated_name_after_group_expect_mixed() {
        let mut types = MetaTypes::default();
        make_type!(types, "main", ComplexType("content"));
        make_type!(
            types,
            "content",
            Sequence {
                element_info!("seq0", "seq0", Group {}),
                element_info!("a", "a", Element { min: 0, max: 2 }),
            }
        );
        make_type!(
            types,
            "seq0",
            Sequence {
                element_info!("a", "a", Element {}),
                element_info!("b", "b", Element {}),
            }
        );

        let types = Optimizer::new(types).flatten_complex_types().finish();

        let (main, content) = assert_type!(types, "main", Choice("content"));

        assert_eq!(main.min_occurs, 2);
        assert_eq!(main.max_occurs, MaxOccurs::Bounded(4));

        let mut it = content.elements.iter();

        assert_element!(it, "a", 1, 1);
        assert_element!(it, "b", 1, 1);

        assert!(it.next().is_none());
    }

    #[test]
    fn repeated_name_before_optional_choice_expect_mixed() {
        let mut types = MetaTypes::default();
        make_type!(types, "main", ComplexType("content"));
        make_type!(
            types,
            "content",
            Sequence {
                element_info!("a", "a", Element {}),
                element_info!("b", "b", Element {}),
                element_info!("a", "a", Element {}),
                element_info!("ch0", "ch0", Group { min: 0 }),
            }
        );
        make_type!(
            types,
            "ch0",
            Choice {
                element_info!("c", "c", Element {}),
                element_info!("d", "d", Element {}),
            }
        );

        let types = Optimizer::new(types).flatten_complex_types().finish();

        let (main, content) = assert_type!(types, "main", Choice("content"));

        assert_eq!(main.min_occurs, 3);
        assert_eq!(main.max_occurs, MaxOccurs::Bounded(4));

        let mut it = content.elements.iter();

        assert_element!(it, "a", 1, 1);
        assert_element!(it, "b", 1, 1);
        assert_element!(it, "c", 1, 1);
        assert_element!(it, "d", 1, 1);

        assert!(it.next().is_none());
    }
    #[test]
    fn equal_names_of_different_groups_expect_unique_names() {
        let mut foreign = element_info!("a", "foreign", Element {});
        foreign.ident.ns = NamespaceId(2);

        let mut types = MetaTypes::default();
        make_type!(types, "main", ComplexType("content"));
        make_type!(
            types,
            "content",
            Sequence {
                element_info!("a", "a", Element {}),
                element_info!("b", "b", Element {}),
                element_info!("seq0", "seq0", Group {}),
                element_info!("seq1", "seq1", Group {}),
            }
        );
        make_type!(
            types,
            "seq0",
            Sequence {
                element_info!("c", "c", Element {}),
                foreign,
            }
        );
        make_type!(
            types,
            "seq1",
            Sequence {
                element_info!("a2", "a2", Element {}),
            }
        );

        let types = Optimizer::new(types).flatten_complex_types().finish();

        let (_, content) = assert_type!(types, "main", Sequence("content"));
        let names = content
            .elements
            .iter()
            .map(|e| e.display_name.as_deref().unwrap_or(e.ident.name.as_str()))
            .collect::<Vec<_>>();

        assert_eq!(names, ["a", "b", "c", "a_3", "a2"]);
    }
}
