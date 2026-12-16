use xsd_parser_runtime::xml::Nillable;
pub type Foo = FooType;
#[derive(Debug)]
pub struct FooType {
    pub a: i32,
    pub b: Nillable<i32>,
    pub c: Option<i32>,
    pub d: Option<Nillable<i32>>,
}
pub type NillableFoo = Nillable<FooType>;
pub type Bar = BarType;
#[derive(Debug)]
pub struct BarType {
    pub x: i32,
    pub y: i32,
}
