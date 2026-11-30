pub type Root = RootType;
#[derive(Debug)]
pub struct RootType {
    pub common: CommonType,
    pub b_element: b::CommonType,
}
#[derive(Debug)]
pub struct CommonType {
    pub value: String,
}
pub mod b {
    #[derive(Debug)]
    pub struct CommonType {
        pub value: String,
    }
}
