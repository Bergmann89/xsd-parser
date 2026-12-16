//! The operators and axes the syntax tree and the intermediate representation share.

/// An additive or multiplicative operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArithOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `div`
    Div,
    /// `idiv`
    IDiv,
    /// `mod`
    Mod,
}

/// A comparison operator shared by value and general comparisons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CompareOp {
    /// `eq` or `=`
    Eq,
    /// `ne` or `!=`
    Ne,
    /// `lt` or `<`
    Lt,
    /// `le` or `<=`
    Le,
    /// `gt` or `>`
    Gt,
    /// `ge` or `>=`
    Ge,
}

/// A node comparison operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeCompareOp {
    /// `is`: both operands are the same node.
    Is,
    /// `<<`: the left node precedes the right one in document order.
    Precedes,
    /// `>>`: the left node follows the right one in document order.
    Follows,
}

/// A node set operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SetOp {
    /// `union` or `|`
    Union,
    /// `intersect`
    Intersect,
    /// `except`
    Except,
}

/// A supported navigation axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Axis {
    /// `child::`
    Child,
    /// `descendant::`
    Descendant,
    /// `attribute::`
    Attribute,
    /// `self::`
    Self_,
    /// `descendant-or-self::`
    DescendantOrSelf,
    /// `following-sibling::`
    FollowingSibling,
    /// `following::`
    Following,
    /// `parent::`
    Parent,
    /// `ancestor::`
    Ancestor,
    /// `preceding-sibling::`
    PrecedingSibling,
    /// `preceding::`
    Preceding,
    /// `ancestor-or-self::`
    AncestorOrSelf,
}
