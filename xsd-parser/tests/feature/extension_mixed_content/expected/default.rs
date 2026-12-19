use xsd_parser_runtime::xml::{AnyAttributes, AnyElement, Mixed, Text, Token};
pub type AttributeValue = AttributeValueType;
#[derive(Debug)]
pub struct AttributeValueType {
    pub base_attrib: String,
    pub data_type: Token,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub base_element: Mixed<String>,
    pub any: Vec<Mixed<AnyElement>>,
}
