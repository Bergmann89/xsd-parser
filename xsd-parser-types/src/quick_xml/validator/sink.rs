//! The receiver of rule results.

use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::sync::Arc;

use xsd_parser_xpath::EvalError;

use super::rule::{RuleId, Template, TemplatePart, TestInfo, TestKind};

/// The result of one test: the rule, the index of the test, the location of the context element
/// and the outcome.
pub type RuleResult = (RuleId, usize, String, Result<bool, EvalError>);

/// Receives the outcome of every evaluated test.
///
/// An [`EvalError`] is the outcome of one test and does not stop the stream.
pub trait RuleSink {
    /// Reports the outcome of one test with its description. The message expressions of the
    /// test are evaluated only if the sink asks for them, and only during this call.
    fn result(&mut self, result: &TestResult<'_>);
}

impl RuleSink for Vec<RuleResult> {
    fn result(&mut self, result: &TestResult<'_>) {
        self.push((
            result.rule,
            result.test,
            result.location.to_owned(),
            result.outcome.clone(),
        ));
    }
}

impl RuleSink for Vec<Finding> {
    fn result(&mut self, result: &TestResult<'_>) {
        let rule = result.rule;
        let test = result.test;
        let info = Arc::clone(result.info);
        let kind = match &result.outcome {
            Err(error) => FindingKind::Failed {
                rule,
                test,
                info,
                error: error.clone(),
            },
            Ok(_) if result.fired() => FindingKind::Fired {
                rule,
                test,
                message: result.render(&info.message),
                diagnostics: info
                    .diagnostics
                    .iter()
                    .map(|detail| result.render(&detail.template))
                    .collect(),
                properties: info
                    .properties
                    .iter()
                    .map(|property| result.render(&property.template))
                    .collect(),
                info,
            },
            Ok(_) => return,
        };

        self.push(Finding {
            path: result.location.to_owned(),
            document: result.document.map(ToOwned::to_owned),
            kind,
        });
    }
}

/// The outcome of one test at one context element, with the description of the test.
pub struct TestResult<'a> {
    /// The rule the test belongs to.
    pub rule: RuleId,
    /// The index of the test in its rule.
    pub test: usize,
    /// The location of the context element, for example `/rsm:I[1]/ram:L[3]`.
    pub location: &'a str,
    /// The external document the context element belongs to, `None` for the validated one.
    pub document: Option<&'a str>,
    /// The effective boolean value of the test, or the error that failed it.
    pub outcome: Result<bool, EvalError>,
    /// The description of the test.
    pub(super) info: &'a Arc<TestInfo>,
    /// Evaluates a message expression.
    pub(super) messages: &'a dyn Fn(usize) -> Option<Result<String, EvalError>>,
}

impl TestResult<'_> {
    /// The static description of the test.
    #[must_use]
    pub fn info(&self) -> &TestInfo {
        self.info
    }

    /// Whether an `assert` failed or a `report` holds. A test that could not be evaluated did
    /// not fire.
    #[must_use]
    pub fn fired(&self) -> bool {
        match self.info.kind {
            TestKind::Assert => self.outcome == Ok(false),
            TestKind::Report => self.outcome == Ok(true),
        }
    }

    /// Evaluates message expression `index` now: its atomized items joined by a space, like
    /// `xsl:value-of`. `None` for an unknown index.
    #[must_use]
    pub fn message_value(&self, index: usize) -> Option<Result<String, EvalError>> {
        (self.messages)(index)
    }

    /// The text of `template`: literal text with its whitespace runs collapsed, values as
    /// evaluated (`{CODE}` for a value that failed), the ends of the whole text trimmed.
    fn render(&self, template: &Template) -> String {
        let mut text = String::new();
        for part in template {
            match part {
                TemplatePart::Text(literal) => {
                    let mut space = false;
                    for c in literal.chars() {
                        let is_space = c.is_whitespace();
                        if !(is_space && space) {
                            text.push(if is_space { ' ' } else { c });
                        }

                        space = is_space;
                    }
                }
                TemplatePart::Value(index) => match self.message_value(*index) {
                    Some(Ok(value)) => text.push_str(&value),
                    Some(Err(error)) => {
                        text.push('{');
                        text.push_str(error.code);
                        text.push('}');
                    }

                    None => {}
                },
            }
        }

        text.trim().to_owned()
    }
}

impl Debug for TestResult<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("TestResult")
            .field("rule", &self.rule)
            .field("test", &self.test)
            .field("location", &self.location)
            .field("document", &self.document)
            .field("outcome", &self.outcome)
            .field("info", &self.info)
            .finish_non_exhaustive()
    }
}

/// A test that fired or could not be evaluated, with the finished message.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Finding {
    /// The location of the context element in the style of SVRL.
    pub path: String,
    /// The external document the context element belongs to, `None` for the validated one.
    pub document: Option<String>,
    /// What happened.
    pub kind: FindingKind,
}

/// What a [`Finding`] reports.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum FindingKind {
    /// An assert failed or a report fired.
    Fired {
        /// The rule the test belongs to.
        rule: RuleId,
        /// The index of the test in its rule.
        test: usize,
        /// The description of the test.
        info: Arc<TestInfo>,
        /// The message with its values evaluated.
        message: String,
        /// The messages of the referenced diagnostics, in the order of [`TestInfo::diagnostics`].
        diagnostics: Vec<String>,
        /// The messages of the referenced properties, in the order of [`TestInfo::properties`].
        properties: Vec<String>,
    },

    /// The test, or a let or variable it reads, could not be evaluated.
    Failed {
        /// The rule the test belongs to.
        rule: RuleId,
        /// The index of the test in its rule.
        test: usize,
        /// The description of the test.
        info: Arc<TestInfo>,
        /// The evaluation error.
        error: EvalError,
    },
}
