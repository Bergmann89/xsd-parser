use std::path::PathBuf;

use bitflags::bitflags;

/// Configuration for the type information optimizer.
#[derive(Debug, Clone)]
pub struct OptimizerConfig {
    /// Additional flags to control the optimizer.
    pub flags: OptimizerFlags,

    /// Wether to enable the debug output and where to write it to.
    pub debug_output: Option<PathBuf>,
}

impl Default for OptimizerConfig {
    fn default() -> Self {
        Self {
            debug_output: None,
            flags: OptimizerFlags::REMOVE_EMPTY_ENUM_VARIANTS
                | OptimizerFlags::REMOVE_EMPTY_ENUMS
                | OptimizerFlags::REMOVE_DUPLICATE_UNION_VARIANTS
                | OptimizerFlags::REMOVE_EMPTY_UNIONS
                | OptimizerFlags::USE_UNRESTRICTED_BASE_TYPE_SIMPLE,
        }
    }
}

bitflags! {
    /// Flags to control the [`Optimizer`](crate::Optimizer).
    #[derive(Debug, Clone)]
    pub struct OptimizerFlags: u32 {
        /// Whether to remove empty enum variants or not.
        ///
        /// See [`remove_empty_enum_variants`](crate::Optimizer::remove_empty_enum_variants) for details.
        const REMOVE_EMPTY_ENUM_VARIANTS = 1 << 0;

        /// Whether to remove empty enums or not.
        ///
        /// See [`remove_empty_enums`](crate::Optimizer::remove_empty_enums) for details.
        const REMOVE_EMPTY_ENUMS = 1 << 1;

        /// Whether to remove duplicate union variants or not.
        ///
        /// See [`remove_duplicate_union_variants`](crate::Optimizer::remove_duplicate_union_variants) for details.
        const REMOVE_DUPLICATE_UNION_VARIANTS = 1 << 2;

        /// Whether to remove empty unions or not.
        ///
        /// See [`remove_empty_unions`](crate::Optimizer::remove_empty_unions) for details.
        const REMOVE_EMPTY_UNIONS = 1 << 3;

        /// Whether to use the unrestricted base type of a type or not.
        ///
        /// See [`use_unrestricted_base_type`](crate::Optimizer::use_unrestricted_base_type) for details.
        const USE_UNRESTRICTED_BASE_TYPE =
            Self::USE_UNRESTRICTED_BASE_TYPE_COMPLEX.bits()
            | Self::USE_UNRESTRICTED_BASE_TYPE_SIMPLE.bits()
            | Self::USE_UNRESTRICTED_BASE_TYPE_ENUM.bits()
            | Self::USE_UNRESTRICTED_BASE_TYPE_UNION.bits();

        /// Like [`USE_UNRESTRICTED_BASE_TYPE`](Self::USE_UNRESTRICTED_BASE_TYPE) but for complex types only.
        const USE_UNRESTRICTED_BASE_TYPE_COMPLEX = 1 << 4;

        /// Like [`USE_UNRESTRICTED_BASE_TYPE`](Self::USE_UNRESTRICTED_BASE_TYPE) but for simple types only.
        const USE_UNRESTRICTED_BASE_TYPE_SIMPLE = 1 << 5;

        /// Like [`USE_UNRESTRICTED_BASE_TYPE`](Self::USE_UNRESTRICTED_BASE_TYPE) but for enum types only.
        const USE_UNRESTRICTED_BASE_TYPE_ENUM = 1 << 6;

        /// Like [`USE_UNRESTRICTED_BASE_TYPE`](Self::USE_UNRESTRICTED_BASE_TYPE) but for union types only.
        const USE_UNRESTRICTED_BASE_TYPE_UNION = 1 << 7;

        /// Whether to convert dynamic types to choices or not.
        ///
        /// See [`convert_dynamic_to_choice`](crate::Optimizer::convert_dynamic_to_choice) for details.
        const CONVERT_DYNAMIC_TO_CHOICE = 1 << 8;

        /// Whether to flatten the content of complex types or not.
        ///
        /// See [`flatten_complex_types`](crate::Optimizer::flatten_complex_types) for details.
        const FLATTEN_COMPLEX_TYPES = 1 << 9;

        /// Whether to flatten unions or not.
        ///
        /// See [`flatten_unions`](crate::Optimizer::flatten_unions) for details.
        const FLATTEN_UNIONS = 1 << 10;

        /// Whether to merge enumerations and unions or not.
        ///
        /// See [`merge_enum_unions`](crate::Optimizer::merge_enum_unions) for details.
        const MERGE_ENUM_UNIONS = 1 << 11;

        /// Whether to resolve type definitions or not.
        ///
        /// See [`resolve_typedefs`](crate::Optimizer::resolve_typedefs) for details.
        const RESOLVE_TYPEDEFS = 1 << 12;

        /// Whether to remove duplicate types or not.
        ///
        /// This is the combination of [`REMOVE_DUPLICATE_TYPES`](Self::REMOVE_DUPLICATE_TYPES)
        /// and [`REMOVE_DUPLICATE_CONTENTS`](Self::REMOVE_DUPLICATE_CONTENTS).
        ///
        /// See [`remove_duplicates`](crate::Optimizer::remove_duplicates) for details.
        const REMOVE_DUPLICATES = Self::REMOVE_DUPLICATE_TYPES.bits()
            | Self::REMOVE_DUPLICATE_CONTENTS.bits();

        /// Whether to remove duplicate types that are neither content types nor
        /// copies of groups or not.
        ///
        /// Without [`REMOVE_DUPLICATE_CONTENTS`](Self::REMOVE_DUPLICATE_CONTENTS)
        /// each complex type keeps its own content type, like in version 1.5.
        ///
        /// See [`remove_duplicate_types`](crate::Optimizer::remove_duplicate_types) for details.
        const REMOVE_DUPLICATE_TYPES = 1 << 13;

        /// Group that contains all necessary optimization that should be applied
        /// if code with [`serde`] support should be rendered.
        ///
        /// This merges only pure enumeration unions: merging a union with a
        /// non-enumeration member would create a typed fallback variant,
        /// which serde cannot derive (`#[serde(other)]` requires a unit
        /// variant), so such unions are left unmerged.
        const SERDE =  Self::FLATTEN_COMPLEX_TYPES.bits()
            | Self::FLATTEN_UNIONS.bits()
            | Self::MERGE_PURE_ENUM_UNIONS.bits();

        /// Wether to merge the cardinality of a complex choice type or not.
        ///
        /// See [`merge_choice_cardinalities`](crate::Optimizer::merge_choice_cardinalities) for details.
        const MERGE_CHOICE_CARDINALITIES = 1 << 14;

        /// Wether to simplify complex mixed types or not.
        ///
        /// See [`simplify_mixed_types`](crate::Optimizer::simplify_mixed_types) for details.
        const SIMPLIFY_MIXED_TYPES = 1 << 15;

        /// Wether to replace the `xs:anyType` with [`crate::xml::AnyElement`] or not.
        ///
        /// See [`replace_xs_any_type_with_any_element`](crate::Optimizer::replace_xs_any_type_with_any_element) for details.
        const REPLACE_XS_ANY_TYPE_WITH_ANY_ELEMENT = 1 << 16;

        /// Whether to merge dynamic types or not.
        ///
        /// See [`merge_dynamic_types`](crate::Optimizer::merge_dynamic_types) for details.
        const MERGE_DYNAMIC_TYPES = 1 << 17;

        /// Whether to remove duplicate content types and copies of groups or not.
        ///
        /// See [`remove_duplicate_contents`](crate::Optimizer::remove_duplicate_contents) for details.
        const REMOVE_DUPLICATE_CONTENTS = 1 << 18;

        /// Like [`MERGE_ENUM_UNIONS`](Self::MERGE_ENUM_UNIONS), but only
        /// merge unions whose members are all enumerations.
        ///
        /// A union with a non-enumeration member (for example `xs:string`)
        /// would gain a typed fallback variant when merged. That variant
        /// cannot be derived by serde, so this variant of the optimization
        /// leaves such unions unmerged.
        ///
        /// See [`merge_pure_enum_unions`](crate::Optimizer::merge_pure_enum_unions) for details.
        const MERGE_PURE_ENUM_UNIONS = 1 << 19;
    }
}
