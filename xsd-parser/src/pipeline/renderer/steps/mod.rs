mod content_helper;
mod defaults;
mod enum_const;
mod namespace_const;
mod polymorphic_from;
mod prefix_const;
mod quick_xml;
mod serde;
mod types;
mod with_namespace_trait;

use std::collections::HashSet;
use std::ops::Bound;
use std::str::FromStr;

use proc_macro2::{Ident as Ident2, Literal, TokenStream};
use quote::{quote, ToTokens};

use crate::config::RendererFlags;
use crate::models::{
    code::IdentPath,
    data::{ConfigValue, ConstrainsData, EnumerationData, Occurs, SimpleData, UnionData},
    meta::{BuildInMeta, MetaTypeVariant, WhiteSpace},
};

use super::Context;

pub use self::content_helper::ContentHelpersRenderStep;
pub use self::defaults::DefaultsRenderStep;
pub use self::enum_const::EnumConstantsRenderStep;
pub use self::namespace_const::NamespaceConstantsRenderStep;
pub use self::polymorphic_from::PolymorphicFromRenderStep;
pub use self::prefix_const::PrefixConstantsRenderStep;
pub use self::quick_xml::{
    NamespaceSerialization, QuickXmlCollectNamespacesRenderStep, QuickXmlDeserializeRenderStep,
    QuickXmlSerializeRenderStep,
};
pub use self::serde::{
    SerdeQuickXmlTypesRenderStep, SerdeXmlRsV7TypesRenderStep, SerdeXmlRsV8TypesRenderStep,
};
pub use self::types::TypesRenderStep;
pub use self::with_namespace_trait::WithNamespaceTraitRenderStep;

impl Context<'_, '_> {
    /// Render the current type's schema documentation as `#[doc = "..."]` attributes.
    ///
    /// Returns `None` when [`RendererFlags::RENDER_TYPE_DOCS`] is disabled.
    /// Uses the same formatting as [`render_docs`](Self::render_docs), allowing
    /// custom render steps to share the built-in renderers' documentation handling.
    pub fn render_type_docs(&self) -> Option<TokenStream> {
        self.render_docs(
            RendererFlags::RENDER_TYPE_DOCS,
            &self.data.documentation[..],
        )
    }

    /// Render documentation entries as `#[doc = "..."]` attributes.
    ///
    /// Each entry is split into lines, trailing whitespace is removed, and a
    /// blank documentation line separates consecutive entries. Leading whitespace
    /// is preserved. Returns `None` when none of `flags` are enabled. With enabled
    /// flags and no entries, returns `Some` containing an empty token stream.
    ///
    /// Custom render steps can use the appropriate documentation flag for their
    /// output, for example [`RendererFlags::RENDER_ELEMENT_DOCS`] for field docs.
    pub fn render_docs(&self, flags: RendererFlags, docs: &[String]) -> Option<TokenStream> {
        self.check_renderer_flags(flags).then(|| {
            // Separate the single documentation entries by an empty line, so they
            // are rendered as separate paragraphs.
            let docs = docs
                .iter()
                .enumerate()
                .flat_map(|(i, s)| (i > 0).then_some("").into_iter().chain(s.split('\n')));
            let docs = docs.map(|s| {
                let s = s.trim_end();

                quote!(#[doc = #s])
            });

            quote!(#( #docs )*)
        })
    }
}

impl EnumerationData<'_> {
    fn render_common_impls(&self, ctx: &mut Context<'_, '_>) {
        let Self {
            constrains,
            type_ident,
            ..
        } = self;

        if let Some(validate_str) = constrains.render_fn_validate_str(ctx) {
            let code = quote! {
                impl #type_ident {
                    #validate_str
                }
            };

            ctx.current_module().append(code);
        }
    }
}

impl UnionData<'_> {
    fn render_common_impls(&self, ctx: &mut Context<'_, '_>) {
        let Self {
            constrains,
            type_ident,
            ..
        } = self;

        if let Some(validate_str) = constrains.render_fn_validate_str(ctx) {
            let code = quote! {
                impl #type_ident {
                    #validate_str
                }
            };

            ctx.current_module().append(code);
        }
    }
}

impl SimpleData<'_> {
    #[allow(clippy::too_many_lines)]
    fn render_common_impls(&self, ctx: &mut Context<'_, '_>) {
        let Self {
            occurs,
            constrains,
            type_ident,
            target_type,
            ..
        } = self;

        let target_type = ctx.resolve_type_for_module(target_type);
        let target_type = occurs.make_type(ctx, &target_type, false).unwrap();

        let validate_str = constrains.render_fn_validate_str(ctx);
        let validate_value = constrains.render_fn_validate_value(ctx, &target_type);
        let is_single_string = self.is_single_string(ctx, false);
        let normalize_whitespace = match ctx.data.meta.whitespace {
            WhiteSpace::Preserve => None,
            WhiteSpace::Replace => Some("::xsd_parser_types::quick_xml::whitespace_replace"),
            WhiteSpace::Collapse => Some("::xsd_parser_types::quick_xml::whitespace_collapse"),
        }
        .filter(|_| self.is_single_string(ctx, true))
        .map(|path| {
            let normalize = ctx.resolve_ident_path(path);

            quote! { let inner = #normalize(&inner); }
        });
        let call_validate_str = (validate_str.is_some() && is_single_string)
            .then(|| quote! { Self::validate_str(&inner)?; });
        let call_validate_value = validate_value
            .as_ref()
            .map(|_| quote! { Self::validate_value(&inner)?; });

        let from = ctx.resolve_build_in("::core::convert::From");
        let result = ctx.resolve_build_in("::core::result::Result");
        let try_from = ctx.resolve_build_in("::core::convert::TryFrom");
        let deref = ctx.resolve_ident_path("::core::ops::Deref");
        let validate_error = ctx.resolve_ident_path("::xsd_parser_types::quick_xml::ValidateError");

        let code = quote! {
            impl #type_ident {
                pub fn new(inner: #target_type) -> #result<Self, #validate_error> {
                    #normalize_whitespace
                    #call_validate_str
                    #call_validate_value

                    Ok(Self(inner))
                }

                #[must_use]
                pub fn into_inner(self) -> #target_type {
                    self.0
                }

                #validate_str
                #validate_value
            }

            impl #from<#type_ident> for #target_type {
                fn from(value: #type_ident) -> #target_type {
                    value.0
                }
            }

            impl #try_from<#target_type> for #type_ident {
                type Error = #validate_error;

                fn try_from(value: #target_type) -> #result<Self, #validate_error> {
                    Self::new(value)
                }
            }

            impl #deref for #type_ident {
                type Target = #target_type;

                fn deref(&self) -> &Self::Target {
                    &self.0
                }
            }
        };

        ctx.current_module().append(code);
    }

    /// Returns `true` if the value is a single string, so `new` can check the string facets.
    ///
    /// `Token` and `NormalizedString` normalize the whitespace by themselves,
    /// `build_in_only` excludes them.
    fn is_single_string(&self, ctx: &Context<'_, '_>, build_in_only: bool) -> bool {
        let base = ctx.types.meta.types.get_resolved_type(&self.meta.base);

        self.occurs == Occurs::Single
            && match base.map(|x| &x.variant) {
                Some(MetaTypeVariant::BuildIn(BuildInMeta::String)) => true,
                Some(MetaTypeVariant::Custom(x)) if !build_in_only => matches!(
                    x.include(),
                    Some(
                        "::xsd_parser_types::xml::Token"
                            | "::xsd_parser_types::xml::NormalizedString"
                    )
                ),
                _ => false,
            }
    }

    /// Returns `true` if `new` normalizes or checks the value.
    fn new_validates(&self, ctx: &Context<'_, '_>) -> bool {
        self.constrains.meta.need_value_validation()
            || (self.constrains.meta.need_string_validation() && self.is_single_string(ctx, false))
            || (ctx.data.meta.whitespace != WhiteSpace::Preserve
                && self.is_single_string(ctx, true))
    }
}

impl ConstrainsData<'_> {
    fn render_fn_validate_str(&self, ctx: &Context<'_, '_>) -> Option<TokenStream> {
        self.meta.need_string_validation().then(|| {
            let validate_pattern = self.render_validate_pattern(ctx);
            let validate_total_digits = self.render_validate_total_digits(ctx);
            let validate_fraction_digits = self.render_validate_fraction_digits(ctx);

            let result = ctx.resolve_build_in("::core::result::Result");

            let validate_error =
                ctx.resolve_ident_path("::xsd_parser_types::quick_xml::ValidateError");

            quote! {
                pub fn validate_str(s: &str) -> #result<(), #validate_error> {
                    #validate_pattern
                    #validate_total_digits
                    #validate_fraction_digits

                    Ok(())
                }
            }
        })
    }

    fn render_fn_validate_value(
        &self,
        ctx: &Context<'_, '_>,
        target_type: &TokenStream,
    ) -> Option<TokenStream> {
        self.meta.need_value_validation().then(|| {
            let validate_range_start = self.render_validate_range_start(ctx);
            let validate_range_end = self.render_validate_range_end(ctx);
            let validate_min_length = self.render_validate_min_length(ctx);
            let validate_max_length = self.render_validate_max_length(ctx);

            let result = ctx.resolve_build_in("::core::result::Result");

            let validate_error =
                ctx.resolve_ident_path("::xsd_parser_types::quick_xml::ValidateError");

            quote! {
                pub fn validate_value(value: &#target_type) -> #result<(), #validate_error> {
                    #validate_range_start
                    #validate_range_end
                    #validate_min_length
                    #validate_max_length

                    Ok(())
                }
            }
        })
    }

    fn render_validate_pattern(&self, ctx: &Context<'_, '_>) -> Option<TokenStream> {
        if self.meta.patterns.is_empty() {
            return None;
        }

        let str_ = ctx.resolve_build_in("::core::primitive::str");
        let regex = ctx.resolve_ident_path("::regex::Regex");
        let lazy_lock = ctx.resolve_ident_path("::std::sync::LazyLock");
        let validate_error = ctx.resolve_ident_path("::xsd_parser_types::quick_xml::ValidateError");

        let blocks = self.meta.patterns.iter().map(|group| {
            let sz = group.len();
            let patterns = group.iter().map(|x| {
                let pa = Literal::string(x);

                // Make sure the pattern is anchored, otherwise it would be possible to match only a part of the string
                let rx = Literal::string(&format!("^(?:{})$", x));

                quote!((#pa, #regex::new(#rx).unwrap()))
            });

            quote! {
                static PATTERNS: #lazy_lock<[(&#str_, #regex); #sz]> = #lazy_lock::new(|| [ #( #patterns ),* ]);

                if !PATTERNS.iter().any(|(_, regex)| regex.is_match(s)) {
                    return Err(#validate_error::Pattern(PATTERNS[0usize].0));
                }
            }
        });

        // Every group needs its own `PATTERNS` static, so they get a scope of their own
        if self.meta.patterns.len() == 1 {
            Some(quote!( #( #blocks )* ))
        } else {
            Some(quote!( #( { #blocks } )* ))
        }
    }

    fn render_validate_total_digits(&self, ctx: &Context<'_, '_>) -> Option<TokenStream> {
        self.meta.total_digits.map(|x| {
            let total_digits =
                ctx.resolve_ident_path("::xsd_parser_types::quick_xml::total_digits");

            quote! {
                #total_digits(s, #x)?;
            }
        })
    }

    fn render_validate_fraction_digits(&self, ctx: &Context<'_, '_>) -> Option<TokenStream> {
        self.meta.fraction_digits.map(|x| {
            let fraction_digits =
                ctx.resolve_ident_path("::xsd_parser_types::quick_xml::fraction_digits");

            quote! {
                #fraction_digits(s, #x)?;
            }
        })
    }

    fn render_validate_min_length(&self, ctx: &Context<'_, '_>) -> Option<TokenStream> {
        self.meta.min_length.as_ref().and_then(|x| {
            if *x == 0 {
                return None;
            }

            let check = if *x == 1 {
                quote!(value.is_empty())
            } else {
                quote!(value.len() < #x)
            };

            let validate_error =
                ctx.resolve_ident_path("::xsd_parser_types::quick_xml::ValidateError");

            Some(quote! {
                if #check {
                    return Err(#validate_error::MinLength(#x));
                }
            })
        })
    }

    fn render_validate_max_length(&self, ctx: &Context<'_, '_>) -> Option<TokenStream> {
        self.meta.max_length.as_ref().map(|x| {
            let check = if *x == 0 {
                quote!(!value.is_empty())
            } else {
                quote!(value.len() > #x)
            };

            let validate_error =
                ctx.resolve_ident_path("::xsd_parser_types::quick_xml::ValidateError");

            quote! {
                if #check {
                    return Err(#validate_error::MaxLength(#x));
                }
            }
        })
    }

    fn render_validate_range_start(&self, ctx: &Context<'_, '_>) -> Option<TokenStream> {
        match &self.range.start {
            Bound::Unbounded => None,
            Bound::Included(x) => {
                let Bound::Included(val) = &self.meta.range.start else {
                    unreachable!();
                };

                let x = x.render(ctx);
                let validate_error =
                    ctx.resolve_ident_path("::xsd_parser_types::quick_xml::ValidateError");

                Some(quote! {
                    if *value < #x {
                        return Err(#validate_error::LessThan(#val));
                    }
                })
            }
            Bound::Excluded(x) => {
                let Bound::Excluded(val) = &self.meta.range.start else {
                    unreachable!();
                };

                let x = x.render(ctx);
                let validate_error =
                    ctx.resolve_ident_path("::xsd_parser_types::quick_xml::ValidateError");

                Some(quote! {
                    if *value <= #x {
                        return Err(#validate_error::LessEqualThan(#val));
                    }
                })
            }
        }
    }

    fn render_validate_range_end(&self, ctx: &Context<'_, '_>) -> Option<TokenStream> {
        match &self.range.end {
            Bound::Unbounded => None,
            Bound::Included(x) => {
                let Bound::Included(val) = &self.meta.range.end else {
                    unreachable!();
                };

                let x = x.render(ctx);
                let validate_error =
                    ctx.resolve_ident_path("::xsd_parser_types::quick_xml::ValidateError");

                Some(quote! {
                    if *value > #x {
                        return Err(#validate_error::GraterThan(#val));
                    }
                })
            }
            Bound::Excluded(x) => {
                let Bound::Excluded(val) = &self.meta.range.end else {
                    unreachable!();
                };

                let x = x.render(ctx);
                let validate_error =
                    ctx.resolve_ident_path("::xsd_parser_types::quick_xml::ValidateError");

                Some(quote! {
                    if *value >= #x {
                        return Err(#validate_error::GraterEqualThan(#val));
                    }
                })
            }
        }
    }
}

fn get_derive<I>(ctx: &Context<'_, '_>, extra: I) -> TokenStream
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    let extra = extra
        .into_iter()
        .map(|x| IdentPath::from_str(x.as_ref()).expect("Invalid identifier path"));
    let types = ctx.derive.iter().cloned().chain(extra);

    let types = match &ctx.data.derive {
        ConfigValue::Default => types.collect::<HashSet<_>>(),
        ConfigValue::Extend(extra) => types.chain(extra.iter().cloned()).collect::<HashSet<_>>(),
        ConfigValue::Overwrite(types) => types.iter().cloned().collect::<HashSet<_>>(),
    };
    let mut types = types.into_iter().collect::<Vec<_>>();
    types.sort();

    if types.is_empty() {
        quote! {}
    } else {
        quote! {
            #[derive( #( #types ),* )]
        }
    }
}

fn get_dyn_type_traits<'a, I>(ctx: &'a Context<'_, '_>, extra: I) -> TokenStream
where
    I: IntoIterator<Item = &'a IdentPath>,
{
    format_traits(ctx.dyn_type_traits.iter().chain(extra).map(|ident| {
        let ident = ctx.resolve_ident_path(&ident.to_string());

        quote!(#ident)
    }))
}

fn format_traits<I>(iter: I) -> TokenStream
where
    I: IntoIterator,
    I::Item: ToTokens,
{
    let parts = iter
        .into_iter()
        .enumerate()
        .map(|(i, x)| if i == 0 { quote!(#x) } else { quote!(+ #x) });

    quote! {
        #( #parts )*
    }
}

fn render_trait_impls<'a>(
    type_ident: &'a Ident2,
    trait_idents: &'a [TokenStream],
) -> impl Iterator<Item = TokenStream> + 'a {
    trait_idents.iter().map(move |trait_ident| {
        quote! {
            impl #trait_ident for #type_ident { }
        }
    })
}
