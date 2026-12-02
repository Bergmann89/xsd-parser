//! The receiver of rule results.

use xsd_parser_xpath::EvalError;

use super::rule::RuleId;

/// The result of one test: the rule, the index of the test, the location of the context element
/// and the outcome.
pub type RuleResult = (RuleId, usize, String, Result<bool, EvalError>);

/// Receives the outcome of every evaluated test.
///
/// An [`EvalError`] is the outcome of one test and does not stop the stream.
pub trait RuleSink {
    /// Reports the outcome of test number `test` of `rule`, evaluated on the element at
    /// `location`.
    fn result(
        &mut self,
        rule: RuleId,
        test: usize,
        location: &str,
        outcome: Result<bool, EvalError>,
    );
}

impl RuleSink for Vec<RuleResult> {
    fn result(
        &mut self,
        rule: RuleId,
        test: usize,
        location: &str,
        outcome: Result<bool, EvalError>,
    ) {
        self.push((rule, test, location.to_owned(), outcome));
    }
}
