use std::any::{Any, TypeId};
use std::fmt::Debug;

use bitflags::bitflags;

use xsd_parser_runtime::misc::Namespace;

use crate::models::code::IdentPath;
use crate::pipeline::renderer::{
    NamespaceSerialization, RenderStep as RenderStepTrait, RenderStepType,
};

/// Configuration for the actual code rendering.
#[derive(Debug)]
pub struct RendererConfig {
    /// List of renderers to use for code rendering.
    pub steps: Vec<Box<dyn RenderStepConfig>>,

    /// Additional flags to control the renderer.
    pub flags: RendererFlags,

    /// Sets the traits the generated types should derive from.
    ///
    /// See [`derive`](crate::Renderer::derive) for more details.
    pub derive: Option<Vec<String>>,

    /// Name of the `alloc` crate that is used for the generated code.
    pub alloc: String,

    /// Set the traits that should be implemented by dynamic types.
    ///
    /// See [`dyn_type_traits`](crate::Renderer::dyn_type_traits) for more details.
    pub dyn_type_traits: Option<Vec<String>>,

    /// Name of the `xsd-parser-runtime` crate that is used for the generated code.
    pub xsd_parser_runtime: String,
}

impl Default for RendererConfig {
    fn default() -> Self {
        Self {
            steps: vec![Box::new(RenderStep::Types)],
            flags: RendererFlags::empty(),
            derive: None,
            alloc: "std".into(),
            dyn_type_traits: None,
            xsd_parser_runtime: "xsd_parser_runtime".into(),
        }
    }
}

impl Clone for RendererConfig {
    fn clone(&self) -> Self {
        Self {
            steps: self.steps.iter().map(|x| x.boxed_clone()).collect(),
            flags: self.flags,
            derive: self.derive.clone(),
            alloc: self.alloc.clone(),
            dyn_type_traits: self.dyn_type_traits.clone(),
            xsd_parser_runtime: self.xsd_parser_runtime.clone(),
        }
    }
}

bitflags! {
    /// Different flags that control what code the [`Renderer`](super::Renderer)
    /// is generating.
    #[derive(Debug, Clone, Copy)]
    pub struct RendererFlags: u32 {
        /// None of the features are enabled.
        ///
        /// # Examples
        ///
        /// Consider the following XML schema:
        /// ```xml
        #[doc = include_str!("../../tests/renderer/renderer_flags/schema.xsd")]
        /// ```
        ///
        /// Setting none of the flags will result in the following code:
        /// ```rust
        #[doc = include_str!("../../tests/renderer/renderer_flags/expected/empty.rs")]
        /// ```
        const NONE = 0;

        /// The renderer adds documentation to the rendered code if a
        /// `xs:documentation` element was placed in the schema.
        ///
        /// # Examples
        ///
        /// Consider the following XML schema:
        /// ```xml
        #[doc = include_str!("../../tests/renderer/renderer_flags/schema_with_docs.xsd")]
        /// ```
        ///
        /// Enable the `RENDER_DOCS` feature only will result in the following code:
        /// ```rust
        #[doc = include_str!("../../tests/renderer/renderer_flags/expected/render_docs.rs")]
        /// ```
        const RENDER_DOCS = Self::RENDER_TYPE_DOCS.bits()
            | Self::RENDER_ELEMENT_DOCS.bits()
            | Self::RENDER_ATTRIBUTE_DOCS.bits()
            | Self::RENDER_VARIANT_DOCS.bits();

        /// The renderer adds documentation to the rendered types if a
        /// `xs:documentation` element was placed in the schema.
        ///
        /// See [`RENDER_DOCS`](Self::RENDER_DOCS) for details.
        const RENDER_TYPE_DOCS = 1 << 0;

        /// The renderer adds documentation to the rendered elements if a
        /// `xs:documentation` element was placed in the schema.
        ///
        /// See [`RENDER_DOCS`](Self::RENDER_DOCS) for details.
        const RENDER_ELEMENT_DOCS = 1 << 1;

        /// The renderer adds documentation to the rendered attributes if a
        /// `xs:documentation` element was placed in the schema.
        ///
        /// See [`RENDER_DOCS`](Self::RENDER_DOCS) for details.
        const RENDER_ATTRIBUTE_DOCS = 1 << 2;

        /// The renderer adds documentation to the rendered enum variants for
        /// `xs:enumeration` types if a `xs:documentation` element was placed
        /// in the schema.
        ///
        /// See [`RENDER_DOCS`](Self::RENDER_DOCS) for details.
        const RENDER_VARIANT_DOCS = 1 << 3;
    }
}

/// Configuration for the [`RenderSteps`](crate::pipeline::renderer::RenderStep)s
/// the [`Renderer`](crate::Renderer) should use for rendering the code.
///
/// <div class="warning">
/// *Caution*
/// Some render steps are incompatible to each other (e.g. only
/// one `TypesXXX` step should be used, because they render the general type
/// structure). While other render steps depend on each other (e.g. `QuickXmlXXX`
/// depends on `Types` and `NamespaceConstants`).
/// </div>
#[derive(Debug, Clone)]
pub enum RenderStep {
    /// Step to render the pure types.
    Types,

    /// Step to render the types with `serde-xml-rs` support.
    TypesSerdeXmlRs {
        /// Version of `serde-xml-rs` to render the code for.
        version: SerdeXmlRsVersion,

        /// Adapt arrays longer than 32 elements. Disabled by default.
        /// Requires `serde_with` with `std` or `alloc` in the generated-code crate.
        large_arrays: bool,

        /// Skip serializing named fields containing `None`. Disabled by default.
        skip_none: bool,

        /// Skip serializing named fields containing empty vectors. Disabled by default.
        skip_empty_vecs: bool,
    },

    /// Step to render the types with `quick_xml` serde support.
    TypesSerdeQuickXml {
        /// Adapt arrays longer than 32 elements. Disabled by default.
        /// Requires `serde_with` with `std` or `alloc` in the generated-code crate.
        large_arrays: bool,

        /// Skip serializing named fields containing `None`. Disabled by default.
        skip_none: bool,

        /// Skip serializing named fields containing empty vectors. Disabled by default.
        skip_empty_vecs: bool,
    },

    /// Renderer to render associated methods that return the default values
    /// of the different fields of a struct.
    Defaults,

    /// Generate `From<Concrete>` implementations for polymorphic choice enums.
    ///
    /// Enable [`OptimizerFlags::CONVERT_DYNAMIC_TO_CHOICE`](super::OptimizerFlags::CONVERT_DYNAMIC_TO_CHOICE)
    /// to represent dynamic types as choices. Each unambiguous, single-value
    /// variant gets a conversion from its concrete payload, allocating a box
    /// when the generator requires indirection. With unflattened content,
    /// the implementations belong to the content enum.
    ///
    /// Payload types shared by multiple variants are skipped because a value
    /// alone cannot select an XML element name. The comparison conservatively
    /// ignores module qualifiers, so same-named payload types may require
    /// explicit variant construction even when their Rust types differ.
    /// Generic arguments and nullable wrappers remain distinct.
    ///
    /// Aliases defined in external Rust code cannot be detected. For example,
    /// a custom `Text` with `type Text = String` alongside a `String` variant
    /// can produce conflicting `From` implementations (E0119). Use a newtype
    /// instead, or omit this step.
    ///
    /// This step is independent of the type and serialization renderers.
    /// Ordinary `xs:choice` enums and dynamic trait objects are unaffected.
    /// Not included in the default pipeline.
    ///
    /// ```rust
    /// use xsd_parser::{Config, config::{OptimizerFlags, RenderStep}};
    ///
    /// let config = Config::default()
    ///     .with_optimizer_flags(OptimizerFlags::CONVERT_DYNAMIC_TO_CHOICE)
    ///     .with_render_step(RenderStep::PolymorphicFrom);
    /// ```
    PolymorphicFrom,

    /// Renderer to add constants for the namespaces to the generated code.
    NamespaceConstants,

    /// Renderer to add constants for each variant of an enumeration using its simple base type.
    EnumConstants,

    /// Renderer to add constants for the namespace prefixes to the generated code.
    PrefixConstants,

    /// Renderer that adds the [`WithNamespace`](xsd_parser_runtime::WithNamespace) trait to
    /// the generated types.
    WithNamespaceTrait,

    /// Renderer that renders code for the `quick_xml` serializer of the
    /// different types.
    QuickXmlSerialize {
        /// Whether to add namespaces to the root element during serialization or not.
        namespaces: NamespaceSerialization,

        /// Default namespace to use for the serialization.
        default_namespace: Option<Namespace>,
    },

    /// Renderer that renders code for the `quick_xml` deserializer of the
    /// different types.
    QuickXmlDeserialize {
        /// Whether to box the deserializer or not.
        ///
        /// For more details have a look at [`QuickXmlDeserializeRenderer::boxed_deserializer`](crate::pipeline::renderer::QuickXmlDeserializeRenderStep::boxed_deserializer).
        boxed_deserializer: bool,

        /// Whether to skip unknown child elements or not.
        ///
        /// For more details have a look at [`QuickXmlDeserializeRenderer::skip_unknown_elements`](crate::pipeline::renderer::QuickXmlDeserializeRenderStep::skip_unknown_elements).
        skip_unknown_elements: bool,
    },

    /// Renderer that renders the [`CollectNamespaces`](xsd_parser_runtime::quick_xml::CollectNamespaces)
    /// trait for each generated type.
    ///
    /// This step is required when using [`NamespaceSerialization::Dynamic`] so
    /// that the serializer can discover which XML namespaces are actually needed
    /// at runtime before writing the root start element.
    QuickXmlCollectNamespaces,

    /// Renderer that generates ergonomic helper accessors for flattened struct content.
    ///
    /// This targets the pattern:
    /// `pub struct Foo { pub content: Vec<FooContent>, ... }`
    /// `pub enum FooContent { PrivateNote(String), ... }`
    /// and generates:
    /// `impl Foo {`
    /// `  pub fn private_note(&self) -> Option<&String> { ... }`
    /// `}`
    ContentHelpers,
}

/// Helper trait to deal with custom render steps.
pub trait RenderStepConfig: Debug + Any {
    /// Returns a boxed clone of the current object.
    fn boxed_clone(&self) -> Box<dyn RenderStepConfig>;

    /// Creates the actual render step and returned it as a box.
    fn into_render_step(self: Box<Self>) -> Box<dyn RenderStepTrait>;

    /// Returns the type of this render step.
    fn render_step_type(&self) -> RenderStepType {
        RenderStepType::Undefined
    }

    /// Returns `true` if `self` is mutual exclusive to `other`, `false` otherwise.
    fn is_mutual_exclusive_to(&self, other: &dyn RenderStepConfig) -> bool {
        self.type_id() == other.type_id()
            || self
                .render_step_type()
                .is_mutual_exclusive_to(other.render_step_type())
    }
}

impl<X> RenderStepConfig for X
where
    X: RenderStepTrait + Clone + Any + 'static,
{
    fn render_step_type(&self) -> RenderStepType {
        X::render_step_type(self)
    }

    fn boxed_clone(&self) -> Box<dyn RenderStepConfig> {
        Box::new(self.clone())
    }

    fn into_render_step(self: Box<Self>) -> Box<dyn RenderStepTrait> {
        self
    }
}

impl RenderStepConfig for RenderStep {
    fn render_step_type(&self) -> RenderStepType {
        match self {
            Self::Types => RenderStepType::Types,
            Self::TypesSerdeXmlRs { .. } => RenderStepType::Types,
            Self::TypesSerdeQuickXml { .. } => RenderStepType::Types,
            Self::Defaults => RenderStepType::ExtraImpls,
            Self::PolymorphicFrom => RenderStepType::ExtraImpls,
            Self::EnumConstants => RenderStepType::ExtraImpls,
            Self::PrefixConstants => RenderStepType::ExtraImpls,
            Self::NamespaceConstants => RenderStepType::ExtraImpls,
            Self::WithNamespaceTrait => RenderStepType::ExtraImpls,
            Self::QuickXmlSerialize { .. } => RenderStepType::ExtraImpls,
            Self::QuickXmlDeserialize { .. } => RenderStepType::ExtraImpls,
            Self::QuickXmlCollectNamespaces => RenderStepType::ExtraImpls,
            Self::ContentHelpers => RenderStepType::ExtraImpls,
        }
    }

    fn boxed_clone(&self) -> Box<dyn RenderStepConfig> {
        Box::new(self.clone())
    }

    fn into_render_step(self: Box<Self>) -> Box<dyn RenderStepTrait> {
        use crate::pipeline::renderer::{
            ContentHelpersRenderStep, DefaultsRenderStep, EnumConstantsRenderStep,
            NamespaceConstantsRenderStep, PolymorphicFromRenderStep, PrefixConstantsRenderStep,
            QuickXmlCollectNamespacesRenderStep, QuickXmlDeserializeRenderStep,
            QuickXmlSerializeRenderStep, SerdeQuickXmlTypesRenderStep, SerdeXmlRsV7TypesRenderStep,
            SerdeXmlRsV8TypesRenderStep, TypesRenderStep, WithNamespaceTraitRenderStep,
        };

        match *self {
            Self::Types => Box::new(TypesRenderStep),
            Self::TypesSerdeXmlRs {
                version: SerdeXmlRsVersion::Version07AndBelow,
                large_arrays,
                skip_none,
                skip_empty_vecs,
            } => Box::new(SerdeXmlRsV7TypesRenderStep {
                large_arrays,
                skip_none,
                skip_empty_vecs,
            }),
            Self::TypesSerdeXmlRs {
                version: SerdeXmlRsVersion::Version08AndAbove,
                large_arrays,
                skip_none,
                skip_empty_vecs,
            } => Box::new(SerdeXmlRsV8TypesRenderStep {
                large_arrays,
                skip_none,
                skip_empty_vecs,
            }),
            Self::TypesSerdeQuickXml {
                large_arrays,
                skip_none,
                skip_empty_vecs,
            } => Box::new(SerdeQuickXmlTypesRenderStep {
                large_arrays,
                skip_none,
                skip_empty_vecs,
            }),
            Self::Defaults => Box::new(DefaultsRenderStep),
            Self::PolymorphicFrom => Box::new(PolymorphicFromRenderStep),
            Self::EnumConstants => Box::new(EnumConstantsRenderStep),
            Self::PrefixConstants => Box::new(PrefixConstantsRenderStep::default()),
            Self::NamespaceConstants => Box::new(NamespaceConstantsRenderStep::default()),
            Self::WithNamespaceTrait => Box::new(WithNamespaceTraitRenderStep),
            Self::QuickXmlSerialize {
                namespaces,
                default_namespace,
            } => Box::new(QuickXmlSerializeRenderStep {
                namespaces,
                default_namespace,
            }),
            Self::QuickXmlDeserialize {
                boxed_deserializer,
                skip_unknown_elements,
            } => Box::new(QuickXmlDeserializeRenderStep {
                boxed_deserializer,
                skip_unknown_elements,
            }),
            Self::QuickXmlCollectNamespaces => Box::new(QuickXmlCollectNamespacesRenderStep),
            Self::ContentHelpers => Box::new(ContentHelpersRenderStep),
        }
    }

    fn is_mutual_exclusive_to(&self, other: &dyn RenderStepConfig) -> bool {
        use crate::pipeline::renderer::{
            ContentHelpersRenderStep, DefaultsRenderStep, EnumConstantsRenderStep,
            NamespaceConstantsRenderStep, PolymorphicFromRenderStep, PrefixConstantsRenderStep,
            QuickXmlCollectNamespacesRenderStep, QuickXmlDeserializeRenderStep,
            QuickXmlSerializeRenderStep, SerdeQuickXmlTypesRenderStep, SerdeXmlRsV7TypesRenderStep,
            SerdeXmlRsV8TypesRenderStep, TypesRenderStep, WithNamespaceTraitRenderStep,
        };

        if self
            .render_step_type()
            .is_mutual_exclusive_to(other.render_step_type())
        {
            return true;
        }

        let other_id = other.type_id();
        let other = (other as &dyn Any).downcast_ref::<Self>();

        match (self, other) {
            (Self::Types, Some(Self::Types)) => true,
            (Self::TypesSerdeXmlRs { .. }, Some(Self::TypesSerdeXmlRs { .. })) => true,
            (Self::TypesSerdeQuickXml { .. }, Some(Self::TypesSerdeQuickXml { .. })) => true,
            (Self::Defaults, Some(Self::Defaults)) => true,
            (Self::PolymorphicFrom, Some(Self::PolymorphicFrom)) => true,
            (Self::NamespaceConstants, Some(Self::NamespaceConstants)) => true,
            (Self::EnumConstants, Some(Self::EnumConstants)) => true,
            (Self::PrefixConstants, Some(Self::PrefixConstants)) => true,
            (Self::WithNamespaceTrait, Some(Self::WithNamespaceTrait)) => true,
            (Self::QuickXmlSerialize { .. }, Some(Self::QuickXmlSerialize { .. })) => true,
            (Self::QuickXmlDeserialize { .. }, Some(Self::QuickXmlDeserialize { .. })) => true,
            (Self::QuickXmlCollectNamespaces, Some(Self::QuickXmlCollectNamespaces)) => true,
            (Self::Types, None) => other_id == TypeId::of::<TypesRenderStep>(),
            (
                Self::TypesSerdeXmlRs {
                    version: SerdeXmlRsVersion::Version07AndBelow,
                    ..
                },
                None,
            ) => other_id == TypeId::of::<SerdeXmlRsV7TypesRenderStep>(),
            (
                Self::TypesSerdeXmlRs {
                    version: SerdeXmlRsVersion::Version08AndAbove,
                    ..
                },
                None,
            ) => other_id == TypeId::of::<SerdeXmlRsV8TypesRenderStep>(),
            (Self::TypesSerdeQuickXml { .. }, None) => {
                other_id == TypeId::of::<SerdeQuickXmlTypesRenderStep>()
            }
            (Self::Defaults, None) => other_id == TypeId::of::<DefaultsRenderStep>(),
            (Self::PolymorphicFrom, None) => other_id == TypeId::of::<PolymorphicFromRenderStep>(),
            (Self::NamespaceConstants, None) => {
                other_id == TypeId::of::<NamespaceConstantsRenderStep>()
            }
            (Self::WithNamespaceTrait, None) => {
                other_id == TypeId::of::<WithNamespaceTraitRenderStep>()
            }
            (Self::QuickXmlSerialize { .. }, None) => {
                other_id == TypeId::of::<QuickXmlSerializeRenderStep>()
            }
            (Self::QuickXmlDeserialize { .. }, None) => {
                other_id == TypeId::of::<QuickXmlDeserializeRenderStep>()
            }
            (Self::EnumConstants, None) => other_id == TypeId::of::<EnumConstantsRenderStep>(),
            (Self::PrefixConstants, None) => other_id == TypeId::of::<PrefixConstantsRenderStep>(),
            (Self::QuickXmlCollectNamespaces, None) => {
                other_id == TypeId::of::<QuickXmlCollectNamespacesRenderStep>()
            }
            (Self::ContentHelpers, None) => other_id == TypeId::of::<ContentHelpersRenderStep>(),
            _ => false,
        }
    }
}

impl RenderStep {
    /// Return `true` if the passed value identifies the same step, `false` otherwise.
    #[must_use]
    pub fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Types | Self::TypesSerdeXmlRs { .. } | Self::TypesSerdeQuickXml { .. },
                Self::Types | Self::TypesSerdeXmlRs { .. } | Self::TypesSerdeQuickXml { .. },
            )
            | (Self::Defaults, Self::Defaults)
            | (Self::PolymorphicFrom, Self::PolymorphicFrom)
            | (Self::NamespaceConstants, Self::NamespaceConstants)
            | (Self::EnumConstants, Self::EnumConstants)
            | (Self::PrefixConstants, Self::PrefixConstants)
            | (Self::WithNamespaceTrait, Self::WithNamespaceTrait)
            | (Self::QuickXmlSerialize { .. }, Self::QuickXmlSerialize { .. })
            | (Self::QuickXmlDeserialize { .. }, Self::QuickXmlDeserialize { .. })
            | (Self::QuickXmlCollectNamespaces, Self::QuickXmlCollectNamespaces)
            | (Self::ContentHelpers, Self::ContentHelpers) => true,
            (_, _) => false,
        }
    }
}

/// Version of `serde-xml-rs` to render the code for.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum SerdeXmlRsVersion {
    /// Render code for `serde-xml-rs <= 0.7`.
    Version07AndBelow,

    /// Render code for `serde-xml-rs >= 0.8`.
    Version08AndAbove,
}

/// Defines which additional traits should be implemented by the generated traits
/// of dynamic types.
#[derive(Default, Debug)]
pub enum DynTypeTraits {
    /// The traits will be detected automatically.
    #[default]
    Auto,

    /// List of trait identifiers that will be implemented.
    Custom(Vec<IdentPath>),
}
