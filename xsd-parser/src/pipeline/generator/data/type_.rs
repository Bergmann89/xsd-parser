use std::borrow::Cow;

use crate::models::{
    data::{
        BuildInData, ComplexData, ConfigValue, CustomData, DataType, DynamicData, EnumerationData,
        ReferenceData, SimpleData, UnionData,
    },
    meta::MetaType,
};

use super::super::{Context, Error};

impl<'types> DataType<'types> {
    pub(crate) fn new(
        meta: &'types MetaType,
        ctx: &mut Context<'_, 'types>,
    ) -> Result<Self, Error> {
        use crate::models::data::DataTypeVariant as D;
        use crate::models::meta::MetaTypeVariant as M;

        let derive = ConfigValue::Default;
        let variant = match &meta.variant {
            M::BuildIn(x) => D::BuildIn(BuildInData::new(x)),
            M::Custom(x) if x.alias => {
                let alias = ReferenceData::new_custom_alias(x, ctx)?;
                if let Some(generator) = &x.generator {
                    generator.exec(ctx, x)?;
                }
                D::Reference(alias)
            }
            M::Custom(x) => D::Custom(CustomData::new(x, ctx)?),
            M::Union(x) => D::Union(UnionData::new(x, ctx)?),
            M::Dynamic(x) => D::Dynamic(DynamicData::new(x, ctx)?),
            M::Reference(x) => D::Reference(ReferenceData::new(x, ctx)?),
            M::Enumeration(x) => D::Enumeration(EnumerationData::new(x, meta.whitespace, ctx)?),
            M::All(x) => D::Complex(ComplexData::new_all(x, ctx, meta.form())?),
            M::Choice(x) => D::Complex(ComplexData::new_choice(x, ctx, meta.form())?),
            M::Sequence(x) => D::Complex(ComplexData::new_sequence(x, ctx, meta.form())?),
            M::ComplexType(x) => D::Complex(ComplexData::new_complex(x, ctx, meta.form())?),
            M::SimpleType(x) => D::Simple(SimpleData::new(x, ctx)?),
        };
        let meta = Cow::Borrowed(meta);
        let extra_attributes = Vec::new();

        Ok(Self {
            module_path: ctx.current_module(),
            meta,
            derive,
            variant,
            extra_attributes,
        })
    }
}
