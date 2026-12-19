use std::borrow::Cow;
use std::ops::Deref;

use bitflags::bitflags;
use proc_macro2::{Ident as Ident2, Literal, TokenStream};

use crate::{
    models::{
        data::TagName,
        meta::{AttributeMeta, ElementMeta, WildcardConstraint},
        schema::{MaxOccurs, MinOccurs},
        TypeIdent,
    },
    pipeline::renderer::ValueRendererBox,
};

use super::{Occurs, PathData};

/// Contains additional information for the rendering process of a
/// [`MetaTypeVariant::All`](crate::models::meta::MetaTypeVariant::All),
/// [`MetaTypeVariant::Choice`](crate::models::meta::MetaTypeVariant::Choice),
/// [`MetaTypeVariant::Sequence`](crate::models::meta::MetaTypeVariant::Sequence)
/// or [`MetaTypeVariant::ComplexType`](crate::models::meta::MetaTypeVariant::ComplexType)
/// type.
///
/// To simplify the rendering process this recursive type was added to the
/// generator. It basically boils down to the following:
///
///   - A complex type with a `choice` will result in a struct with a enum
///     content type.
///   - A complex type with a `all` or `sequence` will result in a struct
///     with a struct content type.
///   - A simple `choice` will result in a single enum type.
///   - A simple `all` or `sequence` will result in a single sequence.
///
/// Additional improvements may be applied to the type, to reduce the complexity
/// of the generated type (for example flattening the content if possible).
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum ComplexData<'types> {
    /// The type represents an enumeration.
    ///
    /// This is normally used for `choice` elements.
    Enum {
        /// The main type.
        type_: ComplexDataEnum<'types>,

        /// The content of the main type (if needed).
        content_type: Option<Box<ComplexData<'types>>>,
    },

    /// The type represents a struct.
    ///
    /// This is normally used for `all`
    Struct {
        /// The main type.
        type_: ComplexDataStruct<'types>,

        /// The content of the main type (if needed).
        content_type: Option<Box<ComplexData<'types>>>,
    },
}

/// Contains basic information for that is shared between [`ComplexDataEnum`]
/// and [`ComplexDataStruct`].
#[derive(Debug)]
#[allow(clippy::struct_excessive_bools)]
pub struct ComplexBase<'types> {
    /// Flags set for this type.
    pub flags: ComplexFlags,

    /// The identifier of the rendered type.
    pub type_ident: Ident2,

    /// List of traits that needs to be implemented by this type.
    pub trait_impls: Vec<TokenStream>,

    /// Name of the XML tag of the type (if the type represents an element in the XML).
    pub tag_name: Option<TagName<'types>>,

    /// Identifier of the serializer for this type.
    pub serializer_ident: Ident2,

    /// Identifier of the state of the serializer for this type.
    pub serializer_state_ident: Ident2,

    /// Identifier of the deserializer for this type.
    pub deserializer_ident: Ident2,

    /// Identifier of the state of the deserializer for this type.
    pub deserializer_state_ident: Ident2,
}

/// Represents a rust enum.
///
/// Is used as part of the [`ComplexData`].
#[derive(Debug)]
pub struct ComplexDataEnum<'types> {
    /// Basic type information.
    pub base: ComplexBase<'types>,

    /// List of `xs:element`s or variants contained in this enum
    pub elements: Vec<ComplexDataElement<'types>>,

    /// Names of additional elements that are allowed in the enum.
    ///
    /// This is only used if no type for `xs:any` element is defined.
    pub allow_any: Vec<WildcardConstraint>,

    /// Names of additional attributes that are allowed in the enum.
    ///
    /// This is only used if no type for `xs:anyAttribute` element is defined.
    pub allow_any_attribute: Option<WildcardConstraint>,
}

/// Represents a rust struct.
///
/// Is used as part of the [`ComplexData`].
#[derive(Debug)]
pub struct ComplexDataStruct<'types> {
    /// Basic type information.
    pub base: ComplexBase<'types>,

    /// Additional information about the content of the struct.
    pub mode: StructMode<'types>,

    /// List of `xs:attribute`s contained in this struct.
    pub attributes: Vec<ComplexDataAttribute<'types>>,

    /// Names of additional attributes that are allowed in the struct.
    ///
    /// This is only used if no type for `xs:anyAttribute` element is defined.
    pub allow_any_attribute: Option<WildcardConstraint>,
}

/// Content of a rust struct.
///
/// Used by [`ComplexDataStruct`] to tell how the actual content of the struct
/// should be rendered.
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum StructMode<'types> {
    /// The struct does not contain any `xs:element`s.
    Empty {
        /// Names of additional elements that are allowed in the struct.
        ///
        /// This is only used if no type for `xs:any` element is defined.
        allow_any: Vec<WildcardConstraint>,
    },

    /// The content of the struct is another generated type that contains
    /// the actual data.
    Content {
        /// Information about the content of the struct.
        content: ComplexDataContent<'types>,
    },

    /// The content of the struct is a `xs:all` group.
    All {
        /// List of `xs:element`s inside the group.
        elements: Vec<ComplexDataElement<'types>>,

        /// Names of additional elements that are allowed in the struct.
        ///
        /// This is only used if no type for `xs:any` element is defined.
        allow_any: Vec<WildcardConstraint>,
    },

    /// The content of the struct is a `xs:sequence` group.
    Sequence {
        /// List of `xs:element`s inside the group.
        elements: Vec<ComplexDataElement<'types>>,

        /// Names of additional elements that are allowed in the struct.
        ///
        /// This is only used if no type for `xs:any` element is defined.
        allow_any: Vec<WildcardConstraint>,
    },
}

/// Contains details about the content of a struct.
///
/// Is used by [`StructMode`] to define the content of a struct.
#[derive(Debug)]
pub struct ComplexDataContent<'types> {
    /// Occurrence of the content within this struct.
    pub occurs: Occurs,

    /// Type identifier of the content type if this `ComplexDataContent` was
    /// constructed from a complex type with simple content.
    pub simple_type: Option<&'types TypeIdent>,

    /// Minimum occurrence.
    pub min_occurs: MinOccurs,

    /// Maximum occurrence.
    pub max_occurs: MaxOccurs,

    /// Field identifier of the element.
    pub field_ident: Ident2,

    /// Actual target type of the content.
    pub target_type: PathData,

    /// Additional attributes that will be added to the element.
    pub extra_attributes: Vec<TokenStream>,

    /// Default value for the content field, used when the element is present
    /// but has no text content. Derived from the `default` attribute of the
    /// enclosing `xs:element` in the XSD schema.
    pub default_value: Option<ValueRendererBox>,

    /// `true` if an empty text is a valid value of the content type, so a
    /// missing text content can fall back to the default of the type.
    pub allow_empty_text: bool,
}

/// Contains the details of an XML element.
///
/// Is used in [`ComplexDataEnum`] or [`StructMode`].
#[derive(Debug)]
pub struct ComplexDataElement<'types> {
    /// Origin of the element
    pub origin: ComplexDataElementOrigin<'types>,

    /// Occurrence of the element within it's parent type.
    pub occurs: Occurs,

    /// Name of the element as string.
    pub s_name: String,

    /// Name of the element as byte string literal.
    pub b_name: Literal,

    /// Name of the XML tag of the element.
    pub tag_name: TagName<'types>,

    /// Field identifier of the element.
    pub field_ident: Ident2,

    /// Variant identifier of the element.
    pub variant_ident: Ident2,

    /// Actual target type of the element.
    pub target_type: PathData,

    /// `true` if this element needs some indirection
    /// (like a `Box` or a `Vec`), `false` otherwise.
    pub need_indirection: bool,

    /// `true` if the target type of this element is dynamic,
    /// `false` otherwise.
    pub target_is_dynamic: bool,

    /// Names that are accepted by the element, if it is a `xs:any`.
    pub wildcard: Option<WildcardConstraint>,

    /// Additional attributes that will be added to the element.
    pub extra_attributes: Vec<TokenStream>,
}

/// Origin of a [`ComplexDataElement`].
#[derive(Debug)]
pub enum ComplexDataElementOrigin<'types> {
    /// The element was created from a corresponding [`ElementMeta`]
    Meta(&'types ElementMeta),

    /// The element was generated as text element.
    Generated(Box<ElementMeta>),
}

/// Contains the details of an XML attribute.
///
/// Is used in [`ComplexDataStruct`].
#[derive(Debug)]
pub struct ComplexDataAttribute<'types> {
    /// Reference to the original type information.
    pub meta: Cow<'types, AttributeMeta>,

    /// Identifier of the attribute.
    pub ident: Ident2,

    /// Name of the attribute as string.
    pub s_name: String,

    /// Name of the attribute as byte string literal.
    pub b_name: Literal,

    /// Name of the attribute inside the XML tag.
    pub tag_name: TagName<'types>,

    /// `true` if this attribute is optional, `false` otherwise.
    pub is_option: bool,

    /// The actual target type of the attribute.
    pub target_type: PathData,

    /// The default value of the attribute.
    pub default_value: Option<ValueRendererBox>,

    /// Names that are accepted by the attribute, if it is a `xs:anyAttribute`.
    pub wildcard: Option<WildcardConstraint>,

    /// Additional attributes that will be added to the attribute.
    pub extra_attributes: Vec<TokenStream>,
}

bitflags! {
    /// Different flags that may be set for a [`ComplexBase`] type.
    #[derive(Debug, Clone, Copy, Eq, PartialEq)]
    pub struct ComplexFlags: u32 {
        /// Whether the type has at least one `xs:any` element or not.
        const HAS_ANY = 1 << 0;

        /// `true` if the type is a mixed type, `false` otherwise.
        const IS_MIXED = 1 << 1;

        /// `true` if the type is a complex type, `false` otherwise.
        const IS_COMPLEX = 1 << 2;

        /// `true/// `true` if the type is dynamic, `false` otherwise.` if the type is dynamic, `false` otherwise.
        const IS_DYNAMIC = 1 << 3;

        /// `true` if the type is the content type of another complex type.
        const IS_CONTENT = 1 << 4;

        /// Whether the type has at least one `xs:any` element that accepts
        /// every name or not.
        const HAS_UNCONSTRAINED_ANY = 1 << 5;
    }
}

impl<'types> ComplexBase<'types> {
    /// Whether the type has at least one `xs:any` element or not.
    #[must_use]
    pub fn has_any(&self) -> bool {
        self.flags.contains(ComplexFlags::HAS_ANY)
    }

    /// Whether the type has at least one `xs:any` element that accepts every
    /// name or not.
    #[must_use]
    pub fn has_unconstrained_any(&self) -> bool {
        self.flags.contains(ComplexFlags::HAS_UNCONSTRAINED_ANY)
    }

    /// `true` if the type is a mixed type, `false` otherwise.
    #[must_use]
    pub fn is_mixed(&self) -> bool {
        self.flags.contains(ComplexFlags::IS_MIXED)
    }

    /// `true` if the type is a complex type, `false` otherwise.
    #[must_use]
    pub fn is_complex(&self) -> bool {
        self.flags.contains(ComplexFlags::IS_COMPLEX)
    }

    /// `true` if the type is dynamic, `false` otherwise.
    #[must_use]
    pub fn is_dynamic(&self) -> bool {
        self.flags.contains(ComplexFlags::IS_DYNAMIC)
    }

    /// `true` if the type is the content type of another complex type.
    #[must_use]
    pub fn is_content(&self) -> bool {
        self.flags.contains(ComplexFlags::IS_CONTENT)
    }

    /// Returns the name of the element tag, if type is represented by a XML element.
    #[must_use]
    pub fn element_tag(&self) -> Option<&TagName<'types>> {
        (self.is_complex() && !self.is_dynamic())
            .then_some(self.tag_name.as_ref())
            .flatten()
    }

    /// Returns `true` if this type represents an element, `false` otherwise.
    #[must_use]
    pub fn represents_element(&self) -> bool {
        self.is_complex() && self.tag_name.is_some() && !self.is_dynamic()
    }
}

impl<'types> Deref for ComplexDataEnum<'types> {
    type Target = ComplexBase<'types>;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl<'types> ComplexDataStruct<'types> {
    /// Returns `true` if this struct is a unit struct, `false` otherwise.
    #[must_use]
    pub fn is_unit_struct(&self) -> bool {
        matches!(&self.mode, StructMode::Empty { .. }) && !self.has_attributes()
    }

    /// Returns `true` if this struct has attributes, `false` otherwise.
    #[must_use]
    pub fn has_attributes(&self) -> bool {
        !self.attributes.is_empty()
    }

    /// Returns `true` if this struct has a content field, `false` otherwise.
    #[must_use]
    pub fn has_content(&self) -> bool {
        match &self.mode {
            StructMode::All { elements, .. } | StructMode::Sequence { elements, .. } => {
                !elements.is_empty()
            }
            StructMode::Content { .. } => true,
            StructMode::Empty { .. } => false,
        }
    }

    /// Returns the elements (fields) of this struct.
    #[must_use]
    pub fn elements(&self) -> &[ComplexDataElement<'_>] {
        if let StructMode::All { elements, .. } | StructMode::Sequence { elements, .. } = &self.mode
        {
            elements
        } else {
            &[]
        }
    }

    /// Returns the names of additional elements that are allowed in the struct.
    #[must_use]
    pub fn allow_any(&self) -> &[WildcardConstraint] {
        if let StructMode::Empty { allow_any }
        | StructMode::All { allow_any, .. }
        | StructMode::Sequence { allow_any, .. } = &self.mode
        {
            allow_any
        } else {
            &[]
        }
    }

    /// Returns the content type if this struct has one.
    #[must_use]
    pub fn content(&self) -> Option<&ComplexDataContent<'types>> {
        if let StructMode::Content { content, .. } = &self.mode {
            Some(content)
        } else {
            None
        }
    }
}

impl<'types> Deref for ComplexDataStruct<'types> {
    type Target = ComplexBase<'types>;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl ComplexDataContent<'_> {
    /// Returns `true` if the content is a simple type (e.g. a enum, union,
    /// string, integer, ...), `false` otherwise.
    #[must_use]
    pub fn is_simple(&self) -> bool {
        self.simple_type.is_some()
    }

    /// Returns `true` if the content is a complex type (e.g. a sequence, choice,
    /// all, ...), `false` otherwise.
    #[must_use]
    pub fn is_complex(&self) -> bool {
        self.simple_type.is_none()
    }
}

impl ComplexDataElement<'_> {
    /// Returns the [`ElementMeta`] this element was created for.
    #[inline]
    #[must_use]
    pub fn meta(&self) -> &ElementMeta {
        match &self.origin {
            ComplexDataElementOrigin::Generated(meta) => meta,
            ComplexDataElementOrigin::Meta(meta) => meta,
        }
    }
}

impl ComplexFlags {
    /// Adds the `other` flags to the current one if `value` is true and return
    /// the result.
    #[must_use]
    pub fn with(mut self, other: ComplexFlags, value: bool) -> Self {
        self.set(other, value);

        self
    }

    /// Extracts the `other` flags from the current ones and return them.
    #[must_use]
    pub fn extract(&mut self, other: ComplexFlags) -> Self {
        let ret = self.intersection(other);
        self.remove(other);
        ret
    }
}
