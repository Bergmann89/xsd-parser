use std::cell::RefCell;
use std::collections::{
    btree_map::Entry, hash_map::Entry as HashMapEntry, BTreeMap, HashMap, HashSet,
};
use std::mem::replace;
use std::ops::Not;
use std::rc::Rc;

use proc_macro2::{Ident as Ident2, TokenStream};
use quote::{format_ident, quote};

use xsd_parser_runtime::misc::Namespace;

use crate::config::{GeneratorFlags, TypedefMode};
use crate::models::{
    code::IdentPath,
    data::{
        ComplexBase, ComplexData, ComplexDataAttribute, ComplexDataContent, ComplexDataElement,
        ComplexDataEnum, ComplexDataStruct, DataTypeVariant, DynamicData, EnumerationData,
        EnumerationDataVariant, EnumerationVariantValue, Occurs, PathData, ReferenceData,
        SimpleData, TagName, UnionData, UnionTypeVariant,
    },
    meta::{
        AttributeMetaVariant, CustomMetaNamespace, DeriveRelationship, DerivedTypeMeta,
        ElementMeta, ElementMetaFlags, ElementMetaVariant, MetaTypeVariant, MetaTypes,
    },
    schema::{xs::FormChoiceType, NamespaceId},
    IdentType, TypeIdent,
};

use super::super::super::{
    context::{Context, ValueKey},
    MetaData, RenderStep, RenderStepType,
};

/// Implements a [`RenderStep`] that renders the code for the `quick_xml` serialization.
#[derive(Debug, Clone)]
pub struct QuickXmlSerializeRenderStep {
    /// How to serialize namespace definitions.
    pub namespaces: NamespaceSerialization,

    /// Default namespace to use for the serialization.
    pub default_namespace: Option<Namespace>,
}

/// Defines how the [`QuickXmlSerializeRenderStep`] will serialize the different
/// namespaces of the elements and attributes.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum NamespaceSerialization {
    /// Do not serialize any namespace definitions.
    None,

    /// All namespace definitions are added to the local element if they are
    /// not already in scope.
    Local,

    /// All namespace definitions are serialized to the root element.
    Global,

    /// Namespace definitions are collected at runtime by traversing the value
    /// tree via the [`CollectNamespaces`](xsd_parser_runtime::quick_xml::CollectNamespaces)
    /// trait, and only the namespaces that are actually needed by the current
    /// value are written to the root element.
    ///
    /// This requires the [`QuickXmlCollectNamespacesRenderStep`](super::QuickXmlCollectNamespacesRenderStep)
    /// to be added to the renderer pipeline as well, so that `CollectNamespaces`
    /// is implemented for all generated types.
    Dynamic,
}

impl NamespaceSerialization {
    /// Returns `true` if this is [`NamespaceSerialization::None`], `false` otherwise.
    #[inline]
    #[must_use]
    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    /// Returns `true` if this is [`NamespaceSerialization::Local`],
    /// [`NamespaceSerialization::Global`], or [`NamespaceSerialization::Dynamic`],
    /// `false` otherwise.
    #[inline]
    #[must_use]
    pub fn is_some(&self) -> bool {
        matches!(self, Self::Local | Self::Global | Self::Dynamic)
    }
}

macro_rules! resolve_build_in {
    ($ctx:ident, $path:expr) => {
        $ctx.resolve_build_in($path)
    };
}

macro_rules! resolve_ident {
    ($ctx:ident, $path:expr) => {
        $ctx.resolve_ident_path($path)
    };
}

macro_rules! resolve_quick_xml_ident {
    ($ctx:ident, $path:expr) => {
        $ctx.resolve_quick_xml_serialize_ident_path($path)
    };
}

struct SerializerConfig;

impl ValueKey for SerializerConfig {
    type Type = QuickXmlSerializeRenderStep;
}

#[derive(Default, Debug)]
struct NamespaceCollector {
    cache: HashMap<TypeIdent, Option<SharedGlobalNamespaces>>,
    tainted: HashMap<TypeIdent, bool>,
    xsi_namespace: Option<NamespaceId>,
    nillable_type_support: bool,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
enum NamespaceKey {
    /// Prefix needed by attributes, `xsi:type` values or custom types.
    Normal(NamespaceId),
    Default(NamespaceId),
    /// Prefix only needed by the names of elements.
    ElementOnly(NamespaceId),
}

type GlobalNamespaces = BTreeMap<NamespaceKey, (Option<PathData>, PathData)>;
type SharedGlobalNamespaces = Rc<GlobalNamespaces>;

impl RenderStep for QuickXmlSerializeRenderStep {
    fn render_step_type(&self) -> RenderStepType {
        RenderStepType::ExtraImpls
    }

    fn initialize(&mut self, meta: &mut MetaData<'_>) {
        let ident = IdentPath::from_parts(
            [meta.xsd_parser_runtime.clone(), format_ident!("quick_xml")],
            format_ident!("WithBoxedSerializer"),
        );

        if !meta.dyn_type_traits.contains(&ident) {
            meta.dyn_type_traits.push(ident);
        }
    }

    fn render_type(&mut self, ctx: &mut Context<'_, '_>) {
        ctx.set::<SerializerConfig>(self.clone());

        match &ctx.data.variant {
            DataTypeVariant::BuildIn(_) | DataTypeVariant::Custom(_) => (),
            DataTypeVariant::Union(x) => x.render_serializer(ctx),
            DataTypeVariant::Dynamic(x) => x.render_serializer(ctx),
            DataTypeVariant::Reference(x) => x.render_serializer(ctx),
            DataTypeVariant::Enumeration(x) => x.render_serializer(ctx),
            DataTypeVariant::Simple(x) => x.render_serializer(ctx),
            DataTypeVariant::Complex(x) => x.render_serializer(ctx),
        }

        ctx.unset::<SerializerConfig>();
    }
}

/* UnionData */

impl UnionData<'_> {
    pub(crate) fn render_serializer(&self, ctx: &mut Context<'_, '_>) {
        let Self {
            type_ident,
            variants,
            ..
        } = self;

        let variants = variants
            .iter()
            .map(UnionTypeVariant::render_serializer_variant)
            .collect::<Vec<_>>();

        let str_ = resolve_build_in!(ctx, "::core::primitive::str");
        let result = resolve_build_in!(ctx, "::core::result::Result");
        let option = resolve_build_in!(ctx, "::core::option::Option");

        let cow = resolve_ident!(ctx, "::alloc::borrow::Cow");
        let error = resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::Error");
        let serialize_bytes =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::SerializeBytes");
        let serialize_helper =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::SerializeHelper");
        let with_serializer_to_bytes =
            resolve_ident!(ctx, "xsd_parser_runtime::quick_xml::WithSerializeToBytes");

        let code = quote! {
            impl #serialize_bytes for #type_ident {
                fn serialize_bytes(&self, helper: &mut #serialize_helper) -> #result<#option<#cow<'_, #str_>>, #error> {
                    match self {
                        #( #variants )*
                    }
                }
            }
            impl #with_serializer_to_bytes for #type_ident { }
        };

        ctx.current_module().append(code);
    }
}

impl UnionTypeVariant<'_> {
    fn render_serializer_variant(&self) -> TokenStream {
        let Self { variant_ident, .. } = self;

        quote! {
            Self::#variant_ident(x) => x.serialize_bytes(helper),
        }
    }
}

/* DynamicData */

impl DynamicData<'_> {
    pub(crate) fn render_serializer(&self, ctx: &mut Context<'_, '_>) {
        let Self { type_ident, .. } = self;

        let str_ = resolve_build_in!(ctx, "::core::primitive::str");
        let bool_ = resolve_build_in!(ctx, "::core::primitive::bool");
        let result = resolve_build_in!(ctx, "::core::result::Result");
        let option = resolve_build_in!(ctx, "::core::option::Option");

        let error = resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::Error");
        let with_serializer =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::WithSerializer");
        let boxed_serializer =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::BoxedSerializer");

        let dynamic_type_serializer = self.render_dynamic_type_serializer(ctx);
        let dynamic_element_serializer = self.render_dynamic_element_serializer(ctx);

        let code = if use_namespaces(ctx) {
            let element_namespace =
                resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::ElementNamespace");

            quote! {
                impl #with_serializer for #type_ident {
                    type Serializer<'x> = #boxed_serializer<'x>;

                    fn serializer<'ser>(
                        &'ser self,
                        name: #option<&'ser #str_>,
                        is_root: #bool_
                    ) -> #result<Self::Serializer<'ser>, #error> {
                        #with_serializer::serializer_with_namespace(
                            self,
                            name,
                            #element_namespace::Unknown,
                            is_root,
                        )
                    }

                    fn serializer_with_namespace<'ser>(
                        &'ser self,
                        name: #option<&'ser #str_>,
                        namespace: #element_namespace,
                        is_root: #bool_
                    ) -> #result<Self::Serializer<'ser>, #error> {
                        #( #dynamic_type_serializer )*
                        #( #dynamic_element_serializer )*

                        self.0.serializer_with_namespace(name, namespace, is_root)
                    }
                }
            }
        } else {
            quote! {
                impl #with_serializer for #type_ident {
                    type Serializer<'x> = #boxed_serializer<'x>;

                    fn serializer<'ser>(
                        &'ser self,
                        name: #option<&'ser #str_>,
                        is_root: #bool_
                    ) -> #result<Self::Serializer<'ser>, #error> {
                        #( #dynamic_type_serializer )*
                        #( #dynamic_element_serializer )*

                        self.0.serializer(name, is_root)
                    }
                }
            }
        };

        ctx.current_module().append(code);
    }

    fn render_dynamic_type_serializer<'x, 'a>(
        &'x self,
        ctx: &'x Context<'a, '_>,
    ) -> impl Iterator<Item = TokenStream> + use<'x, 'a> {
        let config = ctx.get_ref::<SerializerConfig>();
        let tag_name = self
            .tag_name
            .get_for_default_namespace(&config.default_namespace);

        filter_dynamic_types(&self.derived_types, |x| (&x.key, &x.meta)).map(move |x| {
            let box_ = resolve_build_in!(ctx, "::alloc::boxed::Box");
            let xsi_type_serializer =
                resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::XsiTypeSerializer");
            let target_type = ctx.resolve_type_for_module(&x.target_type);
            let derived_tag = x
                .tag_name
                .get_for_default_namespace(&config.default_namespace);

            let with_namespace = use_namespaces(ctx).then(|| quote!(.with_namespace(namespace)));
            let with_type_namespace = use_namespaces(ctx)
                .then(|| x.tag_name.render_type_namespace(ctx, false))
                .flatten()
                .map(|ns| quote!(.with_type_namespace(#ns)));

            quote! {
                if (*self.0).as_any().is::<#target_type>() {
                    return Ok(#box_::new(#xsi_type_serializer::new(
                        self.0.serializer(Some(#derived_tag), is_root)?,
                        name.unwrap_or(#tag_name),
                        is_root,
                    )#with_namespace #with_type_namespace));
                }
            }
        })
    }

    fn render_dynamic_element_serializer<'x, 'a>(
        &'x self,
        ctx: &'x Context<'a, '_>,
    ) -> impl Iterator<Item = TokenStream> + use<'x, 'a> {
        self.derived_types.iter().filter_map(move |x| {
            if x.key.type_ != IdentType::Element {
                return None;
            }

            let target_type = ctx.resolve_type_for_module(&x.target_type);
            let config = ctx.get_ref::<SerializerConfig>();
            let tag_name = x
                .tag_name
                .get_for_default_namespace(&config.default_namespace);

            if use_namespaces(ctx) {
                let namespace = x.tag_name.render_element_namespace(ctx, false);

                Some(quote! {
                    if (*self.0).as_any().is::<#target_type>() {
                        return self.0.serializer_with_namespace(Some(#tag_name), #namespace, is_root);
                    }
                })
            } else {
                Some(quote! {
                    if (*self.0).as_any().is::<#target_type>() {
                        return self.0.serializer(Some(#tag_name), is_root);
                    }
                })
            }
        })
    }
}

/* ReferenceData */

impl ReferenceData<'_> {
    pub(crate) fn render_serializer(&self, ctx: &mut Context<'_, '_>) {
        let Self {
            mode,
            occurs,
            type_ident,
            ..
        } = self;

        if matches!(mode, TypedefMode::Auto | TypedefMode::Typedef) {
            return;
        }

        if self.target_is_complex(ctx) {
            self.render_serializer_delegate(ctx);

            return;
        }

        let body = match occurs {
            Occurs::None => return,
            Occurs::Single => {
                quote! {
                    self.0.serialize_bytes(helper)
                }
            }
            Occurs::Optional => {
                quote! {
                    if let Some(inner) = &self.0 {
                        Ok(Some(inner.serialize_bytes(helper)?))
                    } else {
                        Ok(None)
                    }
                }
            }
            Occurs::DynamicList | Occurs::StaticList(_) => {
                let string = resolve_build_in!(ctx, "::alloc::string::String");

                let cow = resolve_ident!(ctx, "::alloc::borrow::Cow");

                quote! {
                    if self.0.is_empty() {
                        return Ok(None);
                    }

                    let mut data = #string::new();
                    for item in &self.0 {
                        if let Some(bytes) = item.serialize_bytes(helper)? {
                            if !data.is_empty() {
                                data.push(' ');
                            }

                            data.push_str(&bytes);
                        }
                    }

                    Ok(Some(#cow::Owned(data)))
                }
            }
        };

        let str_ = resolve_build_in!(ctx, "::core::primitive::str");
        let result = resolve_build_in!(ctx, "::core::result::Result");
        let option = resolve_build_in!(ctx, "::core::option::Option");

        let cow = resolve_ident!(ctx, "::alloc::borrow::Cow");
        let error = resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::Error");
        let serialize_bytes =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::SerializeBytes");
        let serialize_helper =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::SerializeHelper");
        let with_serializer_to_bytes =
            resolve_ident!(ctx, "xsd_parser_runtime::quick_xml::WithSerializeToBytes");

        let code = quote! {
            impl #serialize_bytes for #type_ident {
                fn serialize_bytes(&self, helper: &mut #serialize_helper) -> #result<#option<#cow<'_, #str_>>, #error> {
                    #body
                }
            }
            impl #with_serializer_to_bytes for #type_ident { }
        };

        ctx.current_module().append(code);
    }

    fn render_serializer_delegate(&self, ctx: &mut Context<'_, '_>) {
        let Self {
            type_ident,
            target_type,
            ..
        } = self;

        let target_type = ctx.resolve_type_for_module(target_type);

        // The new type of a global element is the element itself, so it passes the
        // element's (always qualified) tag if no name is given.
        let name = if ctx.ident.type_ == IdentType::Element {
            let config = ctx.get_ref::<SerializerConfig>();
            let tag_name = TagName::new(
                ctx.types,
                ctx.ident.ns,
                &ctx.ident.name,
                FormChoiceType::Qualified,
            )
            .get_for_default_namespace(&config.default_namespace);

            quote!(Some(name.unwrap_or(#tag_name)))
        } else {
            quote!(name)
        };

        let str_ = resolve_build_in!(ctx, "::core::primitive::str");
        let bool_ = resolve_build_in!(ctx, "::core::primitive::bool");
        let result = resolve_build_in!(ctx, "::core::result::Result");
        let option = resolve_build_in!(ctx, "::core::option::Option");

        let error = resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::Error");
        let with_serializer =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::WithSerializer");

        let code = if use_namespaces(ctx) {
            let element_namespace =
                resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::ElementNamespace");

            quote! {
                impl #with_serializer for #type_ident {
                    type Serializer<'x> = <#target_type as #with_serializer>::Serializer<'x>;

                    fn serializer<'ser>(
                        &'ser self,
                        name: #option<&'ser #str_>,
                        is_root: #bool_,
                    ) -> #result<Self::Serializer<'ser>, #error> {
                        #with_serializer::serializer_with_namespace(
                            self,
                            name,
                            #element_namespace::Unknown,
                            is_root,
                        )
                    }

                    fn serializer_with_namespace<'ser>(
                        &'ser self,
                        name: #option<&'ser #str_>,
                        namespace: #element_namespace,
                        is_root: #bool_,
                    ) -> #result<Self::Serializer<'ser>, #error> {
                        #with_serializer::serializer_with_namespace(&self.0, #name, namespace, is_root)
                    }
                }
            }
        } else {
            quote! {
                impl #with_serializer for #type_ident {
                    type Serializer<'x> = <#target_type as #with_serializer>::Serializer<'x>;

                    fn serializer<'ser>(
                        &'ser self,
                        name: #option<&'ser #str_>,
                        is_root: #bool_,
                    ) -> #result<Self::Serializer<'ser>, #error> {
                        #with_serializer::serializer(&self.0, #name, is_root)
                    }
                }
            }
        };

        ctx.current_module().append(code);
    }
}

/* EnumerationData */

impl EnumerationData<'_> {
    pub(crate) fn render_serializer(&self, ctx: &mut Context<'_, '_>) {
        let Self {
            type_ident,
            variants,
            ..
        } = self;

        let variants = variants.iter().map(|x| x.render_serializer_variant(ctx));

        let str_ = resolve_build_in!(ctx, "::core::primitive::str");
        let result = resolve_build_in!(ctx, "::core::result::Result");
        let option = resolve_build_in!(ctx, "::core::option::Option");

        let cow = resolve_ident!(ctx, "::alloc::borrow::Cow");
        let error = resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::Error");
        let serialize_bytes =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::SerializeBytes");
        let serialize_helper =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::SerializeHelper");
        let with_serializer_to_bytes =
            resolve_ident!(ctx, "xsd_parser_runtime::quick_xml::WithSerializeToBytes");

        let code = quote! {
            impl #serialize_bytes for #type_ident {
                fn serialize_bytes(&self, helper: &mut #serialize_helper) -> #result<#option<#cow<'_, #str_>>, #error> {
                    match self {
                        #( #variants )*
                    }
                }
            }
            impl #with_serializer_to_bytes for #type_ident { }
        };

        ctx.current_module().append(code);
    }
}

impl EnumerationDataVariant<'_> {
    fn render_serializer_variant(&self, ctx: &Context<'_, '_>) -> TokenStream {
        let Self {
            s_name,
            target_type,
            variant_ident,
            ..
        } = self;

        if target_type.is_some() {
            return quote! {
                Self::#variant_ident(x) => x.serialize_bytes(helper),
            };
        }

        let advanced_enums = ctx.check_generator_flags(GeneratorFlags::ADVANCED_ENUMS);

        match &self.value {
            EnumerationVariantValue::ByteLiteral(ident, _) if advanced_enums => {
                let cow = resolve_ident!(ctx, "::alloc::borrow::Cow");

                quote! {
                    Self::#variant_ident => Ok(Some(#cow::Borrowed(Self::#ident))),
                }
            }
            EnumerationVariantValue::Constant(ident, _) if advanced_enums => {
                quote! {
                    Self::#variant_ident => Self::#ident.serialize_bytes(helper),
                }
            }
            EnumerationVariantValue::None
            | EnumerationVariantValue::ByteLiteral(_, _)
            | EnumerationVariantValue::Constant(_, _) => {
                let cow = resolve_ident!(ctx, "::alloc::borrow::Cow");

                quote! {
                    Self::#variant_ident => Ok(Some(#cow::Borrowed(#s_name))),
                }
            }
        }
    }
}

/* SimpleData */

impl SimpleData<'_> {
    pub(crate) fn render_serializer(&self, ctx: &mut Context<'_, '_>) {
        let Self { type_ident, .. } = self;

        let str_ = resolve_build_in!(ctx, "::core::primitive::str");
        let result = resolve_build_in!(ctx, "::core::result::Result");
        let option = resolve_build_in!(ctx, "::core::option::Option");

        let cow = resolve_ident!(ctx, "::alloc::borrow::Cow");
        let error = resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::Error");
        let serialize_bytes =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::SerializeBytes");
        let serialize_helper =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::SerializeHelper");
        let with_serializer_to_bytes =
            resolve_ident!(ctx, "xsd_parser_runtime::quick_xml::WithSerializeToBytes");

        let body = if let Some(digits) = self.meta.constrains.fraction_digits {
            let format = format!("{{inner:.0{digits}}}");

            quote! {
                let Self(inner) = self;

                Ok(Some(#cow::Owned(format!(#format))))
            }
        } else if self.meta.is_list {
            let string = resolve_build_in!(ctx, "::alloc::string::String");

            quote! {
                if self.0.is_empty() {
                    return Ok(None);
                }

                let mut data = #string::new();
                for item in &self.0 {
                    if let Some(bytes) = item.serialize_bytes(helper)? {
                        if !data.is_empty() {
                            data.push(' ');
                        }

                        data.push_str(&bytes);
                    }
                }

                Ok(Some(#cow::Owned(data)))
            }
        } else {
            quote! {
                self.0.serialize_bytes(helper)
            }
        };

        let code = quote! {
            impl #serialize_bytes for #type_ident {
                fn serialize_bytes(&self, helper: &mut #serialize_helper) -> #result<#option<#cow<'_, #str_>>, #error> {
                    #body
                }
            }
            impl #with_serializer_to_bytes for #type_ident { }
        };

        ctx.current_module().append(code);
    }
}

/* ComplexData */

impl ComplexData<'_> {
    pub(crate) fn render_serializer(&self, ctx: &mut Context<'_, '_>) {
        match self {
            Self::Enum {
                type_,
                content_type,
            } => {
                type_.render_serializer(ctx);

                if let Some(content_type) = content_type {
                    content_type.render_serializer(ctx);
                }
            }
            Self::Struct {
                type_,
                content_type,
            } => {
                type_.render_serializer(ctx);

                if let Some(content_type) = content_type {
                    content_type.render_serializer(ctx);
                }
            }
        }
    }
}

impl ComplexBase<'_> {
    fn render_with_serializer(
        &self,
        ctx: &mut Context<'_, '_>,
        forward_root: bool,
        forward_name: bool,
    ) {
        let Self {
            type_ident,
            serializer_ident,
            ..
        } = self;

        let body = if let Some(tag_name) = &self.element_tag() {
            let config = ctx.get_ref::<SerializerConfig>();
            let tag_name = tag_name.get_for_default_namespace(&config.default_namespace);

            self.render_with_serializer_for_element(ctx, &tag_name)
        } else {
            self.render_with_serializer_for_content(ctx, forward_root, forward_name)
        };

        let str_ = resolve_build_in!(ctx, "::core::primitive::str");
        let bool_ = resolve_build_in!(ctx, "::core::primitive::bool");
        let result = resolve_build_in!(ctx, "::core::result::Result");
        let option = resolve_build_in!(ctx, "::core::option::Option");

        let error = resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::Error");
        let with_serializer =
            resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::WithSerializer");

        let code = if use_namespaces(ctx) {
            let element_namespace =
                resolve_ident!(ctx, "::xsd_parser_runtime::quick_xml::ElementNamespace");

            quote! {
                impl #with_serializer for #type_ident {
                    type Serializer<'x> = quick_xml_serialize::#serializer_ident<'x>;

                    fn serializer<'ser>(
                        &'ser self,
                        name: #option<&'ser #str_>,
                        is_root: #bool_,
                    ) -> #result<Self::Serializer<'ser>, #error> {
                        #with_serializer::serializer_with_namespace(
                            self,
                            name,
                            #element_namespace::Unknown,
                            is_root,
                        )
                    }

                    fn serializer_with_namespace<'ser>(
                        &'ser self,
                        name: #option<&'ser #str_>,
                        namespace: #element_namespace,
                        is_root: #bool_,
                    ) -> #result<Self::Serializer<'ser>, #error> {
                        #body
                    }
                }
            }
        } else {
            quote! {
                impl #with_serializer for #type_ident {
                    type Serializer<'x> = quick_xml_serialize::#serializer_ident<'x>;

                    fn serializer<'ser>(
                        &'ser self,
                        name: #option<&'ser #str_>,
                        is_root: #bool_,
                    ) -> #result<Self::Serializer<'ser>, #error> {
                        #body
                    }
                }
            }
        };

        ctx.current_module().append(code);
    }

    fn render_with_serializer_for_element(
        &self,
        ctx: &Context<'_, '_>,
        tag_name: &str,
    ) -> TokenStream {
        let Self {
            serializer_ident,
            serializer_state_ident,
            ..
        } = self;

        let box_ = resolve_build_in!(ctx, "::alloc::boxed::Box");
        let namespace = use_namespaces(ctx).then(|| quote!(namespace,));

        quote! {
            Ok(quick_xml_serialize::#serializer_ident {
                value: self,
                state: #box_::new(quick_xml_serialize::#serializer_state_ident::Init__),
                name: name.unwrap_or(#tag_name),
                #namespace
                is_root,
            })
        }
    }

    fn render_with_serializer_for_content(
        &self,
        ctx: &Context<'_, '_>,
        forward_root: bool,
        forward_name: bool,
    ) -> TokenStream {
        let Self {
            serializer_ident,
            serializer_state_ident,
            ..
        } = self;

        let drop_root = (!forward_root).then(|| quote!(let _is_root = is_root;));
        let forward_root = forward_root.then(|| quote!(is_root,));
        let (drop_name, forward_name) = if forward_name {
            (None, Some(quote!(name,)))
        } else {
            (Some(quote!(let _name = name;)), None)
        };
        let (drop_namespace, forward_namespace) = if !use_namespaces(ctx) {
            (None, None)
        } else if forward_name.is_some() {
            (None, Some(quote!(namespace,)))
        } else {
            (Some(quote!(let _namespace = namespace;)), None)
        };

        let box_ = resolve_build_in!(ctx, "::alloc::boxed::Box");

        quote! {
            #drop_name
            #drop_namespace
            #drop_root

            Ok(quick_xml_serialize::#serializer_ident {
                value: self,
                state: #box_::new(quick_xml_serialize::#serializer_state_ident::Init__),
                #forward_name
                #forward_namespace
                #forward_root
            })
        }
    }

    fn render_serializer_type(
        &self,
        ctx: &mut Context<'_, '_>,
        forward_root: bool,
        forward_name: bool,
    ) {
        let Self {
            type_ident,
            serializer_ident,
            serializer_state_ident,
            ..
        } = self;

        let box_ = resolve_build_in!(ctx, "::alloc::boxed::Box");
        let str_ = resolve_build_in!(ctx, "::core::primitive::str");
        let bool_ = resolve_build_in!(ctx, "::core::primitive::bool");

        let option = resolve_build_in!(ctx, "::core::option::Option");

        let name = if self.represents_element() {
            Some(quote! {
                pub(super) name: &'ser #str_,
            })
        } else if forward_name {
            Some(quote! {
                pub(super) name: #option<&'ser #str_>,
            })
        } else {
            None
        };
        let namespace =
            (use_namespaces(ctx) && (self.represents_element() || forward_name)).then(|| {
                let element_namespace = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::ElementNamespace"
                );

                quote! {
                    pub(super) namespace: #element_namespace,
                }
            });
        let is_root = forward_root.then(|| {
            quote! {
                pub(super) is_root: #bool_,
            }
        });

        let code = quote! {
            #[derive(Debug)]
            pub struct #serializer_ident<'ser> {
                pub(super) value: &'ser super::#type_ident,
                pub(super) state: #box_<#serializer_state_ident<'ser>>,
                #name
                #namespace
                #is_root
            }
        };

        ctx.quick_xml_serialize().append(code);
    }

    fn render_serializer_handle_state_end(
        &self,
        ctx: &Context<'_, '_>,
        need_ns_scope: bool,
    ) -> TokenStream {
        let serializer_state_ident = &self.serializer_state_ident;

        let event = resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::Event");
        let bytes_end = resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::BytesEnd");

        let end_ns_scope = need_ns_scope.then(|| quote!(helper.end_ns_scope();));

        quote! {
            #serializer_state_ident::End__ => {
                *self.state = #serializer_state_ident::Done__;

                #end_ns_scope

                return Ok(Some(
                    #event::End(
                        #bytes_end::new(self.name))
                    )
                );
            }
        }
    }

    #[allow(clippy::too_many_lines)]
    fn render_serializer_bytes_ctor(
        &self,
        ctx: &mut Context<'_, '_>,
        attributes: &[ComplexDataAttribute<'_>],
    ) -> (TokenStream, bool) {
        let attributes_ctor = attributes.iter().map(|attrib| {
            let attrib_name = attrib.tag_name.get(true);
            let field_ident = &attrib.ident;

            if attrib.meta.is_any() {
                quote! {
                    bytes.extend_attributes(self.value.#field_ident.attributes());
                }
            } else if attrib.is_option {
                quote! {
                    helper.write_attrib_opt(&mut bytes, #attrib_name, &self.value.#field_ident)?;
                }
            } else {
                quote! {
                    helper.write_attrib(&mut bytes, #attrib_name, &self.value.#field_ident)?;
                }
            }
        });

        let config = ctx.get_ref::<SerializerConfig>();
        let namespaces = config.namespaces;
        let default_namespace = config.default_namespace.clone();
        let xmlns = match namespaces {
            NamespaceSerialization::None => None,
            NamespaceSerialization::Local => {
                let mut xmlns = Vec::new();
                let mut cache = HashSet::new();

                // Emit attribute namespaces with their own fixed prefix.
                let attribute_modules = attributes.iter().filter_map(|attrib| {
                    (attrib.tag_name.form == FormChoiceType::Qualified)
                        .then_some(attrib.tag_name.module?)
                });

                for module in attribute_modules {
                    if !cache.insert(module.namespace_id) {
                        continue;
                    }

                    let Some(path) = module.make_ns_const() else {
                        continue;
                    };

                    let ns_const = ctx.resolve_type_for_serialize_module(&path);
                    let prefix_const = module
                        .make_prefix_const()
                        .map(|path| ctx.resolve_type_for_serialize_module(&path))
                        .map_or_else(|| quote!(None), |x| quote!(Some(&#x)));

                    xmlns.push(quote! {
                        helper.write_xmlns(&mut bytes, #prefix_const, &#ns_const);
                    });
                }

                xmlns.is_empty().not().then(|| {
                    quote! {
                        #( #xmlns )*
                    }
                })
            }
            NamespaceSerialization::Global => {
                let nillable_type_support =
                    ctx.check_generator_flags(GeneratorFlags::NILLABLE_TYPE_SUPPORT);
                let types: &MetaTypes = ctx.types;
                let collector = ctx
                    .get_or_create_with::<NamespaceCollector, _>(|| {
                        NamespaceCollector::new(types, nillable_type_support)
                    })
                    .clone();
                let mut collector = collector.borrow_mut();

                let skip_default = !collector.is_tainted(ctx.types, ctx.ident);
                let namespaces = collector
                    .get_namespaces(ctx.types, ctx.ident, default_namespace.as_ref())
                    .clone();

                // A namespace is declared with `write_xmlns` if it is needed by
                // more than the names of elements.
                let mut global = BTreeMap::new();
                for (key, (prefix, namespace)) in &*namespaces {
                    let (key, element_only) = match *key {
                        NamespaceKey::ElementOnly(id) => (NamespaceKey::Normal(id), skip_default),
                        key => (key, false),
                    };

                    global
                        .entry(key)
                        .and_modify(|(_, _, only)| *only &= element_only)
                        .or_insert((prefix, namespace, element_only));
                }

                let global_xmlns = global
                    .values()
                    .map(|&(prefix, namespace, element_only)| {
                        let ns_const = ctx.resolve_type_for_serialize_module(namespace);
                        let prefix_const = prefix.as_ref().map_or_else(
                            || quote!(None),
                            |prefix| {
                                let x = ctx.resolve_type_for_serialize_module(prefix);

                                quote!(Some(&#x))
                            },
                        );

                        let write_xmlns = if element_only {
                            quote!(write_xmlns_unless_default)
                        } else {
                            quote!(write_xmlns)
                        };

                        quote! {
                            helper.#write_xmlns(&mut bytes, #prefix_const, &#ns_const);
                        }
                    })
                    .collect::<Vec<_>>();
                global_xmlns.is_empty().not().then(|| {
                    quote! {
                        if self.is_root {
                            #( #global_xmlns )*
                        }
                    }
                })
            }
            NamespaceSerialization::Dynamic => {
                let collect_namespaces = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::CollectNamespaces"
                );

                Some(quote! {
                    if self.is_root {
                        #collect_namespaces::collect_namespaces(self.value, helper, &mut bytes);
                    }
                })
            }
        };

        let need_ns_scope = namespaces.is_some();
        let mut_ = need_ns_scope || !attributes.is_empty();
        let mut_ = mut_.then(|| quote!(mut));

        let bytes_start =
            resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::BytesStart");

        let element_name = need_ns_scope.then(|| {
            let element_namespace =
                resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::ElementNamespace");
            let root_namespace = self
                .tag_name
                .as_ref()
                .and_then(|x| x.render_root_namespace(ctx))
                .unwrap_or_else(|| quote!(#element_namespace::Unknown));

            quote! {
                let namespace = if self.is_root { #root_namespace } else { self.namespace.clone() };
                self.name = helper.element_name(self.name, &namespace);
            }
        });
        let begin_ns_scope = need_ns_scope.then(|| {
            quote! {
                helper.begin_ns_scope();
                helper.write_xmlns_for_element(&mut bytes, self.name, &namespace);
                if self.is_root {
                    helper.write_default_namespace(&mut bytes, self.name, &namespace);
                }
            }
        });
        let code = quote! {
            #element_name
            let #mut_ bytes = #bytes_start::new(self.name);
            #begin_ns_scope
            #xmlns
            #( #attributes_ctor )*
        };

        (code, need_ns_scope)
    }
}

impl ComplexDataEnum<'_> {
    fn serializer_need_end_state(&self) -> bool {
        self.represents_element()
    }

    /// A dynamic choice uses the name of the referencing element for the
    /// variants that are identified by their type (`xsi:type`).
    fn forward_name(&self) -> bool {
        self.is_dynamic()
            && self
                .elements
                .iter()
                .any(|x| x.meta().flags.contains(ElementMetaFlags::IDENTIFY_BY_TYPE))
    }

    fn render_serializer(&self, ctx: &mut Context<'_, '_>) {
        let uninhabited = self.is_dynamic() && self.elements.is_empty();
        let forward_root = !uninhabited && (!self.is_content() || self.is_dynamic());
        self.render_with_serializer(ctx, forward_root, self.forward_name());
        self.render_serializer_type(ctx, forward_root, self.forward_name());
        self.render_serializer_state_type(ctx);
        self.render_serializer_impl(ctx);
    }

    fn render_serializer_state_type(&self, ctx: &mut Context<'_, '_>) {
        let serializer_state_ident = &self.serializer_state_ident;

        let state_variants = self
            .elements
            .iter()
            .filter_map(|x| x.render_serializer_state_variant(ctx));
        let state_end = self.represents_element().then(|| {
            quote! {
                End__,
            }
        });

        let code = quote! {
            #[derive(Debug)]
            pub(super) enum #serializer_state_ident<'ser> {
                Init__,
                #( #state_variants )*
                #state_end
                Done__,
                Phantom__(&'ser ()),
            }
        };

        ctx.quick_xml_serialize().append(code);
    }

    fn render_serializer_impl(&self, ctx: &mut Context<'_, '_>) {
        let config = ctx.get_ref::<SerializerConfig>();
        let element_name = self.tag_name.as_ref().map_or_else(
            || ctx.ident.name.to_string(),
            |x| x.get_for_default_namespace(&config.default_namespace),
        );

        let element_name = if self.forward_name() {
            quote!(self.name.unwrap_or(#element_name))
        } else {
            quote!(#element_name)
        };

        let serializer_ident = &self.serializer_ident;
        let serializer_state_ident = &self.serializer_state_ident;

        let (emit_start_event, handle_state_end) = self
            .serializer_need_end_state()
            .then(|| {
                let (emit_start_event, need_ns_scope) =
                    self.render_serializer_impl_start_event(ctx);
                let handle_state_end = self.render_serializer_handle_state_end(ctx, need_ns_scope);

                (emit_start_event, handle_state_end)
            })
            .unzip();

        let final_state = if self.serializer_need_end_state() {
            quote!(#serializer_state_ident::End__)
        } else {
            quote!(#serializer_state_ident::Done__)
        };

        let (handle_state_init, helper_param) =
            self.render_serializer_state_init(ctx, &element_name);

        let handle_state_variants = self.elements.iter().map(|element| {
            let variant_ident = &element.variant_ident;

            quote! {
                #serializer_state_ident::#variant_ident(x) => {
                    match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = #final_state,
                    }
                }
            }
        });

        let result = resolve_build_in!(ctx, "::core::result::Result");
        let option = resolve_build_in!(ctx, "::core::option::Option");

        let event = resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::Event");
        let error = resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::Error");
        let serializer =
            resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::Serializer");
        let serialize_helper =
            resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::SerializeHelper");

        ctx.add_quick_xml_serialize_usings(true, ["::xsd_parser_runtime::quick_xml::Serializer"]);

        let code = quote! {
            impl<'ser> #serializer_ident<'ser> {
                fn next_event(&mut self, #helper_param: &mut #serialize_helper) -> #result<#option<#event<'ser>>, #error> {
                    loop {
                        match &mut *self.state {
                            #serializer_state_ident::Init__ => {
                                #handle_state_init
                                #emit_start_event
                            }
                            #( #handle_state_variants )*
                            #handle_state_end
                            #serializer_state_ident::Done__ => return Ok(None),
                            #serializer_state_ident::Phantom__(_) => unreachable!(),
                        }
                    }
                }
            }

            impl<'ser> #serializer<'ser> for #serializer_ident<'ser> {
                fn next(&mut self, helper: &mut #serialize_helper) -> #option<#result<#event<'ser>, #error>> {
                    match self.next_event(helper) {
                        Ok(Some(event)) => Some(Ok(event)),
                        Ok(None) => None,
                        Err(error) => {
                            *self.state = #serializer_state_ident::Done__;

                            Some(Err(error))
                        }
                    }
                }
            }
        };

        ctx.quick_xml_serialize().append(code);
    }

    fn render_serializer_state_init(
        &self,
        ctx: &mut Context<'_, '_>,
        element_name: &TokenStream,
    ) -> (TokenStream, TokenStream) {
        let variants_init = self.elements.iter().map(|element| {
            let type_ident = &self.type_ident;
            let variant_ident = &element.variant_ident;
            let init = element.render_serializer_enum_state_init(
                ctx,
                &self.serializer_state_ident,
                !self.is_content() || self.is_dynamic(),
                self.forward_name(),
                element_name,
            );

            quote! {
                super::#type_ident::#variant_ident(x) => #init,
            }
        });

        let (value, helper_param) = match (self.elements.is_empty(), self.represents_element()) {
            (false, _) => (quote!(self.value), quote!(helper)),
            (true, true) => (quote!(*self.value), quote!(helper)),
            (true, false) => (quote!(*self.value), quote!(_)),
        };
        let handle_state_init = quote! {
            match #value {
                #( #variants_init )*
            }
        };

        (handle_state_init, helper_param)
    }

    fn render_serializer_impl_start_event(&self, ctx: &mut Context<'_, '_>) -> (TokenStream, bool) {
        let event = resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::Event");

        let (bytes_ctor, need_ns_scope) = self.render_serializer_bytes_ctor(ctx, &[]);

        let code = quote! {
            #bytes_ctor
            return Ok(Some(#event::Start(bytes)))
        };

        (code, need_ns_scope)
    }
}

impl ComplexDataStruct<'_> {
    fn serializer_need_end_state(&self) -> bool {
        self.represents_element() && self.has_content()
    }

    fn render_serializer(&self, ctx: &mut Context<'_, '_>) {
        // The wrapper transports the caller's context; the content enum decides
        // whether to use its name for type-keyed variants or its own tag names.
        let forward_root = self.represents_element() || self.is_dynamic();
        self.render_with_serializer(ctx, forward_root, self.is_dynamic());
        self.render_serializer_type(ctx, forward_root, self.is_dynamic());
        self.render_serializer_state_type(ctx);
        self.render_serializer_impl(ctx);
    }

    fn render_serializer_state_type(&self, ctx: &mut Context<'_, '_>) {
        let state_ident = &self.serializer_state_ident;

        let state_variants = self
            .elements()
            .iter()
            .map(|x| x.render_serializer_state_variant(ctx));
        let state_content = self
            .content()
            .and_then(|x| x.render_serializer_state_variant(ctx));
        let state_end = self.serializer_need_end_state().then(|| {
            quote! {
                End__,
            }
        });

        let code = quote! {
            #[derive(Debug)]
            pub(super) enum #state_ident<'ser> {
                Init__,
                #( #state_variants )*
                #state_content
                #state_end
                Done__,
                Phantom__(&'ser ()),
            }
        };

        ctx.quick_xml_serialize().append(code);
    }

    #[allow(clippy::too_many_lines)]
    fn render_serializer_impl(&self, ctx: &mut Context<'_, '_>) {
        let serializer_ident = &self.serializer_ident;
        let serializer_state_ident = &self.serializer_state_ident;

        let (emit_start_event, handle_state_end) = self
            .represents_element()
            .then(|| {
                let (emit_start_event, need_ns_scope) =
                    self.render_serializer_impl_start_event(ctx);
                let handle_state_end = self
                    .serializer_need_end_state()
                    .then(|| self.render_serializer_handle_state_end(ctx, need_ns_scope));

                (emit_start_event, handle_state_end)
            })
            .unzip();
        let handle_state_end = handle_state_end.flatten();

        let final_state = if self.serializer_need_end_state() {
            quote!(#serializer_state_ident::End__)
        } else {
            quote!(#serializer_state_ident::Done__)
        };

        let elements = self.elements();
        let handle_state_init = if let Some(first) = elements.first() {
            let init = first.render_serializer_struct_state_init(ctx, serializer_state_ident);

            quote!(#init;)
        } else if let Some(content) = &self.content() {
            let init = content.render_serializer_state_init(
                ctx,
                serializer_state_ident,
                self.is_dynamic(),
            );

            quote!(#init;)
        } else {
            quote!(*self.state = #final_state;)
        };

        let handle_state_variants = (0..).take(elements.len()).map(|i| {
            let element = &elements[i];
            let variant_ident = &element.variant_ident;

            let next = if let Some(next) = elements.get(i + 1) {
                let init = next.render_serializer_struct_state_init(ctx, serializer_state_ident);

                quote!(#init,)
            } else {
                quote! {
                    *self.state = #final_state,
                }
            };

            quote! {
                #serializer_state_ident::#variant_ident(x) => match x.next(helper).transpose()? {
                    Some(event) => return Ok(Some(event)),
                    None => #next
                }
            }
        });

        let handle_state_content = self.content().map(|_| {
            quote! {
                #serializer_state_ident::Content__(x) => match x.next(helper).transpose()? {
                    Some(event) => return Ok(Some(event)),
                    None => *self.state = #final_state,
                }
            }
        });

        let result = resolve_build_in!(ctx, "::core::result::Result");
        let option = resolve_build_in!(ctx, "::core::option::Option");

        let event = resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::Event");
        let error = resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::Error");
        let serializer =
            resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::Serializer");
        let serialize_helper =
            resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::SerializeHelper");

        ctx.add_quick_xml_serialize_usings(true, ["::xsd_parser_runtime::quick_xml::Serializer"]);

        let code = quote! {
            impl<'ser> #serializer_ident<'ser> {
                fn next_event(&mut self, helper: &mut #serialize_helper) -> #result<#option<#event<'ser>>, #error> {
                    loop {
                        match &mut *self.state {
                            #serializer_state_ident::Init__ => {
                                #handle_state_init
                                #emit_start_event
                            }
                            #( #handle_state_variants )*
                            #handle_state_content
                            #handle_state_end
                            #serializer_state_ident::Done__ => return Ok(None),
                            #serializer_state_ident::Phantom__(_) => unreachable!(),
                        }
                    }
                }
            }

            impl<'ser> #serializer<'ser> for #serializer_ident<'ser> {
                fn next(&mut self, helper: &mut #serialize_helper) -> #option<#result<#event<'ser>, #error>> {
                    match self.next_event(helper) {
                        Ok(Some(event)) => Some(Ok(event)),
                        Ok(None) => None,
                        Err(error) => {
                            *self.state = #serializer_state_ident::Done__;

                            Some(Err(error))
                        }
                    }
                }
            }
        };

        ctx.quick_xml_serialize().append(code);
    }

    fn render_serializer_impl_start_event(&self, ctx: &mut Context<'_, '_>) -> (TokenStream, bool) {
        let event = resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::Event");

        let (bytes_ctor, need_ns_scope) = self.render_serializer_bytes_ctor(ctx, &self.attributes);
        let end_ns_scope =
            (need_ns_scope && !self.has_content()).then(|| quote!(helper.end_ns_scope();));

        let variant = if self.has_content() {
            format_ident!("Start")
        } else {
            format_ident!("Empty")
        };

        let code = quote! {
            #bytes_ctor
            #end_ns_scope

            return Ok(Some(#event::#variant(bytes)))
        };

        (code, need_ns_scope)
    }
}

impl ComplexDataContent<'_> {
    fn render_serializer_state_variant(&self, ctx: &Context<'_, '_>) -> Option<TokenStream> {
        let serializer = self.occurs.make_serializer_type(
            ctx,
            &ctx.resolve_type_for_serialize_module(&self.target_type),
            false,
        )?;

        Some(quote! {
            Content__(#serializer),
        })
    }

    fn render_serializer_state_init(
        &self,
        ctx: &Context<'_, '_>,
        state_ident: &Ident2,
        forward_context: bool,
    ) -> TokenStream {
        let field_ident = &self.field_ident;
        let name = if forward_context {
            quote!(self.name)
        } else {
            quote!(None)
        };
        let is_root = if forward_context {
            quote!(self.is_root)
        } else {
            quote!(false)
        };
        let namespace = (forward_context && use_namespaces(ctx))
            .then(|| quote!(.with_namespace(self.namespace.clone())));

        match self.occurs {
            Occurs::None => crate::unreachable!(),
            Occurs::Single => {
                let with_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::WithSerializer"
                );

                let serializer = if forward_context && use_namespaces(ctx) {
                    quote! {
                        #with_serializer::serializer_with_namespace(
                            &self.value.#field_ident, #name, self.namespace.clone(), #is_root,
                        )?
                    }
                } else {
                    quote! { #with_serializer::serializer(&self.value.#field_ident, #name, #is_root)? }
                };
                quote! { *self.state = #state_ident::Content__(#serializer) }
            }
            Occurs::Optional => {
                let iter_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::IterSerializer"
                );

                quote! {
                    *self.state = #state_ident::Content__(
                        #iter_serializer::new(
                            self.value.#field_ident.as_ref(),
                            #name,
                            #is_root
                        )#namespace
                    )
                }
            }
            Occurs::DynamicList | Occurs::StaticList(_) => {
                let iter_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::IterSerializer"
                );

                quote! {
                    *self.state = #state_ident::Content__(
                        #iter_serializer::new(
                            &self.value.#field_ident[..],
                            #name,
                            #is_root
                        )#namespace
                    )
                }
            }
        }
    }
}

impl ComplexDataElement<'_> {
    fn render_serializer_state_variant(&self, ctx: &Context<'_, '_>) -> Option<TokenStream> {
        let target_type = ctx.resolve_type_for_serialize_module(&self.target_type);
        let variant_ident = &self.variant_ident;
        let mut serializer =
            self.occurs
                .make_serializer_type(ctx, &target_type, self.need_indirection)?;

        if self.meta().use_dynamic_type_serializer() {
            let xsi_type_serializer =
                resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::XsiTypeSerializer");

            serializer = quote!(#xsi_type_serializer<'ser, #serializer>);
        }

        Some(quote! {
            #variant_ident(#serializer),
        })
    }

    fn render_serializer_enum_state_init(
        &self,
        ctx: &Context<'_, '_>,
        state_ident: &Ident2,
        forward_root: bool,
        forward_name: bool,
        dynamic_type: &TokenStream,
    ) -> TokenStream {
        let value = match self.occurs {
            Occurs::None => unreachable!(),
            Occurs::Single if self.need_indirection => quote!(&**x),
            Occurs::Single => quote!(x),
            Occurs::Optional if self.need_indirection => quote!(x.as_deref()),
            Occurs::Optional => quote!(x.as_ref()),
            Occurs::DynamicList | Occurs::StaticList(_) => quote!(&x[..]),
        };

        self.render_serializer_state_init(
            ctx,
            state_ident,
            &value,
            forward_root,
            forward_name,
            Some(dynamic_type),
        )
    }

    fn render_serializer_struct_state_init(
        &self,
        ctx: &Context<'_, '_>,
        state_ident: &Ident2,
    ) -> TokenStream {
        let field_ident = &self.field_ident;

        let value = match self.occurs {
            Occurs::None => unreachable!(),
            Occurs::Single if self.need_indirection => quote!(&*self.value.#field_ident),
            Occurs::Single => quote!(&self.value.#field_ident),
            Occurs::Optional if self.need_indirection => {
                quote!(self.value.#field_ident.as_deref())
            }
            Occurs::Optional => quote!(self.value.#field_ident.as_ref()),
            Occurs::DynamicList | Occurs::StaticList(_) => quote!(&self.value.#field_ident[..]),
        };

        self.render_serializer_state_init(ctx, state_ident, &value, false, false, None)
    }

    fn render_serializer_state_init(
        &self,
        ctx: &Context<'_, '_>,
        state_ident: &Ident2,
        value: &TokenStream,
        forward_root: bool,
        forward_name: bool,
        dynamic_type: Option<&TokenStream>,
    ) -> TokenStream {
        let config = ctx.get_ref::<SerializerConfig>();
        let field_name = self
            .tag_name
            .get_for_default_namespace(&config.default_namespace);
        let variant_ident = &self.variant_ident;

        let is_root = if forward_root {
            quote!(self.is_root)
        } else {
            quote!(false)
        };

        let namespaces = use_namespaces(ctx);
        let element_namespace =
            resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::ElementNamespace");
        let identify_by_type = dynamic_type.is_some() && self.meta().use_dynamic_type_serializer();
        let namespace = if self.meta().is_any() || identify_by_type {
            quote!(#element_namespace::Unknown)
        } else if forward_name && self.meta().is_default_element_of_dynamic_type() {
            quote!(self.namespace.clone())
        } else {
            self.tag_name.render_element_namespace(ctx, true)
        };

        let element_name = if self.meta().is_any() {
            quote!(None)
        } else if forward_name && self.meta().is_default_element_of_dynamic_type() {
            quote!(Some(self.name.unwrap_or(#field_name)))
        } else {
            quote!(Some(#field_name))
        };

        let mut serializer = match self.occurs {
            Occurs::None => crate::unreachable!(),
            Occurs::Single => {
                let with_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::WithSerializer"
                );

                if namespaces {
                    quote! {
                        #with_serializer::serializer_with_namespace(
                            #value,
                            #element_name,
                            #namespace,
                            #is_root
                        )?
                    }
                } else {
                    quote! {
                        #with_serializer::serializer(#value, #element_name, #is_root)?
                    }
                }
            }
            Occurs::StaticList(_) if self.need_indirection => {
                let deref_iter =
                    resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::DerefIter");
                let iter_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::IterSerializer"
                );

                let with_namespace = namespaces.then(|| quote!(.with_namespace(#namespace)));

                quote! {
                    #iter_serializer::new(
                        #deref_iter::new(#value),
                        #element_name,
                        #is_root
                    )#with_namespace
                }
            }
            Occurs::Optional | Occurs::DynamicList | Occurs::StaticList(_) => {
                let iter_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::IterSerializer"
                );

                let with_namespace = namespaces.then(|| quote!(.with_namespace(#namespace)));

                quote! {
                    #iter_serializer::new(
                        #value,
                        #element_name,
                        #is_root
                    )#with_namespace
                }
            }
        };

        if let Some(dynamic_type) = dynamic_type {
            if self.meta().use_dynamic_type_serializer() {
                let xsi_type_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::XsiTypeSerializer"
                );

                let with_namespace = (namespaces && forward_name)
                    .then(|| quote!(.with_namespace(self.namespace.clone())));

                let with_type_namespace = namespaces
                    .then(|| self.tag_name.render_type_namespace(ctx, true))
                    .flatten()
                    .map(|ns| quote!(.with_type_namespace(#ns)));

                serializer = quote!(#xsi_type_serializer::new(#serializer, #dynamic_type, #is_root)#with_namespace #with_type_namespace);
            }
        }

        quote!(*self.state = #state_ident::#variant_ident(#serializer))
    }
}

impl ElementMeta {
    fn is_default_element_of_dynamic_type(&self) -> bool {
        self.flags.contains(ElementMetaFlags::IDENTIFY_BY_TYPE)
            && self.flags.contains(ElementMetaFlags::DEFAULT_ELEMENT)
    }

    fn use_dynamic_type_serializer(&self) -> bool {
        self.flags.contains(ElementMetaFlags::IDENTIFY_BY_TYPE)
            && !self.flags.contains(ElementMetaFlags::DEFAULT_ELEMENT)
            && (self
                .flags
                .contains(ElementMetaFlags::PREFER_IDENTIFY_BY_TYPE)
                || !self.flags.contains(ElementMetaFlags::IDENTIFY_BY_TAG))
    }
}

impl Occurs {
    fn make_serializer_type(
        &self,
        ctx: &Context<'_, '_>,
        target_type: &TokenStream,
        need_indirection: bool,
    ) -> Option<TokenStream> {
        match self {
            Occurs::None => None,
            Occurs::Single => {
                let with_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::WithSerializer"
                );

                Some(quote!(<#target_type as #with_serializer>::Serializer<'ser>))
            }
            Occurs::Optional => {
                let option = resolve_build_in!(ctx, "::core::option::Option");

                let iter_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::IterSerializer"
                );

                Some(quote!(#iter_serializer<'ser, #option<&'ser #target_type>, #target_type>))
            }
            Occurs::StaticList(..) if need_indirection => {
                let box_ = resolve_build_in!(ctx, "::alloc::boxed::Box");

                let deref_iter =
                    resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::DerefIter");
                let iter_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::IterSerializer"
                );

                Some(
                    quote!(#iter_serializer<'ser, #deref_iter<&'ser [#box_<#target_type>]>, #target_type>),
                )
            }
            Occurs::DynamicList | Occurs::StaticList(..) => {
                let iter_serializer = resolve_quick_xml_ident!(
                    ctx,
                    "::xsd_parser_runtime::quick_xml::IterSerializer"
                );

                Some(quote!(#iter_serializer<'ser, &'ser [#target_type], #target_type>))
            }
        }
    }
}

impl TagName<'_> {
    /// Generates the [`ElementNamespace`](xsd_parser_runtime::quick_xml::ElementNamespace)
    /// that the parent passes to the serializer of an element with this tag.
    fn render_element_namespace(
        &self,
        ctx: &Context<'_, '_>,
        serialize_module: bool,
    ) -> TokenStream {
        let element_namespace =
            resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::ElementNamespace");

        let ns = (self.form == FormChoiceType::Qualified)
            .then(|| self.render_type_namespace(ctx, serialize_module))
            .flatten();

        match ns {
            Some(ns) => quote!(#element_namespace::Namespace(#ns)),
            None => quote!(#element_namespace::None),
        }
    }

    /// Generates the namespace of the type name of this tag, which is always
    /// the namespace of its module.
    fn render_type_namespace(
        &self,
        ctx: &Context<'_, '_>,
        serialize_module: bool,
    ) -> Option<TokenStream> {
        let ns = self.module?.make_ns_const()?;

        Some(if serialize_module {
            ctx.resolve_type_for_serialize_module(&ns)
        } else {
            ctx.resolve_type_for_module(&ns)
        })
    }

    /// Generates the [`ElementNamespace`](xsd_parser_runtime::quick_xml::ElementNamespace)
    /// of the root element.
    ///
    /// The root element is always namespace-qualified, but its name is chosen by
    /// the caller. Depending on that name the namespace is declared with the
    /// prefix of the name or as default namespace (`xmlns="..."`).
    fn render_root_namespace(&self, ctx: &mut Context<'_, '_>) -> Option<TokenStream> {
        let module = self.module?;
        let ns = module.make_ns_const()?;
        let ns_const = ctx.resolve_type_for_serialize_module(&ns);
        let element_namespace =
            resolve_quick_xml_ident!(ctx, "::xsd_parser_runtime::quick_xml::ElementNamespace");

        Some(quote!(#element_namespace::Namespace(#ns_const)))
    }
}

impl ValueKey for NamespaceCollector {
    type Type = Rc<RefCell<Self>>;
}

#[derive(Debug)]
enum GetNamespaceState {
    Empty,
    Weak(GlobalNamespaces),
    Strong(GlobalNamespaces),
    Shared(SharedGlobalNamespaces),
}

impl NamespaceCollector {
    fn new(types: &MetaTypes, nillable_type_support: bool) -> Rc<RefCell<Self>> {
        let xsi_namespace = types.modules.iter().find_map(|(id, module)| {
            if matches!(module.namespace.as_ref(), Some(ns) if *ns == Namespace::XSI) {
                Some(*id)
            } else {
                None
            }
        });

        Rc::new(RefCell::new(Self {
            cache: HashMap::new(),
            tainted: HashMap::new(),
            xsi_namespace,
            nillable_type_support,
        }))
    }

    /// Returns `true` if the type tree of `ident` contains an `xs:QName` or
    /// `xs:any`, so the prefixes used by values and replayed names are unknown
    /// and no namespace declaration may be skipped.
    fn is_tainted(&mut self, types: &MetaTypes, ident: &TypeIdent) -> bool {
        if let Some(tainted) = self.tainted.get(ident) {
            return *tainted;
        }

        let tainted = Self::visit_tainted(types, ident, &mut HashSet::new());
        self.tainted.insert(ident.clone(), tainted);

        tainted
    }

    fn visit_tainted(
        types: &MetaTypes,
        ident: &TypeIdent,
        visited: &mut HashSet<TypeIdent>,
    ) -> bool {
        if !visited.insert(ident.clone()) {
            return false;
        }

        let is_xs = types
            .modules
            .get(&ident.ns)
            .is_some_and(|module| module.namespace.as_ref() == Some(&Namespace::XS));
        if is_xs && ident.name.as_str() == "QName" {
            return true;
        }

        let Some(ty) = types.items.get(ident) else {
            return false;
        };

        let mut any = |ident: &TypeIdent| Self::visit_tainted(types, ident, visited);

        match &ty.variant {
            MetaTypeVariant::BuildIn(_) => false,
            MetaTypeVariant::Custom(x) => x.allow_any(),
            MetaTypeVariant::Union(x) => x.types.iter().any(|x| any(&x.type_)),
            MetaTypeVariant::Reference(x) => any(&x.type_),
            MetaTypeVariant::SimpleType(x) => any(&x.base),
            MetaTypeVariant::Enumeration(x) => {
                x.variants.iter().filter_map(|x| x.type_.as_ref()).any(any)
            }
            MetaTypeVariant::Dynamic(x) => x.derived_types.values().any(|x| any(&x.type_)),
            MetaTypeVariant::All(x) | MetaTypeVariant::Choice(x) | MetaTypeVariant::Sequence(x) => {
                x.elements.iter().any(|el| match &el.variant {
                    ElementMetaVariant::Any { .. } => true,
                    ElementMetaVariant::Type { type_, .. } => any(type_),
                    ElementMetaVariant::Text => false,
                })
            }
            MetaTypeVariant::ComplexType(x) => {
                x.content.as_ref().is_some_and(&mut any)
                    || x.attributes.iter().any(|attrib| match &attrib.variant {
                        AttributeMetaVariant::Any(_) => true,
                        AttributeMetaVariant::Type(ident) => any(ident),
                    })
            }
        }
    }

    fn get_namespaces(
        &mut self,
        types: &MetaTypes,
        ident: &TypeIdent,
        default_ns: Option<&Namespace>,
    ) -> &SharedGlobalNamespaces {
        self.get_namespaces_impl(types, ident, default_ns).unwrap()
    }

    #[allow(clippy::too_many_lines)]
    fn get_namespaces_impl(
        &mut self,
        types: &MetaTypes,
        ident: &TypeIdent,
        default_ns: Option<&Namespace>,
    ) -> Option<&SharedGlobalNamespaces> {
        let create = match self.cache.entry(ident.clone()) {
            HashMapEntry::Vacant(e) => {
                e.insert(None);

                true
            }
            HashMapEntry::Occupied(_) => false,
        };

        let new_value = if create {
            let ty = types.items.get(ident).unwrap();
            let mut state = GetNamespaceState::Empty;

            match &ty.variant {
                MetaTypeVariant::Union(x) => {
                    for ty in &*x.types {
                        self.merge(&mut state, types, &ty.type_, default_ns);
                    }
                }
                MetaTypeVariant::Reference(x) => {
                    self.merge(&mut state, types, &x.type_, default_ns);
                    if self.nillable_type_support && x.nillable {
                        if let Some(id) = self.xsi_namespace {
                            Self::add_ns(&mut state, types, NamespaceKey::Normal(id));
                        }
                    }
                }
                MetaTypeVariant::Enumeration(x) => {
                    for var in &*x.variants {
                        if let Some(ident) = &var.type_ {
                            self.merge(&mut state, types, ident, default_ns);
                        }
                    }
                }
                MetaTypeVariant::Dynamic(x) => {
                    for meta in x.derived_types.values() {
                        self.merge(&mut state, types, &meta.type_, default_ns);
                    }

                    // The prefix of a derived type is used as `xsi:type` value.
                    for (_, meta) in filter_dynamic_types(&x.derived_types, |x| *x) {
                        Self::add_ns(&mut state, types, NamespaceKey::Normal(meta.type_.ns));
                    }

                    let has_dynamic_types = filter_dynamic_types(&x.derived_types, |x| *x)
                        .next()
                        .is_some();

                    if has_dynamic_types {
                        if let Some(id) = self.xsi_namespace {
                            Self::add_ns(&mut state, types, NamespaceKey::Normal(id));
                        }
                    }
                }
                MetaTypeVariant::All(x)
                | MetaTypeVariant::Choice(x)
                | MetaTypeVariant::Sequence(x) => {
                    for el in &*x.elements {
                        if let ElementMetaVariant::Type { type_, .. } = &el.variant {
                            self.merge(&mut state, types, type_, default_ns);
                        }

                        if el.form == FormChoiceType::Qualified {
                            Self::add_element_ns(&mut state, types, el.ident.ns, default_ns);
                        }

                        if self.nillable_type_support && el.is_nillable() {
                            if let Some(id) = self.xsi_namespace {
                                Self::add_ns(&mut state, types, NamespaceKey::Normal(id));
                            }
                        }

                        if let MetaTypeVariant::Choice(_) = &ty.variant {
                            if el.use_dynamic_type_serializer() {
                                if let Some(id) = self.xsi_namespace {
                                    Self::add_ns(&mut state, types, NamespaceKey::Normal(id));
                                }
                            }
                        }
                    }
                }
                MetaTypeVariant::ComplexType(x) => {
                    if let Some(ident) = &x.content {
                        self.merge(&mut state, types, ident, default_ns);
                    }

                    for attrib in &*x.attributes {
                        if attrib.form == FormChoiceType::Qualified {
                            Self::add_ns(&mut state, types, NamespaceKey::Normal(attrib.ident.ns));
                        }
                    }
                }
                MetaTypeVariant::Custom(x) => {
                    for ns in x.namespaces() {
                        let key = match ns {
                            CustomMetaNamespace::Id(id) => NamespaceKey::Default(*id),
                            CustomMetaNamespace::Namespace(ns) => {
                                let id = types.modules.iter().find_map(|(id, module)| {
                                    matches!(module.namespace.as_ref(), Some(x) if x == ns)
                                        .then_some(*id)
                                });
                                let Some(id) = id else {
                                    continue;
                                };

                                NamespaceKey::Normal(id)
                            }
                        };

                        Self::add_ns(&mut state, types, key);
                    }
                }
                MetaTypeVariant::BuildIn(_) | MetaTypeVariant::SimpleType(_) => (),
            }

            if ty.form() == FormChoiceType::Qualified {
                Self::add_element_ns(&mut state, types, ident.ns, default_ns);
            }

            let value = match state {
                GetNamespaceState::Empty => Default::default(),
                GetNamespaceState::Shared(value) => value,
                GetNamespaceState::Weak(value) | GetNamespaceState::Strong(value) => Rc::new(value),
            };

            Some(value)
        } else {
            None
        };

        match self.cache.entry(ident.clone()) {
            HashMapEntry::Occupied(mut e) => {
                if let Some(value) = new_value {
                    e.insert(Some(value));
                }

                e.into_mut().as_ref()
            }
            HashMapEntry::Vacant(_) => unreachable!(),
        }
    }

    fn merge(
        &mut self,
        state: &mut GetNamespaceState,
        types: &MetaTypes,
        ident: &TypeIdent,
        default_ns: Option<&Namespace>,
    ) {
        let Some(src) = self.get_namespaces_impl(types, ident, default_ns) else {
            return;
        };

        match replace(state, GetNamespaceState::Empty) {
            GetNamespaceState::Empty => *state = GetNamespaceState::Shared(src.clone()),
            GetNamespaceState::Weak(dst) => {
                *state = GetNamespaceState::Shared(src.clone());

                for ns in dst.into_keys() {
                    Self::add_ns(state, types, ns);
                }
            }
            GetNamespaceState::Shared(dst) if Rc::ptr_eq(&dst, src) => {
                *state = GetNamespaceState::Shared(dst);
            }
            s => {
                *state = s;

                for ns in src.keys() {
                    Self::add_ns(state, types, *ns);
                }
            }
        }
    }

    /// Adds the namespace of a qualified element, unprefixed if it equals `default_ns`.
    fn add_element_ns(
        state: &mut GetNamespaceState,
        types: &MetaTypes,
        ns: NamespaceId,
        default_ns: Option<&Namespace>,
    ) {
        let module_ns = types
            .modules
            .get(&ns)
            .and_then(|module| module.namespace.as_ref());

        let key = if matches!((module_ns, default_ns), (Some(a), Some(b)) if a == b) {
            NamespaceKey::Default(ns)
        } else {
            NamespaceKey::ElementOnly(ns)
        };

        Self::add_ns(state, types, key);
    }

    fn add_ns(state: &mut GetNamespaceState, types: &MetaTypes, key: NamespaceKey) {
        match state {
            GetNamespaceState::Empty => {
                if let Some(value) = Self::make_value(types, key) {
                    let mut map = GlobalNamespaces::new();
                    map.insert(key, value);

                    *state = GetNamespaceState::Weak(map);
                }
            }
            GetNamespaceState::Weak(map) | GetNamespaceState::Strong(map) => {
                if let Entry::Vacant(e) = map.entry(key) {
                    if let Some(value) = Self::make_value(types, key) {
                        e.insert(value);
                    }
                }
            }
            GetNamespaceState::Shared(map) => {
                if !map.contains_key(&key) {
                    if let Some(value) = Self::make_value(types, key) {
                        let mut map = (**map).clone();
                        map.insert(key, value);

                        *state = GetNamespaceState::Strong(map);
                    }
                }
            }
        }
    }

    fn make_value(types: &MetaTypes, key: NamespaceKey) -> Option<(Option<PathData>, PathData)> {
        match key {
            NamespaceKey::Normal(id) | NamespaceKey::ElementOnly(id) => {
                let module = types.modules.get(&id)?;
                if module.namespace.as_ref() == Some(&Namespace::XML) {
                    // The `xml` prefix is bound by definition and is never declared.
                    return None;
                }

                let prefix = Some(module.make_prefix_const()?);
                let namespace = module.make_ns_const()?;

                Some((prefix, namespace))
            }
            NamespaceKey::Default(id) => {
                let module = types.modules.get(&id)?;
                let namespace = module.make_ns_const()?;

                Some((None, namespace))
            }
        }
    }
}

/* Helper */

/// Returns `true` if a namespace that is only used by element names of the type
/// `ctx.ident` may be declared with `write_xmlns_unless_default`.
pub(super) fn skip_default_namespace(ctx: &mut Context<'_, '_>) -> bool {
    let nillable_type_support = ctx.check_generator_flags(GeneratorFlags::NILLABLE_TYPE_SUPPORT);
    let types: &MetaTypes = ctx.types;
    let collector = ctx
        .get_or_create_with::<NamespaceCollector, _>(|| {
            NamespaceCollector::new(types, nillable_type_support)
        })
        .clone();
    let tainted = collector.borrow_mut().is_tainted(ctx.types, ctx.ident);

    !tainted
}

fn use_namespaces(ctx: &Context<'_, '_>) -> bool {
    ctx.get_ref::<SerializerConfig>().namespaces.is_some()
}

fn filter_dynamic_types<'a, I, F>(
    iter: &'a I,
    f: F,
) -> impl Iterator<Item = <&'a I as IntoIterator>::Item>
where
    &'a I: IntoIterator + 'a,
    F: Fn(&<&'a I as IntoIterator>::Item) -> (&'a TypeIdent, &'a DerivedTypeMeta),
{
    let derived_elements = iter
        .into_iter()
        .filter_map(|x| {
            let (key, meta) = f(&x);

            if key.type_ == IdentType::Element {
                Some(&meta.type_)
            } else {
                None
            }
        })
        .collect::<HashSet<_>>();

    iter.into_iter().filter_map(move |x| {
        let (key, meta) = f(&x);

        if key.type_ != IdentType::Type
            || meta.relationship == DeriveRelationship::ConcreteType
            || derived_elements.contains(&meta.type_)
        {
            return None;
        }

        Some(x)
    })
}
