//! Plain-data model of a resolved Schematron file.
//!
//! The [`Interpreter`](crate::Interpreter) turns every Schematron `schema` file of the
//! [`Schemas`](crate::Schemas) into a [`SchematronMeta`]: includes, `extends`, abstract rules,
//! abstract patterns and their parameters are resolved, expressions are kept as strings and
//! nothing refers to a file anymore.

use crate::models::schema::sch::Ns;

/// A resolved Schematron `schema`.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SchematronMeta {
    /// Name the file was loaded with.
    pub name: Option<String>,

    /// The query binding, `None` for an absent or an empty `queryBinding`.
    pub query_binding: Option<String>,

    /// The `defaultPhase` of the schema.
    pub default_phase: Option<String>,

    /// The `ns` declarations in document order.
    pub namespaces: Vec<Ns>,

    /// The `let` elements of the schema.
    pub lets: Vec<LetMeta>,

    /// The `xsl:function` definitions.
    pub functions: Vec<FunctionMeta>,

    /// All phases.
    pub phases: Vec<PhaseMeta>,

    /// The concrete patterns, `is-a` instances expanded.
    pub patterns: Vec<PatternMeta>,

    /// The diagnostics.
    pub diagnostics: Vec<DiagnosticMeta>,

    /// The properties.
    pub properties: Vec<PropertyMeta>,
}

/// A `let` element.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct LetMeta {
    /// Name of the variable.
    pub name: String,

    /// Expression that gives the value.
    pub value: String,
}

/// A `phase` element.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PhaseMeta {
    /// Id of the phase.
    pub id: String,

    /// The `let` elements of the phase.
    pub lets: Vec<LetMeta>,

    /// Ids of the active patterns.
    pub active: Vec<String>,
}

/// A concrete pattern.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PatternMeta {
    /// Id of the pattern.
    pub id: Option<String>,

    /// The `documents` expression.
    pub documents: Option<String>,

    /// The `let` elements of the pattern.
    pub lets: Vec<LetMeta>,

    /// The concrete rules.
    pub rules: Vec<RuleMeta>,
}

/// A concrete rule with includes and `extends` expanded.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct RuleMeta {
    /// Id of the rule.
    pub id: Option<String>,

    /// The context expression.
    pub context: String,

    /// The `let` elements of the rule.
    pub lets: Vec<LetMeta>,

    /// The asserts and reports in document order.
    pub tests: Vec<TestMeta>,
}

/// An `assert` or a `report`.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TestMeta {
    /// Whether this is an `assert` or a `report`.
    pub kind: TestKind,

    /// The test expression.
    pub test: String,

    /// The `id` of the test.
    pub id: Option<String>,

    /// The `flag` of the test itself, not the one of the rule.
    pub flag: Option<String>,

    /// The `role` of the test.
    pub role: Option<String>,

    /// The `see` attribute.
    pub see: Option<String>,

    /// The `icon` attribute.
    pub icon: Option<String>,

    /// The `fpi` attribute.
    pub fpi: Option<String>,

    /// The message of the test.
    pub message: Vec<MessagePart>,

    /// Ids of the referenced diagnostics, all of them exist.
    pub diagnostics: Vec<String>,

    /// Ids of the referenced properties, all of them exist.
    pub properties: Vec<String>,
}

/// Kind of a [`TestMeta`].
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum TestKind {
    /// An `assert`.
    Assert,

    /// A `report`.
    Report,
}

/// A part of a message.
///
/// The text of `emph`, `dir` and `span` is joined into the surrounding
/// [`Text`](Self::Text), adjacent text is merged and kept as written.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum MessagePart {
    /// Literal text.
    Text(String),

    /// A `value-of` element.
    ValueOf {
        /// The expression to evaluate.
        select: String,
    },

    /// A `name` element.
    Name {
        /// The optional path expression.
        path: Option<String>,
    },
}

/// A `diagnostic` element.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct DiagnosticMeta {
    /// Id of the diagnostic.
    pub id: String,

    /// The message.
    pub message: Vec<MessagePart>,
}

/// A `property` element.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PropertyMeta {
    /// Id of the property.
    pub id: String,

    /// The `role` attribute.
    pub role: Option<String>,

    /// The `scheme` attribute.
    pub scheme: Option<String>,

    /// The message.
    pub message: Vec<MessagePart>,
}

/// An `xsl:function` definition.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FunctionMeta {
    /// Namespace of the function name, expanded through the element's `xmlns`.
    pub namespace: Option<String>,

    /// Local name of the function.
    pub name: String,

    /// The declared return type.
    pub as_: Option<String>,

    /// The parameters.
    pub params: Vec<FunctionParam>,

    /// The body.
    pub body: FunctionBody,

    /// The in-scope namespaces of the element, the default namespace has the prefix `""`.
    pub namespaces: Vec<Ns>,
}

/// A parameter of a [`FunctionMeta`].
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FunctionParam {
    /// Name of the parameter.
    pub name: String,

    /// The declared type.
    pub as_: Option<String>,
}

/// Variables followed by the result of a function or a branch.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FunctionBody {
    /// The `variable` elements.
    pub variables: Vec<FunctionVariable>,

    /// The result.
    pub result: FunctionResult,
}

/// An `xsl:variable` of a function body.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FunctionVariable {
    /// Name of the variable.
    pub name: String,

    /// The declared type.
    pub as_: Option<String>,

    /// The value.
    pub value: FunctionValue,
}

/// The value of a [`FunctionVariable`].
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum FunctionValue {
    /// The `select` expression.
    Select(String),

    /// The text content.
    Text(String),

    /// A nested body.
    Body(Box<FunctionBody>),
}

/// The result of a [`FunctionBody`].
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum FunctionResult {
    /// A `sequence` with its `select` expression.
    Sequence(String),

    /// A `choose`.
    Choose {
        /// The `when` branches: test and body.
        when: Vec<(String, FunctionBody)>,

        /// The `otherwise` branch.
        otherwise: Option<Box<FunctionBody>>,
    },
}
