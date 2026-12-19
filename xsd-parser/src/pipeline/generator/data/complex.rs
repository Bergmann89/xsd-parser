use std::borrow::Cow;
use std::collections::{BTreeSet, HashSet};
use std::mem::take;

use inflector::Inflector;
use proc_macro2::{Ident as Ident2, Literal};
use quote::format_ident;
use xsd_parser_runtime::misc::Namespace;

use crate::config::{BoxFlags, GeneratorFlags};
use crate::models::{
    code::IdentPath,
    data::{
        ComplexBase, ComplexData, ComplexDataAttribute, ComplexDataContent, ComplexDataElement,
        ComplexDataElementOrigin, ComplexDataEnum, ComplexDataStruct, ComplexFlags, Occurs,
        PathData, StructMode, TagName,
    },
    meta::{
        AttributeMeta, AttributeMetaVariant, ComplexMeta, ElementMeta, ElementMetaVariant,
        ElementMode, GroupMeta, MetaType, MetaTypeVariant, MetaTypes, WildcardConstraint,
    },
    schema::{
        xs::{FormChoiceType, Use},
        MaxOccurs, MinOccurs, NamespaceId,
    },
    ElementIdent, IdentType, TypeIdent,
};
use crate::pipeline::generator::ValueGeneratorMode;
use crate::Name;

use super::super::{Context, Error};

#[derive(Debug, Clone)]
enum TypeMode<'types> {
    All,
    Choice,
    Sequence,
    Simple { simple_type: &'types TypeIdent },
}

#[derive(Debug, Clone, Copy)]
enum MixedMode {
    None,
    Weak,
    Group,
    Complex,
}

impl<'types> ComplexData<'types> {
    pub(super) fn new_all(
        meta: &'types GroupMeta,
        ctx: &mut Context<'_, 'types>,
        form: FormChoiceType,
    ) -> Result<Self, Error> {
        Self::new(
            ctx,
            form,
            &TypeMode::All,
            ctx.mixed_mode(meta.is_mixed, MixedMode::Group),
            1,
            MaxOccurs::Bounded(1),
            &[],
            &meta.elements,
            None,
        )
    }

    pub(super) fn new_choice(
        meta: &'types GroupMeta,
        ctx: &mut Context<'_, 'types>,
        form: FormChoiceType,
    ) -> Result<Self, Error> {
        Self::new(
            ctx,
            form,
            &TypeMode::Choice,
            ctx.mixed_mode(meta.is_mixed, MixedMode::Group),
            1,
            MaxOccurs::Bounded(1),
            &[],
            &meta.elements,
            None,
        )
    }

    pub(super) fn new_sequence(
        meta: &'types GroupMeta,
        ctx: &mut Context<'_, 'types>,
        form: FormChoiceType,
    ) -> Result<Self, Error> {
        Self::new(
            ctx,
            form,
            &TypeMode::Sequence,
            ctx.mixed_mode(meta.is_mixed, MixedMode::Group),
            1,
            MaxOccurs::Bounded(1),
            &[],
            &meta.elements,
            None,
        )
    }

    pub(super) fn new_complex(
        meta: &'types ComplexMeta,
        ctx: &mut Context<'_, 'types>,
        form: FormChoiceType,
    ) -> Result<Self, Error> {
        let (type_mode, elements) = match meta.content.as_ref().and_then(|ident| {
            ctx.types
                .get_resolved_type(ident)
                .map(|ty| (&ty.variant, ident))
        }) {
            None => (TypeMode::Sequence, &[][..]),
            Some((MetaTypeVariant::All(si), _)) => (TypeMode::All, &si.elements[..]),
            Some((MetaTypeVariant::Choice(si), _)) => (TypeMode::Choice, &si.elements[..]),
            Some((MetaTypeVariant::Sequence(si), _)) => (TypeMode::Sequence, &si.elements[..]),
            Some((
                MetaTypeVariant::BuildIn(_)
                | MetaTypeVariant::Union(_)
                | MetaTypeVariant::Enumeration(_)
                | MetaTypeVariant::Reference(_)
                | MetaTypeVariant::SimpleType(_)
                | MetaTypeVariant::Custom(_),
                ident,
            )) => (TypeMode::Simple { simple_type: ident }, &[][..]),
            Some((x, _)) => {
                let ident = ctx.current_type_ref().path.ident();

                tracing::warn!("Complex type has unexpected content: ident={ident}, meta={meta:#?}, content={x:#?}!");

                (TypeMode::Sequence, &[][..])
            }
        };

        Self::new(
            ctx,
            form,
            &type_mode,
            ctx.mixed_mode(meta.is_mixed, MixedMode::Complex),
            meta.min_occurs,
            meta.max_occurs,
            &meta.attributes,
            elements,
            meta.default.as_deref(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn new(
        ctx: &mut Context<'_, 'types>,
        form: FormChoiceType,
        type_mode: &TypeMode<'types>,
        mixed_mode: MixedMode,
        min_occurs: MinOccurs,
        max_occurs: MaxOccurs,
        attributes: &'types [AttributeMeta],
        elements: &'types [ElementMeta],
        default: Option<&str>,
    ) -> Result<Self, Error> {
        match type_mode {
            TypeMode::Simple { simple_type } => Self::new_simple(
                ctx,
                form,
                simple_type,
                min_occurs,
                max_occurs,
                attributes,
                default,
            ),
            TypeMode::Choice => Self::new_enum(
                ctx, form, mixed_mode, min_occurs, max_occurs, attributes, elements,
            ),
            TypeMode::All | TypeMode::Sequence => Self::new_struct(
                ctx, form, type_mode, mixed_mode, min_occurs, max_occurs, attributes, elements,
            ),
        }
    }

    fn new_simple(
        ctx: &mut Context<'_, 'types>,
        form: FormChoiceType,
        simple_type: &'types TypeIdent,
        min_occurs: MinOccurs,
        max_occurs: MaxOccurs,
        attributes: &'types [AttributeMeta],
        default: Option<&str>,
    ) -> Result<Self, Error> {
        let base = ComplexBase::new(ctx, form, ComplexFlags::empty())?;
        let occurs = Occurs::from_occurs(min_occurs, max_occurs);
        let field_ident = format_ident!("{}", ctx.content_display_name);

        let content_ref = ctx.get_or_create_type_ref_for_value(simple_type, occurs.is_direct())?;
        let target_type = content_ref.path.clone();

        let mut allow_any_attribute = None;
        let attributes = attributes
            .iter()
            .filter_map(|meta| {
                ComplexDataAttribute::new_field(meta, ctx, &mut allow_any_attribute).transpose()
            })
            .collect::<Result<Vec<_>, _>>()?;

        let default_value = default
            .map(|default| ctx.make_value_renderer(simple_type, default, ValueGeneratorMode::Value))
            .transpose()?;
        let allow_empty_text = ctx.allow_empty_text(simple_type);

        let content = ComplexDataContent {
            occurs,
            simple_type: Some(simple_type),
            min_occurs,
            max_occurs,
            field_ident,
            target_type,
            extra_attributes: Vec::new(),
            default_value,
            allow_empty_text,
        };

        let type_ = ComplexDataStruct {
            base,
            mode: StructMode::Content { content },
            attributes,
            allow_any_attribute,
        };

        Ok(Self::Struct {
            type_,
            content_type: None,
        })
    }

    #[allow(clippy::too_many_lines)]
    fn new_enum(
        ctx: &mut Context<'_, 'types>,
        form: FormChoiceType,
        mixed_mode: MixedMode,
        min_occurs: MinOccurs,
        max_occurs: MaxOccurs,
        attributes: &'types [AttributeMeta],
        elements: &'types [ElementMeta],
    ) -> Result<Self, Error> {
        let has_any = ctx.check_generator_flags(GeneratorFlags::ANY_TYPE_SUPPORT)
            && elements.iter().any(ElementMeta::is_any);
        let has_unconstrained_any = has_any
            && elements
                .iter()
                .filter_map(ElementMeta::as_any)
                .any(|x| x.constraint.is_unconstrained());
        let flags = ComplexFlags::empty()
            .with(ComplexFlags::HAS_ANY, has_any)
            .with(ComplexFlags::HAS_UNCONSTRAINED_ANY, has_unconstrained_any)
            .with(ComplexFlags::IS_MIXED, mixed_mode.is_mixed());
        let mut base = ComplexBase::new(ctx, form, flags)?;
        let occurs = Occurs::from_occurs(min_occurs, max_occurs);

        let mut allow_any_attribute = None;
        let attributes = attributes
            .iter()
            .filter_map(|meta| {
                ComplexDataAttribute::new_field(meta, ctx, &mut allow_any_attribute).transpose()
            })
            .collect::<Result<Vec<_>, _>>()?;

        let mut allow_any = Vec::new();
        let mut elements = elements
            .iter()
            .filter_map(|meta| {
                ComplexDataElement::new_variant(
                    ComplexDataElementOrigin::Meta(meta),
                    ctx,
                    elements,
                    &mut allow_any,
                    occurs.is_direct(),
                    mixed_mode.use_mixed_type(),
                )
                .transpose()
            })
            .collect::<Result<Vec<_>, _>>()?;

        let flatten = occurs == Occurs::Single
            && !mixed_mode.is_complex()
            && attributes.is_empty()
            && ctx.check_generator_flags(GeneratorFlags::FLATTEN_ENUM_CONTENT);

        if flatten {
            let type_ = ComplexDataEnum {
                base,
                elements,
                allow_any,
                allow_any_attribute,
            };

            return Ok(ComplexData::Enum {
                type_,
                content_type: None,
            });
        }

        let type_ident = &base.type_ident;
        let content_ident = format_ident!("{type_ident}Content");
        let has_content = occurs.is_some() && (!elements.is_empty() || base.is_dynamic());
        let shared_content = ctx.shared_content();

        if has_content && shared_content.is_none() {
            ctx.register_public_path(&content_ident)?;
        }

        let content_type = (has_content && shared_content.is_none()).then(|| {
            let mut content_base = ComplexBase::new_empty(
                content_ident.clone(),
                base.flags
                    .extract(ComplexFlags::HAS_ANY)
                    .with(ComplexFlags::IS_MIXED, mixed_mode.is_mixed())
                    .with(ComplexFlags::IS_CONTENT, true),
            );
            if base.is_dynamic() {
                content_base.flags.insert(ComplexFlags::IS_DYNAMIC);
                content_base.tag_name.clone_from(&base.tag_name);
            }
            let type_ = ComplexDataEnum {
                base: content_base,
                elements: take(&mut elements),
                allow_any: take(&mut allow_any),
                allow_any_attribute: allow_any_attribute.clone(),
            };

            Box::new(ComplexData::Enum {
                type_,
                content_type: None,
            })
        });

        let mode = if !has_content {
            StructMode::Empty { allow_any }
        } else if mixed_mode.is_complex() {
            let elements = vec![
                ComplexDataElement::new_text_before(ctx, "text_before"),
                ComplexDataElement::new_content(ctx, min_occurs, max_occurs, content_ident),
            ];

            StructMode::Sequence {
                elements,
                allow_any: Vec::new(),
            }
        } else {
            let field_ident = format_ident!("{}", ctx.content_display_name);
            let target_type =
                ctx.content_target_type(shared_content, &content_ident, occurs.is_direct())?;

            let content = ComplexDataContent {
                occurs,
                simple_type: None,
                min_occurs,
                max_occurs,
                field_ident,
                target_type,
                extra_attributes: Vec::new(),
                default_value: None,
                allow_empty_text: false,
            };

            StructMode::Content { content }
        };

        let type_ = ComplexDataStruct {
            base,
            mode,

            attributes,
            allow_any_attribute,
        };

        Ok(ComplexData::Struct {
            type_,
            content_type,
        })
    }

    #[allow(clippy::too_many_lines, clippy::too_many_arguments)]
    fn new_struct(
        ctx: &mut Context<'_, 'types>,
        form: FormChoiceType,
        type_mode: &TypeMode<'types>,
        mixed_mode: MixedMode,
        min_occurs: MinOccurs,
        max_occurs: MaxOccurs,
        attributes: &'types [AttributeMeta],
        elements: &'types [ElementMeta],
    ) -> Result<Self, Error> {
        let has_any = ctx.check_generator_flags(GeneratorFlags::ANY_TYPE_SUPPORT)
            && elements.iter().any(ElementMeta::is_any);
        let has_unconstrained_any = has_any
            && elements
                .iter()
                .filter_map(ElementMeta::as_any)
                .any(|x| x.constraint.is_unconstrained());
        let flags = ComplexFlags::empty()
            .with(ComplexFlags::HAS_ANY, has_any)
            .with(ComplexFlags::HAS_UNCONSTRAINED_ANY, has_unconstrained_any)
            .with(ComplexFlags::IS_MIXED, mixed_mode.is_mixed());
        let mut base = ComplexBase::new(ctx, form, flags)?;
        let occurs = Occurs::from_occurs(min_occurs, max_occurs);
        let flatten = occurs == Occurs::Single
            && ctx.check_generator_flags(GeneratorFlags::FLATTEN_STRUCT_CONTENT);

        let mut allow_any_attribute = None;
        let attributes = attributes
            .iter()
            .filter_map(|meta| {
                ComplexDataAttribute::new_field(meta, ctx, &mut allow_any_attribute).transpose()
            })
            .collect::<Result<Vec<_>, _>>()?;

        let mut allow_any = Vec::new();
        let normal_fields = elements
            .iter()
            .filter_map(|meta| {
                ComplexDataElement::new_field(
                    ComplexDataElementOrigin::Meta(meta),
                    ctx,
                    elements,
                    &mut allow_any,
                    occurs.is_direct(),
                    mixed_mode.use_mixed_type(),
                )
                .transpose()
            })
            .collect::<Result<Vec<_>, _>>()?;
        let text_before = mixed_mode.is_complex().then(|| {
            ComplexDataElement::new_text_before(
                ctx,
                if normal_fields.is_empty() {
                    "text"
                } else {
                    "text_before"
                },
            )
        });

        if flatten {
            let mut elements = normal_fields;
            if let Some(text_before) = text_before {
                elements.insert(0, text_before);
            }

            let mode = match type_mode {
                _ if elements.is_empty() => StructMode::Empty { allow_any },
                TypeMode::All => StructMode::All {
                    elements,
                    allow_any,
                },
                TypeMode::Sequence => StructMode::Sequence {
                    elements,
                    allow_any,
                },
                _ => crate::unreachable!(),
            };

            let type_ = ComplexDataStruct {
                base,
                mode,

                attributes,
                allow_any_attribute,
            };

            return Ok(ComplexData::Struct {
                type_,
                content_type: None,
            });
        }

        let elements = normal_fields;
        let type_ident = &base.type_ident;
        let content_ident = format_ident!("{type_ident}Content");
        let has_content = occurs.is_some() && !elements.is_empty();
        let shared_content = ctx.shared_content();

        if has_content && shared_content.is_none() {
            ctx.register_public_path(&content_ident)?;
        }

        let content_type = (has_content && shared_content.is_none()).then(|| {
            let mode = match type_mode {
                TypeMode::All => StructMode::All {
                    elements,
                    allow_any: take(&mut allow_any),
                },
                TypeMode::Sequence => StructMode::Sequence {
                    elements,
                    allow_any: take(&mut allow_any),
                },
                _ => crate::unreachable!(),
            };

            let type_ = ComplexDataStruct {
                base: ComplexBase::new_empty(
                    content_ident.clone(),
                    base.flags
                        .extract(ComplexFlags::HAS_ANY)
                        .with(ComplexFlags::IS_MIXED, mixed_mode.is_mixed())
                        .with(ComplexFlags::IS_CONTENT, true),
                ),
                mode,

                attributes: Vec::new(),
                allow_any_attribute: None,
            };

            Box::new(ComplexData::Struct {
                type_,
                content_type: None,
            })
        });

        let mode = if !has_content {
            StructMode::Empty { allow_any }
        } else if let Some(text_before) = text_before {
            let elements = vec![
                text_before,
                ComplexDataElement::new_content(ctx, min_occurs, max_occurs, content_ident),
            ];

            StructMode::Sequence {
                elements,
                allow_any: Vec::new(),
            }
        } else {
            let field_ident = format_ident!("{}", ctx.content_display_name);
            let target_type =
                ctx.content_target_type(shared_content, &content_ident, occurs.is_direct())?;

            let content = ComplexDataContent {
                occurs,
                simple_type: None,
                min_occurs,
                max_occurs,
                field_ident,
                target_type,
                extra_attributes: Vec::new(),
                default_value: None,
                allow_empty_text: false,
            };

            StructMode::Content { content }
        };

        let type_ = ComplexDataStruct {
            base,
            mode,

            attributes,
            allow_any_attribute,
        };

        Ok(ComplexData::Struct {
            type_,
            content_type,
        })
    }
}

impl<'types> ComplexBase<'types> {
    fn new(
        ctx: &mut Context<'_, 'types>,
        form: FormChoiceType,
        flags: ComplexFlags,
    ) -> Result<Self, Error> {
        let type_ref = ctx.current_type_ref();
        let type_ident = type_ref.path.ident().clone();

        let element_name = match ctx.types.get_variant(ctx.ident) {
            Some(MetaTypeVariant::ComplexType(ci)) => ci.element_name.as_ref(),
            _ => None,
        };

        let mut ret = Self::new_empty(type_ident, flags);
        ret.tag_name = Some(TagName::new(
            ctx.types,
            ctx.ident.ns,
            element_name.unwrap_or(&ctx.ident.name),
            form,
        ));
        ret.trait_impls = ctx.make_trait_impls()?;

        if let Some(MetaTypeVariant::ComplexType(ci)) = ctx.types.get_variant(ctx.ident) {
            ret.flags.set(ComplexFlags::IS_COMPLEX, true);
            ret.flags.set(ComplexFlags::IS_DYNAMIC, ci.is_dynamic);
        }

        Ok(ret)
    }

    fn new_empty(type_ident: Ident2, flags: ComplexFlags) -> Self {
        let serializer_ident = format_ident!("{type_ident}Serializer");
        let serializer_state_ident = format_ident!("{type_ident}SerializerState");

        let deserializer_ident = format_ident!("{type_ident}Deserializer");
        let deserializer_state_ident = format_ident!("{type_ident}DeserializerState");

        Self {
            flags,
            type_ident,
            trait_impls: Vec::new(),

            tag_name: None,

            serializer_ident,
            serializer_state_ident,

            deserializer_ident,
            deserializer_state_ident,
        }
    }
}

impl<'types> ComplexDataElement<'types> {
    fn new_variant(
        origin: ComplexDataElementOrigin<'types>,
        ctx: &mut Context<'_, 'types>,
        siblings: &'types [ElementMeta],
        allow_any: &mut Vec<WildcardConstraint>,
        direct_usage: bool,
        mixed: bool,
    ) -> Result<Option<Self>, Error> {
        let force_box = ctx.box_flags.intersects(BoxFlags::ENUM_ELEMENTS);

        Self::new(
            origin,
            ctx,
            siblings,
            allow_any,
            direct_usage,
            force_box,
            mixed,
        )
    }

    fn new_field(
        origin: ComplexDataElementOrigin<'types>,
        ctx: &mut Context<'_, 'types>,
        siblings: &'types [ElementMeta],
        allow_any: &mut Vec<WildcardConstraint>,
        direct_usage: bool,
        mixed: bool,
    ) -> Result<Option<Self>, Error> {
        let force_box = ctx.box_flags.intersects(BoxFlags::STRUCT_ELEMENTS);

        Self::new(
            origin,
            ctx,
            siblings,
            allow_any,
            direct_usage,
            force_box,
            mixed,
        )
    }

    fn new(
        origin: ComplexDataElementOrigin<'types>,
        ctx: &mut Context<'_, 'types>,
        siblings: &'types [ElementMeta],
        allow_any: &mut Vec<WildcardConstraint>,
        direct_usage: bool,
        force_box: bool,
        mixed: bool,
    ) -> Result<Option<Self>, Error> {
        let meta = match &origin {
            ComplexDataElementOrigin::Meta(meta) => meta,
            ComplexDataElementOrigin::Generated(meta) => &**meta,
        };

        let mut occurs = Occurs::from_occurs(meta.min_occurs, meta.max_occurs);
        if occurs == Occurs::None {
            return Ok(None);
        }

        let tag_name = TagName::new(ctx.types, meta.ident.ns, &meta.ident.name, meta.form);
        let s_name = meta.ident.name.to_string();
        let b_name = Literal::byte_string(s_name.as_bytes());
        let field_ident = ctx
            .types
            .naming
            .format_element_field_ident(&meta.ident.name, meta.display_name.as_deref());
        let variant_ident = ctx
            .types
            .naming
            .format_variant_ident(&meta.ident.name, meta.display_name.as_deref());

        let mut wildcard = None;
        let (target_type, target_is_dynamic, need_box) = match &meta.variant {
            ElementMetaVariant::Any { meta } => {
                let constraint = ctx.resolve_wildcard(&meta.constraint, siblings);

                if !ctx.check_generator_flags(GeneratorFlags::ANY_TYPE_SUPPORT) {
                    allow_any.push(constraint);

                    return Ok(None);
                }

                let type_ = &ctx.any_type;
                let target_type = PathData::from_path(type_.clone()).into_included();
                let target_type = ctx
                    .path_data_mixed(mixed, target_type)
                    .with_using(format!("{type_}"));

                let target_is_dynamic = false;
                let need_box = false;

                wildcard = Some(constraint);

                (target_type, target_is_dynamic, need_box)
            }
            ElementMetaVariant::Type { type_, mode } => {
                let mixed = mixed && *mode == ElementMode::Element;
                let nillable = meta.is_nillable()
                    && ctx.check_generator_flags(GeneratorFlags::NILLABLE_TYPE_SUPPORT);

                if occurs == Occurs::Single
                    && ctx.types.is_choice_with_optional_elements_only(type_)
                {
                    occurs = Occurs::Optional;
                }

                let (target_ref, need_box) = ctx.get_or_create_type_ref_for_element(
                    type_,
                    !force_box && direct_usage && occurs.is_direct(),
                )?;

                let target_type = target_ref.path.clone();
                let target_type = ctx.path_data_mixed(mixed, target_type);
                let target_type = ctx.path_data_nillable(nillable, target_type);

                let target_is_dynamic = ctx.types.is_dynamic(type_);

                (target_type, target_is_dynamic, need_box)
            }
            ElementMetaVariant::Text => {
                let target_type = ctx.path_data_text();
                let target_is_dynamic = false;
                let need_box = false;

                (target_type, target_is_dynamic, need_box)
            }
        };

        let need_indirection = (direct_usage && need_box) || force_box;
        let extra_attributes = Vec::new();

        Ok(Some(Self {
            origin,
            occurs,
            s_name,
            b_name,
            tag_name,
            field_ident,
            variant_ident,
            target_type,
            need_indirection,
            target_is_dynamic,
            wildcard,
            extra_attributes,
        }))
    }

    fn new_text_before(ctx: &Context<'_, 'types>, ident: &'static str) -> Self {
        let meta = ElementMeta {
            ident: ElementIdent::named(ident),
            variant: ElementMetaVariant::Text,
            form: FormChoiceType::Unqualified,
            flags: Default::default(),
            min_occurs: 0,
            max_occurs: MaxOccurs::Bounded(1),
            display_name: None,
            documentation: Vec::new(),
        };

        let field_ident = ctx
            .types
            .naming
            .format_element_field_ident(&meta.ident.name, None);
        let variant_ident = ctx
            .types
            .naming
            .format_variant_ident(&meta.ident.name, None);
        let origin = ComplexDataElementOrigin::Generated(Box::new(meta));
        let extra_attributes = Vec::new();

        Self {
            origin,
            occurs: Occurs::Optional,
            s_name: ident.into(),
            b_name: Literal::byte_string(ident.as_bytes()),
            tag_name: TagName::default(),
            field_ident,
            variant_ident,
            target_type: ctx.path_data_text(),
            need_indirection: false,
            target_is_dynamic: false,
            wildcard: None,
            extra_attributes,
        }
    }

    fn new_content(
        ctx: &mut Context<'_, 'types>,
        min_occurs: MinOccurs,
        max_occurs: MaxOccurs,
        content_ident: Ident2,
    ) -> Self {
        let s_name = ctx.content_display_name.clone();
        let b_name = Literal::byte_string(s_name.as_bytes());
        let field_ident = format_ident!("{s_name}");
        let variant_ident = format_ident!("{}", s_name.to_pascal_case());

        let meta = ElementMeta {
            ident: ElementIdent::new(Name::new_named(s_name.clone())),
            variant: ElementMetaVariant::Type {
                type_: TypeIdent::UNKNOWN,
                mode: ElementMode::Group,
            },
            form: FormChoiceType::Unqualified,
            flags: Default::default(),
            min_occurs,
            max_occurs,
            display_name: None,
            documentation: Vec::new(),
        };
        let origin = ComplexDataElementOrigin::Generated(Box::new(meta));

        let occurs = Occurs::from_occurs(min_occurs, max_occurs);
        let type_ref = ctx.current_type_ref();

        let target_type = (*type_ref.path).clone().with_ident(content_ident);
        let target_type = PathData::from_path(target_type);
        let extra_attributes = Vec::new();

        Self {
            origin,
            occurs,
            s_name,
            b_name,
            tag_name: TagName::default(),
            field_ident,
            variant_ident,
            target_type,
            need_indirection: false,
            target_is_dynamic: false,
            wildcard: None,
            extra_attributes,
        }
    }
}

impl<'types> ComplexDataAttribute<'types> {
    fn new_field(
        meta: &'types AttributeMeta,
        ctx: &mut Context<'_, 'types>,
        allow_any_attribute: &mut Option<WildcardConstraint>,
    ) -> Result<Option<Self>, Error> {
        if meta.use_ == Use::Prohibited {
            return Ok(None);
        }

        let ident = ctx
            .types
            .naming
            .format_attribute_field_ident(&meta.ident.name, meta.display_name.as_deref());

        let mut wildcard = None;
        let (target_type, default_value) = match &meta.variant {
            AttributeMetaVariant::Any(any) => {
                let constraint = ctx.resolve_attribute_wildcard(&any.constraint);

                if !ctx.check_generator_flags(GeneratorFlags::ANY_TYPE_SUPPORT) {
                    *allow_any_attribute = Some(constraint);

                    return Ok(None);
                }

                let type_ = &ctx.any_attributes_type;
                let target_type = IdentPath::from_ident(type_.ident().clone());
                let target_type = PathData::from_path(target_type).with_using(format!("{type_}"));

                wildcard = Some(constraint);

                (target_type, None)
            }
            AttributeMetaVariant::Type(type_) => {
                let target_ref = ctx.get_or_create_type_ref(type_)?;
                let target_type = target_ref.path.clone();

                if let Some(namespaces) = &meta.namespaces {
                    ctx.push_namespaces(namespaces.clone());
                }

                let default_value = meta
                    .default
                    .as_ref()
                    .map(|default| {
                        ctx.make_value_renderer(type_, default, ValueGeneratorMode::Value)
                    })
                    .transpose()?;

                if meta.namespaces.is_some() {
                    ctx.pop_namespaces();
                }

                (target_type, default_value)
            }
        };

        let meta = Cow::Borrowed(meta);
        let s_name = meta.ident.name.to_string();
        let b_name = Literal::byte_string(s_name.as_bytes());
        let tag_name = TagName::new(ctx.types, meta.ident.ns, &meta.ident.name, meta.form);
        let is_option = matches!((&meta.use_, &default_value), (Use::Optional, None));

        Ok(Some(Self {
            meta,
            ident,
            s_name,
            b_name,
            tag_name,
            is_option,
            target_type,
            default_value,
            wildcard,
            extra_attributes: Vec::new(),
        }))
    }
}

impl Context<'_, '_> {
    /// Replaces `##defined` and `##definedSibling` by the actual names of the
    /// elements. `siblings` are the elements next to the wildcard.
    fn resolve_wildcard(
        &self,
        constraint: &WildcardConstraint,
        siblings: &[ElementMeta],
    ) -> WildcardConstraint {
        let types = self.types;
        let mut not_names = BTreeSet::new();

        if constraint.not_defined {
            not_names.extend(types.global_names(IdentType::Element));
        }

        if constraint.not_defined_sibling {
            types.collect_element_names(siblings, &mut HashSet::new(), &mut not_names);
        }

        constraint.resolve_defined(not_names)
    }

    /// Replaces `##defined` by the actual names of the attributes.
    fn resolve_attribute_wildcard(&self, constraint: &WildcardConstraint) -> WildcardConstraint {
        let not_names = if constraint.not_defined {
            self.types.global_names(IdentType::Attribute).collect()
        } else {
            BTreeSet::new()
        };

        constraint.resolve_defined(not_names)
    }

    fn mixed_mode(&self, is_mixed: bool, mode: MixedMode) -> MixedMode {
        if is_mixed && self.check_generator_flags(GeneratorFlags::MIXED_TYPE_SUPPORT) {
            mode
        } else if is_mixed {
            MixedMode::Weak
        } else {
            MixedMode::None
        }
    }

    /// Path of the content type to reference from the type that is currently
    /// generated: `shared_content` if the content type is shared with other complex
    /// types, which also schedules it for generation, otherwise the `content_ident`
    /// type nested below the current type.
    ///
    /// `by_value` only applies to the shared content type, because a nested content
    /// type is generated within the current type anyway.
    fn content_target_type(
        &mut self,
        shared_content: Option<&TypeIdent>,
        content_ident: &Ident2,
        by_value: bool,
    ) -> Result<PathData, Error> {
        if let Some(ident) = shared_content {
            let type_ref = self.get_or_create_type_ref_for_value(ident, by_value)?;

            return Ok(type_ref.path.clone());
        }

        let path = (*self.current_type_ref().path)
            .clone()
            .with_ident(content_ident.clone());

        Ok(PathData::from_path(path))
    }
}

impl MetaTypes {
    fn namespace(&self, ns: NamespaceId) -> Option<&Namespace> {
        self.modules.get(&ns)?.namespace.as_ref()
    }

    fn global_names(
        &self,
        type_: IdentType,
    ) -> impl Iterator<Item = (Option<Namespace>, String)> + '_ {
        self.items
            .keys()
            .filter(move |ident| ident.type_ == type_)
            .map(|ident| (self.namespace(ident.ns).cloned(), ident.name.to_string()))
    }

    fn collect_element_names<'x>(
        &'x self,
        elements: &'x [ElementMeta],
        visited: &mut HashSet<&'x TypeIdent>,
        names: &mut BTreeSet<(Option<Namespace>, String)>,
    ) {
        for element in elements {
            let ElementMetaVariant::Type { type_, mode } = &element.variant else {
                continue;
            };

            if *mode == ElementMode::Element {
                let ns = match element.form {
                    FormChoiceType::Qualified => self.namespace(element.ident.ns).cloned(),
                    FormChoiceType::Unqualified => None,
                };

                names.insert((ns, element.ident.name.to_string()));
            } else if visited.insert(type_) {
                if let Some(
                    MetaTypeVariant::All(x)
                    | MetaTypeVariant::Choice(x)
                    | MetaTypeVariant::Sequence(x),
                ) = self.get_variant(type_)
                {
                    self.collect_element_names(&x.elements, visited, names);
                }
            }
        }
    }

    fn is_choice_with_optional_elements_only(&self, ident: &TypeIdent) -> bool {
        fn check_type(types: &MetaTypes, ty: &MetaType) -> bool {
            match &ty.variant {
                MetaTypeVariant::Choice(gi) => gi
                    .elements
                    .iter()
                    .any(|element| check_element(types, element)),
                MetaTypeVariant::All(gi) | MetaTypeVariant::Sequence(gi) => gi
                    .elements
                    .iter()
                    .all(|element| check_element(types, element)),
                _ => false,
            }
        }

        fn check_element(types: &MetaTypes, element: &ElementMeta) -> bool {
            match &element.variant {
                ElementMetaVariant::Any { .. } => element.min_occurs == 0,
                ElementMetaVariant::Text => element.min_occurs == 0,
                ElementMetaVariant::Type {
                    mode: ElementMode::Element,
                    ..
                } => element.min_occurs == 0,
                ElementMetaVariant::Type {
                    mode: ElementMode::Group,
                    type_,
                } => {
                    element.min_occurs == 0
                        || types
                            .items
                            .get(type_)
                            .is_none_or(|ty| check_type(types, ty))
                }
            }
        }

        let Some(ty) = self.items.get(ident) else {
            return false;
        };
        if !matches!(&ty.variant, MetaTypeVariant::Choice(_)) {
            return false;
        }

        check_type(self, ty)
    }
}

impl MixedMode {
    fn is_mixed(self) -> bool {
        matches!(self, Self::Weak | Self::Group | Self::Complex)
    }

    fn use_mixed_type(self) -> bool {
        matches!(self, Self::Group | Self::Complex)
    }

    fn is_complex(self) -> bool {
        matches!(self, Self::Complex)
    }
}
