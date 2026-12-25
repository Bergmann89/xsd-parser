use proc_macro2::{Ident as Ident2, TokenStream};
use quote::{format_ident, quote};

use crate::config::{RendererFlags, TypedefMode};
use crate::models::{
    data::{
        ComplexData, ComplexDataAttribute, ComplexDataContent, ComplexDataElement, ComplexDataEnum,
        ComplexDataStruct, DynamicData, EnumerationData, EnumerationDataVariant, Occurs,
        ReferenceData, SimpleData, UnionData, UnionTypeVariant,
    },
    schema::xs::Use,
};

use super::super::super::{Context, DataTypeVariant, RenderStep, RenderStepType};
use super::super::{format_traits, render_trait_impls};
use super::{get_derive, get_dyn_type_traits, misc::SerdeAttribute, SerdeOptions};

/// Implements a [`RenderStep`] that renders rust types of the types defined in
/// the schema with `quick-xml` support.
#[derive(Debug, Default, Clone, Copy)]
pub struct SerdeQuickXmlTypesRenderStep {
    /// Adapt arrays longer than 32 elements. Disabled by default.
    /// Requires `serde_with` with `std` or `alloc` in the generated-code crate.
    pub large_arrays: bool,

    /// Skip serializing named fields containing `None`. Disabled by default.
    pub skip_none: bool,

    /// Skip serializing named fields containing empty vectors. Disabled by default.
    pub skip_empty_vecs: bool,
}

impl RenderStep for SerdeQuickXmlTypesRenderStep {
    fn render_step_type(&self) -> RenderStepType {
        RenderStepType::Types
    }

    fn render_type(&mut self, ctx: &mut Context<'_, '_>) {
        let options = SerdeOptions {
            large_arrays: self.large_arrays,
            skip_none: self.skip_none,
            skip_empty_vecs: self.skip_empty_vecs,
            arrays_as_vec: false,
        };
        match &ctx.data.variant {
            DataTypeVariant::BuildIn(_) | DataTypeVariant::Custom(_) => (),
            DataTypeVariant::Union(x) => x.render_type_serde_quick_xml(ctx, options),
            DataTypeVariant::Dynamic(x) => x.render_type_serde_quick_xml(ctx),
            DataTypeVariant::Reference(x) => x.render_type_serde_quick_xml(ctx, options),
            DataTypeVariant::Enumeration(x) => x.render_type_serde_quick_xml(ctx, options),
            DataTypeVariant::Simple(x) => x.render_type_serde_quick_xml(ctx, options),
            DataTypeVariant::Complex(x) => x.render_type_serde_quick_xml(ctx, options),
        }
    }
}

/* UnionData */

impl UnionData<'_> {
    fn render_type_serde_quick_xml(&self, ctx: &mut Context<'_, '_>, options: SerdeOptions) {
        let Self {
            type_ident,
            trait_impls,
            variants,
            ..
        } = self;
        let docs = ctx.render_type_docs();
        let derive = get_derive(ctx, []);
        let trait_impls = render_trait_impls(type_ident, trait_impls);
        let variants = variants
            .iter()
            .map(|x| x.render_variant_serde_quick_xml(ctx, options));
        let extra_attributes = &ctx.data.extra_attributes;

        let code = quote! {
            #docs
            #derive
            #( #[#extra_attributes] )*
            pub enum #type_ident {
                #( #variants )*
            }

            #( #trait_impls )*
        };

        ctx.current_module().append(code).export(type_ident);

        self.render_common_impls(ctx);
    }
}

/* UnionTypeVariant */

impl UnionTypeVariant<'_> {
    fn render_variant_serde_quick_xml(
        &self,
        ctx: &Context<'_, '_>,
        options: SerdeOptions,
    ) -> TokenStream {
        let serde_attribute = SerdeAttribute::new(&self.extra_attributes).with_field(
            ctx,
            options,
            self.serde_field(),
        );
        let Self {
            target_type,
            variant_ident,
            extra_attributes,
            ..
        } = self;

        let target_type = ctx.resolve_type_for_module(target_type);

        quote! {
            #( #[#extra_attributes] )*
            #variant_ident ( #serde_attribute #target_type ),
        }
    }
}

/* DynamicData */

impl DynamicData<'_> {
    fn render_type_serde_quick_xml(&self, ctx: &mut Context<'_, '_>) {
        let Self {
            type_ident,
            trait_ident,
            sub_traits,
            ..
        } = self;

        let docs = ctx.render_type_docs();
        let derive = get_derive(ctx, []);
        let trait_impls = render_trait_impls(type_ident, &[]);
        let dyn_traits = sub_traits.as_ref().map_or_else(
            || get_dyn_type_traits(ctx),
            |traits| format_traits(traits.iter().map(|x| ctx.resolve_type_for_module(x))),
        );
        let extra_attributes = &ctx.data.extra_attributes;

        let box_ = ctx.resolve_build_in("::alloc::boxed::Box");

        let code = quote! {
            #docs
            #derive
            #( #[#extra_attributes] )*
            pub struct #type_ident(pub #box_<dyn #trait_ident>);

            pub trait #trait_ident: #dyn_traits { }

            #( #trait_impls )*
        };

        ctx.current_module()
            .append(code)
            .export(type_ident)
            .export(trait_ident);
    }
}

/* ReferenceData */

impl ReferenceData<'_> {
    fn render_type_serde_quick_xml(&self, ctx: &mut Context<'_, '_>, options: SerdeOptions) {
        let serde_attribute =
            SerdeAttribute::new(&[]).with_field(ctx, options, self.serde_field(options));
        let Self {
            mode,
            occurs,
            type_ident,
            target_type,
            trait_impls,
            ..
        } = self;

        let docs = ctx.render_type_docs();
        let target_type = ctx.resolve_type_for_module(target_type);

        let code = match mode {
            TypedefMode::Auto => crate::unreachable!(),
            TypedefMode::Typedef => {
                let target_type = occurs.make_type(ctx, &target_type, false);

                quote! {
                    #docs
                    pub type #type_ident = #target_type;
                }
            }
            TypedefMode::NewType => {
                let target_type = occurs.make_type(ctx, &target_type, false);
                let extra_derive =
                    matches!(occurs, Occurs::Optional | Occurs::DynamicList).then_some("Default");
                let derive = get_derive(ctx, extra_derive);
                let trait_impls = render_trait_impls(type_ident, trait_impls);
                let extra_attributes = &ctx.data.extra_attributes;

                quote! {
                    #docs
                    #derive
                    #( #[#extra_attributes] )*
                    pub struct #type_ident(#serde_attribute pub #target_type);

                    #( #trait_impls )*
                }
            }
        };

        ctx.current_module().append(code).export(type_ident);
    }
}

/* EnumerationData */

impl EnumerationData<'_> {
    fn render_type_serde_quick_xml(&self, ctx: &mut Context<'_, '_>, options: SerdeOptions) {
        let Self {
            type_ident,
            variants,
            trait_impls,
            ..
        } = self;

        let docs = ctx.render_type_docs();
        let derive = get_derive(ctx, []);
        let trait_impls = render_trait_impls(type_ident, trait_impls);
        let extra_attributes = &ctx.data.extra_attributes;

        let variants = variants
            .iter()
            .map(|d| d.render_variant_serde_quick_xml(ctx, options))
            .collect::<Vec<_>>();

        let code = quote! {
            #docs
            #derive
            #( #[#extra_attributes] )*
            pub enum #type_ident {
                #( #variants )*
            }

            #( #trait_impls )*
        };

        ctx.current_module().append(code).export(type_ident);

        self.render_common_impls(ctx);
    }
}

impl EnumerationDataVariant<'_> {
    fn render_variant_serde_quick_xml(
        &self,
        ctx: &Context<'_, '_>,
        options: SerdeOptions,
    ) -> TokenStream {
        let serde_attribute = SerdeAttribute::new(&self.extra_attributes).with_field(
            ctx,
            options,
            self.serde_field(),
        );
        let Self {
            s_name,
            meta,
            variant_ident,
            target_type,
            extra_attributes,
            ..
        } = self;

        let docs = ctx.render_docs(RendererFlags::RENDER_VARIANT_DOCS, &meta.documentation[..]);

        let serde = if meta.type_.is_some() {
            quote!(#[serde(other)])
        } else {
            quote!(#[serde(rename = #s_name)])
        };

        let target_type = target_type.as_ref().map(|target_type| {
            let target_type = ctx.resolve_type_for_module(target_type);

            quote!((#serde_attribute #target_type))
        });

        quote! {
            #docs
            #serde
            #( #[#extra_attributes] )*
            #variant_ident #target_type,
        }
    }
}

impl SimpleData<'_> {
    fn render_type_serde_quick_xml(&self, ctx: &mut Context<'_, '_>, options: SerdeOptions) {
        let serde_attribute = SerdeAttribute::new(&[]).with_field(ctx, options, self.serde_field());
        let Self {
            occurs,
            type_ident,
            target_type,
            trait_impls,
            ..
        } = self;

        let docs = ctx.render_type_docs();
        let target_type = ctx.resolve_type_for_module(target_type);
        let target_type = occurs.make_type(ctx, &target_type, false);
        let extra_attributes = &ctx.data.extra_attributes;

        let derive = get_derive(ctx, []);
        let trait_impls = render_trait_impls(type_ident, trait_impls);

        let code = quote! {
            #docs
            #derive
            #( #[#extra_attributes] )*
            pub struct #type_ident(#serde_attribute pub #target_type);

            #( #trait_impls )*
        };

        ctx.current_module().append(code).export(type_ident);

        self.render_common_impls(ctx);
    }
}

/* ComplexData */

impl ComplexData<'_> {
    fn render_type_serde_quick_xml(&self, ctx: &mut Context<'_, '_>, options: SerdeOptions) {
        match self {
            Self::Enum {
                type_,
                content_type,
            } => {
                type_.render_type_serde_quick_xml(ctx, options);

                if let Some(content_type) = content_type {
                    content_type.render_type_serde_quick_xml(ctx, options);
                }
            }
            Self::Struct {
                type_,
                content_type,
            } => {
                type_.render_type_serde_quick_xml(ctx, options);

                if let Some(content_type) = content_type {
                    content_type.render_type_serde_quick_xml(ctx, options);
                }
            }
        }
    }
}

impl ComplexDataEnum<'_> {
    fn render_type_serde_quick_xml(&self, ctx: &mut Context<'_, '_>, options: SerdeOptions) {
        let docs = ctx.render_type_docs();
        let derive = get_derive(ctx, []);
        let type_ident = &self.type_ident;
        let trait_impls = render_trait_impls(type_ident, &self.trait_impls);
        let extra_attributes = &ctx.data.extra_attributes;

        let variants = self
            .elements
            .iter()
            .map(|x| x.render_variant_serde_quick_xml(ctx, options));

        let code = quote! {
            #docs
            #derive
            #( #[#extra_attributes] )*
            pub enum #type_ident {
                #( #variants )*
            }

            #( #trait_impls )*
        };

        ctx.current_module().append(code).export(type_ident);
    }
}

impl ComplexDataStruct<'_> {
    fn render_type_serde_quick_xml(&self, ctx: &mut Context<'_, '_>, options: SerdeOptions) {
        let docs = ctx.render_type_docs();
        let derive = get_derive(ctx, []);
        let type_ident = &self.type_ident;
        let trait_impls = render_trait_impls(type_ident, &self.trait_impls);
        let extra_attributes = &ctx.data.extra_attributes;

        let attributes = self
            .attributes
            .iter()
            .map(|x| x.render_field_serde_quick_xml(ctx, type_ident, options));
        let mut deserializers = TokenStream::new();
        let fields = self
            .elements()
            .iter()
            .map(|x| x.render_field_serde_quick_xml(ctx, type_ident, options, &mut deserializers));
        let content = self
            .content()
            .as_ref()
            .and_then(|x| x.render_field_serde_quick_xml(ctx, options));

        let struct_data = if self.is_unit_struct() {
            quote!(;)
        } else {
            quote! {
                {
                    #( #attributes )*
                    #( #fields )*
                    #content
                }
            }
        };

        let deserializers = (!deserializers.is_empty()).then(|| {
            quote! {
                impl #type_ident {
                    #deserializers
                }
            }
        });
        let code = quote! {
            #docs
            #derive
            #( #[#extra_attributes] )*
            pub struct #type_ident
                #struct_data

            #deserializers
            #( #trait_impls )*
        };

        ctx.current_module().append(code).export(type_ident);
    }
}

impl ComplexDataContent<'_> {
    fn render_field_serde_quick_xml(
        &self,
        ctx: &Context<'_, '_>,
        options: SerdeOptions,
    ) -> Option<TokenStream> {
        let field_ident = &self.field_ident;
        let target_type = ctx.resolve_type_for_module(&self.target_type);
        let target_type = self.occurs.make_type(ctx, &target_type, false)?;
        let extra_attributes = &self.extra_attributes;

        let name = if self.is_simple() { "$text" } else { "$value" };
        let serde_attribute = SerdeAttribute::new(&self.extra_attributes)
            .with_default(self.allow_empty_text || self.min_occurs == 0)
            .with_rename(name)
            .with_field(ctx, options, self.serde_field(options));

        Some(quote! {
            #( #[#extra_attributes] )*
            #serde_attribute
            pub #field_ident: #target_type,
        })
    }
}

impl ComplexDataAttribute<'_> {
    fn render_field_serde_quick_xml(
        &self,
        ctx: &Context<'_, '_>,
        type_ident: &Ident2,
        options: SerdeOptions,
    ) -> TokenStream {
        let Self {
            ident: field_ident,
            s_name,
            extra_attributes,
            ..
        } = self;

        let name = format!("@{s_name}");

        let target_type = ctx.resolve_type_for_module(&self.target_type);
        let target_type = if self.is_option {
            let option = ctx.resolve_build_in("::core::option::Option");

            quote!(#option<#target_type>)
        } else {
            target_type
        };

        let serde_attribute = SerdeAttribute::new(&self.extra_attributes)
            .with_default_function(self.serde_default_path(type_ident))
            .with_default(self.meta.use_ == Use::Optional)
            .with_rename(name)
            .with_field(ctx, options, self.serde_field());

        let docs = ctx.render_docs(
            RendererFlags::RENDER_ATTRIBUTE_DOCS,
            &self.meta.documentation[..],
        );

        quote! {
            #docs
            #( #[#extra_attributes] )*
            #serde_attribute
            pub #field_ident: #target_type,
        }
    }
}

impl ComplexDataElement<'_> {
    fn render_field_serde_quick_xml(
        &self,
        ctx: &Context<'_, '_>,
        type_ident: &Ident2,
        options: SerdeOptions,
        deserializers: &mut TokenStream,
    ) -> TokenStream {
        let Self {
            s_name,
            field_ident,
            extra_attributes,
            ..
        } = self;

        let name = if self.meta().is_text() {
            "$text"
        } else {
            s_name
        };

        let target_type = ctx.resolve_type_for_module(&self.target_type);
        let target_type = self
            .occurs
            .make_type(ctx, &target_type, self.need_indirection)
            .unwrap();

        let docs = ctx.render_docs(
            RendererFlags::RENDER_ELEMENT_DOCS,
            &self.meta().documentation[..],
        );

        let field = self.serde_field(options);
        let mut serde_attribute = SerdeAttribute::new(&self.extra_attributes)
            .with_default(matches!(
                self.occurs,
                Occurs::Optional | Occurs::DynamicList
            ))
            .with_rename(name);

        if !self.meta().is_text() && field.is_enum_list(ctx, options) {
            serde_attribute = serde_attribute.with_deserializer(|| {
                let method = format_ident!("__deserialize_{}", field_ident);
                deserializers.extend(self.render_enum_list_deserializer(
                    ctx,
                    options,
                    &method,
                    &target_type,
                ));
                format!("{type_ident}::{method}")
            });
        }
        let serde_attribute = serde_attribute.with_field(ctx, options, field);

        quote! {
            #docs
            #( #[#extra_attributes] )*
            #serde_attribute
            pub #field_ident: #target_type,
        }
    }

    // In a sequence quick-xml uses the tag as the enum discriminant.
    // Read the text first, then let Serde apply the enum's renames.
    fn render_enum_list_deserializer(
        &self,
        ctx: &Context<'_, '_>,
        options: SerdeOptions,
        method: &Ident2,
        target_type: &TokenStream,
    ) -> TokenStream {
        let alloc = &ctx.alloc_crate;
        let deserialize = match self.occurs {
            Occurs::StaticList(n) if n > 32 && options.large_arrays => {
                quote!(::serde_with::As::<[::serde_with::Same; #n]>::deserialize)
            }
            _ => quote!(::serde::Deserialize::deserialize),
        };
        quote! {
            fn #method<'de, __D: ::serde::Deserializer<'de>>(
                deserializer: __D,
            ) -> ::core::result::Result<#target_type, __D::Error> {
                if !deserializer.is_human_readable() {
                    return #deserialize(deserializer);
                }
                let values = <::#alloc::vec::Vec<::#alloc::string::String> as ::serde::Deserialize>::deserialize(deserializer)?;
                #deserialize(::serde::de::IntoDeserializer::into_deserializer(values))
            }
        }
    }

    fn render_variant_serde_quick_xml(
        &self,
        ctx: &Context<'_, '_>,
        options: SerdeOptions,
    ) -> TokenStream {
        let serde_attribute = SerdeAttribute::new(&self.extra_attributes).with_field(
            ctx,
            options,
            self.serde_field(options).as_payload(),
        );
        let Self {
            s_name,
            variant_ident,
            extra_attributes,
            ..
        } = self;

        let name = if self.meta().is_text() {
            "$text"
        } else {
            s_name
        };

        let target_type = ctx.resolve_type_for_module(&self.target_type);
        let target_type = self
            .occurs
            .make_type(ctx, &target_type, self.need_indirection);

        let docs = ctx.render_docs(
            RendererFlags::RENDER_ELEMENT_DOCS,
            &self.meta().documentation[..],
        );

        quote! {
            #docs
            #( #[#extra_attributes] )*
            #[serde(rename = #name)]
            #variant_ident(#serde_attribute #target_type),
        }
    }
}
