//! Contains the [`ElementMeta`] type information and all related types.

use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};

use bitflags::bitflags;

use crate::models::{
    schema::{
        xs::{
            FormChoiceType, NamespaceListType, NotNamespaceType, ProcessContentsType, QnameListType,
        },
        MaxOccurs, MinOccurs,
    },
    ElementIdent, TypeIdent,
};

use super::{MetaTypes, TypeEq, WildcardConstraint};

/// Type information that contains data about a element.
#[derive(Debug, Clone)]
pub struct ElementMeta {
    /// Identifier of the element.
    pub ident: ElementIdent,

    /// Type of the element.
    pub variant: ElementMetaVariant,

    /// The form of this element.
    pub form: FormChoiceType,

    /// Different flags that can be set on this element.
    pub flags: ElementMetaFlags,

    /// Minimum occurrence of the field.
    pub min_occurs: MinOccurs,

    /// Maximum occurrence of the field.
    pub max_occurs: MaxOccurs,

    /// Name of the element to use inside the generated code.
    pub display_name: Option<String>,

    /// Documentation of the element extracted from `xs:documentation` nodes.
    pub documentation: Vec<String>,
}

bitflags! {
    /// Different flags that can be set on an [`ElementMeta`].
    #[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
    pub struct ElementMetaFlags: u32 {
        /// Indicates that the element is nillable.
        const NILLABLE = 1 << 0;

        /// If no `xsi:type` attribute is present, this element should be used as default element.
        const DEFAULT_ELEMENT = 1 << 1;

        /// Indicates that the element should be identified by its tag name.
        const IDENTIFY_BY_TAG = 1 << 2;

        /// Indicates that the element should be identified by the `xsi:type` attribute.
        const IDENTIFY_BY_TYPE = 1 << 3;

        /// Indicates that the element should prefer identification by the `xsi:type` attribute.
        const PREFER_IDENTIFY_BY_TYPE = 1 << 4;
    }
}

impl Default for ElementMetaFlags {
    fn default() -> Self {
        Self::IDENTIFY_BY_TAG
    }
}

/// Variant of a [`ElementMeta`]
///
/// Either it's any element or it has a specific type.
#[derive(Debug, Clone)]
pub enum ElementMetaVariant {
    /// Represents any text value in the XML
    Text,

    /// The element is a `xs:any`.
    Any {
        /// Meta information for the `xs:any` element.
        meta: AnyMeta,
    },

    /// The element has a specific type.
    Type {
        /// Identifier for the type of the element
        type_: TypeIdent,

        /// Mode if the element
        mode: ElementMode,
    },
}

/// Contains information about elements that may occur in the XML file that
/// are not explicitly defined by the schema.
#[allow(missing_docs)]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AnyMeta {
    pub id: Option<String>,
    pub namespace: Option<NamespaceListType>,
    pub not_q_name: Option<QnameListType>,
    pub not_namespace: Option<NotNamespaceType>,
    pub process_contents: ProcessContentsType,

    /// Resolved form of `namespace`, `not_q_name` and `not_namespace`.
    pub constraint: WildcardConstraint,
}

/// Type information that represents a list of [`ElementMeta`] instances.
#[derive(Default, Debug, Clone)]
pub struct ElementsMeta(pub Vec<ElementMeta>);

/// Defines the type of an [`ElementMeta`]
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub enum ElementMode {
    /// Represents an actual XML element.
    Element,

    /// Represents another group of elements.
    Group,
}

/* ElementMeta */

impl ElementMeta {
    /// Create a new [`ElementMeta`] instance from the passed `name`, `type_`
    /// and `element_mode`.
    #[must_use]
    pub fn new(
        ident: ElementIdent,
        type_: TypeIdent,
        mode: ElementMode,
        form: FormChoiceType,
    ) -> Self {
        Self {
            ident,
            variant: ElementMetaVariant::Type { type_, mode },
            form,
            flags: ElementMetaFlags::default(),
            min_occurs: 1,
            max_occurs: MaxOccurs::Bounded(1),
            display_name: None,
            documentation: Vec::new(),
        }
    }

    /// Create a new [`ElementMeta`] instance for an `xs:any` element.
    #[must_use]
    pub fn any(ident: ElementIdent, meta: AnyMeta) -> Self {
        Self {
            ident,
            variant: ElementMetaVariant::Any { meta },
            form: FormChoiceType::Unqualified,
            flags: ElementMetaFlags::default(),
            min_occurs: 1,
            max_occurs: MaxOccurs::Bounded(1),
            display_name: None,
            documentation: Vec::new(),
        }
    }

    /// Create a new [`ElementMeta`] instance for a text.
    #[must_use]
    pub fn text(ident: ElementIdent) -> Self {
        Self {
            ident,
            variant: ElementMetaVariant::Text,
            form: FormChoiceType::Unqualified,
            flags: ElementMetaFlags::default(),
            min_occurs: 1,
            max_occurs: MaxOccurs::Bounded(1),
            display_name: None,
            documentation: Vec::new(),
        }
    }

    /// Returns `true` if this element represents a text, `false` otherwise.
    #[must_use]
    pub fn is_text(&self) -> bool {
        matches!(&self.variant, ElementMetaVariant::Text)
    }

    /// Returns `true` if this element is nillable, `false` otherwise.
    #[must_use]
    pub fn is_nillable(&self) -> bool {
        self.flags.contains(ElementMetaFlags::NILLABLE)
    }

    /// Returns `true` if this element represents an `xs:any` element, `false` otherwise.
    #[must_use]
    pub fn is_any(&self) -> bool {
        matches!(&self.variant, ElementMetaVariant::Any { .. })
    }

    /// Returns the [`AnyMeta`] if this element is a `xs:any`.
    #[must_use]
    pub fn as_any(&self) -> Option<&AnyMeta> {
        if let ElementMetaVariant::Any { meta } = &self.variant {
            Some(meta)
        } else {
            None
        }
    }
}

impl TypeEq for ElementMeta {
    fn type_hash<H: Hasher>(&self, hasher: &mut H, types: &MetaTypes) {
        let Self {
            ident,
            variant,
            form,
            flags,
            min_occurs,
            max_occurs,
            display_name,
            documentation,
        } = self;

        ident.hash(hasher);
        variant.type_hash(hasher, types);
        form.hash(hasher);
        flags.hash(hasher);
        min_occurs.hash(hasher);
        max_occurs.hash(hasher);
        display_name.hash(hasher);
        documentation.hash(hasher);
    }

    fn type_eq(&self, other: &Self, types: &MetaTypes) -> bool {
        let Self {
            ident,
            variant,
            form,
            flags,
            min_occurs,
            max_occurs,
            display_name,
            documentation,
        } = self;

        ident.eq(&other.ident)
            && variant.type_eq(&other.variant, types)
            && form.eq(&other.form)
            && flags.eq(&other.flags)
            && min_occurs.eq(&other.min_occurs)
            && max_occurs.eq(&other.max_occurs)
            && display_name.eq(&other.display_name)
            && documentation.eq(&other.documentation)
    }
}

/* ElementsMeta */

impl ElementsMeta {
    /// Push a new `xs:any` element to the list.
    ///
    /// This will update the names of all `xs:any` elements, if more than
    /// one element was added.
    pub fn push_any(&mut self, mut el: ElementMeta) {
        let mut i = 0;
        for element in &mut self.0 {
            if element.is_any() && element.ident.name.is_generated() {
                element.display_name = Some(format!("any_{i}"));
                i += 1;
            }
        }

        el.display_name = Some(if i > 0 {
            format!("any_{i}")
        } else {
            "any".into()
        });

        self.0.push(el);
    }
}

impl Deref for ElementsMeta {
    type Target = Vec<ElementMeta>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ElementsMeta {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl TypeEq for ElementsMeta {
    fn type_hash<H: Hasher>(&self, hasher: &mut H, types: &MetaTypes) {
        TypeEq::type_hash_iter(&self.0, hasher, types);
    }

    fn type_eq(&self, other: &Self, types: &MetaTypes) -> bool {
        TypeEq::type_eq_iter(self.0.iter(), other.0.iter(), types)
    }
}

/* ElementType */

impl TypeEq for ElementMetaVariant {
    fn type_hash<H: Hasher>(&self, hasher: &mut H, types: &MetaTypes) {
        match self {
            Self::Any { meta } => {
                hasher.write_u8(0);
                meta.hash(hasher);
            }
            Self::Type { type_, mode } => {
                hasher.write_u8(1);
                type_.type_hash(hasher, types);
                mode.hash(hasher);
            }
            Self::Text => hasher.write_u8(2),
        }
    }

    fn type_eq(&self, other: &Self, types: &MetaTypes) -> bool {
        match (self, other) {
            (Self::Any { meta: a }, Self::Any { meta: b }) => a.eq(b),
            (
                Self::Type {
                    type_: type_a,
                    mode: mode_a,
                },
                Self::Type {
                    type_: type_b,
                    mode: mode_b,
                },
            ) => mode_a.eq(mode_b) && type_a.type_eq(type_b, types),
            (_, _) => false,
        }
    }
}

/* AnyMeta */

impl Hash for AnyMeta {
    fn hash<H: Hasher>(&self, hasher: &mut H) {
        // HACK: We currently only hash the id, because the types from the `xs`
        // module do not implement `Hash`.

        self.id.hash(hasher);
    }
}
