//! The decomposition of the programs of a rule into accumulators and a rest program.

use std::slice::from_ref;

use crate::node::QName;
use crate::program::{Axis, BuiltIn, FunctionRef, Ir, NameTest, NamespaceTest, NodeTest, Program};

use super::super::projection::NeedStep;
use super::{Accumulator, FoldKind, Scope};

/// The programs of one rule decomposed into accumulators and rest programs.
#[derive(Debug, Clone)]
pub struct RuleSplit {
    /// The split of every test, in order.
    tests: Vec<Split>,
    /// Whether the let of the same index is evaluated.
    lets: Vec<bool>,
}

impl RuleSplit {
    /// Splits the `tests` of a rule with the variables `lets` into accumulators and rest
    /// programs. Every let is still evaluated.
    #[must_use]
    pub fn new(lets: &[(QName, Program)], tests: &[Program]) -> Self {
        let tests = tests
            .iter()
            .map(|test| {
                let mut splitter = Splitter::default();
                let rest = splitter.rest(test.ir(), true);

                Split {
                    rest: Program::from_ir(rest),
                    accumulators: splitter.accumulators,
                }
            })
            .collect();

        Self {
            tests,
            lets: vec![true; lets.len()],
        }
    }

    /// The split that streams nothing: every test is its own rest program and every let is
    /// evaluated.
    #[must_use]
    pub fn unsplit(lets: &[(QName, Program)], tests: &[Program]) -> Self {
        let tests = tests
            .iter()
            .map(|test| Split {
                rest: test.clone(),
                accumulators: Vec::new(),
            })
            .collect();

        Self {
            tests,
            lets: vec![true; lets.len()],
        }
    }

    /// The split of every test, in order.
    #[must_use]
    pub fn tests(&self) -> &[Split] {
        &self.tests
    }

    /// Whether the let `index` is evaluated by the rest programs.
    #[must_use]
    pub fn evaluates_let(&self, index: usize) -> bool {
        self.lets.get(index).copied().unwrap_or(false)
    }
}

/// One test split into its accumulators and the program that reads their results.
#[derive(Debug, Clone)]
pub struct Split {
    /// The test with the streamed parts replaced by slots.
    rest: Program,
    /// The streamed parts, slot `n` of the rest program reads accumulator `n`.
    accumulators: Vec<Accumulator>,
}

impl Split {
    /// The program that remains: slot `n` stands for `accumulators()[n]`.
    #[must_use]
    pub fn rest(&self) -> &Program {
        &self.rest
    }

    /// The streamed parts of the test.
    #[must_use]
    pub fn accumulators(&self) -> &[Accumulator] {
        &self.accumulators
    }

    /// Whether any part of the test is streamed.
    #[must_use]
    pub fn is_streamed(&self) -> bool {
        !self.accumulators.is_empty()
    }
}

/// Replaces the streamable subexpressions of one program at the rule focus by slots.
#[derive(Default)]
struct Splitter {
    /// The accumulators found so far, slot `n` reads `accumulators[n]`.
    accumulators: Vec<Accumulator>,
}

impl Splitter {
    /// The rest of `ir`; `ebv` is true where only the effective boolean value is used.
    fn rest(&mut self, ir: &Ir, ebv: bool) -> Ir {
        if let Some(slot) = self.accumulator(ir, ebv) {
            return slot;
        }
        match ir {
            Ir::And { operands } => Ir::And {
                operands: self.all(operands, true),
            },
            Ir::Or { operands } => Ir::Or {
                operands: self.all(operands, true),
            },
            Ir::If {
                condition,
                then,
                otherwise,
            } => Ir::If {
                condition: Box::new(self.rest(condition, true)),
                then: Box::new(self.rest(then, ebv)),
                otherwise: Box::new(self.rest(otherwise, ebv)),
            },
            Ir::Sequence { items } => Ir::Sequence {
                items: self.all(items, false),
            },
            Ir::For { var, source, body } => Ir::For {
                var: var.clone(),
                source: Box::new(self.rest(source, false)),
                body: Box::new(self.rest(body, false)),
            },
            Ir::Quantified {
                every,
                var,
                source,
                test,
            } => Ir::Quantified {
                every: *every,
                var: var.clone(),
                source: Box::new(self.rest(source, false)),
                test: Box::new(self.rest(test, true)),
            },
            Ir::Call {
                function: function @ FunctionRef::BuiltIn(built_in),
                args,
            } => Ir::Call {
                function: function.clone(),
                args: self.all(args, matches!(built_in, BuiltIn::Not | BuiltIn::Boolean)),
            },
            _ => self.operators(ir),
        }
    }

    /// The rest of an operator whose operands are used as values, anything else is kept.
    fn operators(&mut self, ir: &Ir) -> Ir {
        match ir {
            Ir::Range { from, to } => Ir::Range {
                from: Box::new(self.rest(from, false)),
                to: Box::new(self.rest(to, false)),
            },
            Ir::Arithmetic { head, tail } => Ir::Arithmetic {
                head: Box::new(self.rest(head, false)),
                tail: tail
                    .iter()
                    .map(|(op, operand)| (*op, self.rest(operand, false)))
                    .collect(),
            },
            Ir::Unary { negate, expr } => Ir::Unary {
                negate: *negate,
                expr: Box::new(self.rest(expr, false)),
            },
            Ir::GeneralCompare { op, left, right } => Ir::GeneralCompare {
                op: *op,
                left: Box::new(self.rest(left, false)),
                right: Box::new(self.rest(right, false)),
            },
            Ir::ValueCompare { op, left, right } => Ir::ValueCompare {
                op: *op,
                left: Box::new(self.rest(left, false)),
                right: Box::new(self.rest(right, false)),
            },
            Ir::NodeCompare { op, left, right } => Ir::NodeCompare {
                op: *op,
                left: Box::new(self.rest(left, false)),
                right: Box::new(self.rest(right, false)),
            },
            Ir::Cast {
                expr,
                target,
                optional,
            } => Ir::Cast {
                expr: Box::new(self.rest(expr, false)),
                target: *target,
                optional: *optional,
            },
            Ir::Castable {
                expr,
                target,
                optional,
            } => Ir::Castable {
                expr: Box::new(self.rest(expr, false)),
                target: *target,
                optional: *optional,
            },
            Ir::InstanceOf { expr, target } => Ir::InstanceOf {
                expr: Box::new(self.rest(expr, false)),
                target: target.clone(),
            },
            Ir::Treat { expr, target } => Ir::Treat {
                expr: Box::new(self.rest(expr, false)),
                target: target.clone(),
            },
            Ir::Literal { .. }
            | Ir::Empty
            | Ir::ContextItem
            | Ir::Root
            | Ir::Var { .. }
            | Ir::Slot { .. }
            | Ir::Step { .. }
            | Ir::Path { .. }
            | Ir::Filter { .. }
            | Ir::Set { .. }
            | Ir::And { .. }
            | Ir::Or { .. }
            | Ir::If { .. }
            | Ir::Sequence { .. }
            | Ir::For { .. }
            | Ir::Quantified { .. }
            | Ir::Call { .. } => ir.clone(),
        }
    }

    /// The rest of every operand of `irs`.
    fn all(&mut self, irs: &[Ir], ebv: bool) -> Vec<Ir> {
        irs.iter().map(|ir| self.rest(ir, ebv)).collect()
    }

    /// The slot for `ir` if it is an accumulator form, registering the accumulator.
    fn accumulator(&mut self, ir: &Ir, ebv: bool) -> Option<Ir> {
        if let Ir::Call {
            function: FunctionRef::BuiltIn(built_in),
            args,
        } = ir
        {
            let [path] = args.as_slice() else {
                return None;
            };
            let (fold, negate) = match built_in {
                BuiltIn::Count => (FoldKind::Count, false),
                BuiltIn::Exists | BuiltIn::Boolean => (FoldKind::Exists, false),
                BuiltIn::Empty | BuiltIn::Not => (FoldKind::Exists, true),
                _ => return None,
            };
            let slot = self.slot(path, fold)?;

            return Some(if negate {
                Ir::Call {
                    function: FunctionRef::BuiltIn(BuiltIn::Not),
                    args: vec![slot],
                }
            } else {
                slot
            });
        }

        let node_valued = matches!(ir, Ir::Step { .. } | Ir::Path { .. });
        if ebv && node_valued {
            self.slot(ir, FoldKind::Exists)
        } else {
            None
        }
    }

    /// Registers the accumulator folding the path `path` and returns the slot reading it.
    fn slot(&mut self, path: &Ir, fold: FoldKind) -> Option<Ir> {
        let (scope, candidate, value) = streamable(path)?;
        self.accumulators.push(Accumulator {
            scope,
            candidates: vec![candidate],
            value,
            fold,
        });

        Some(Ir::Slot {
            index: self.accumulators.len().saturating_sub(1),
        })
    }
}

/// Splits a path into its scope, the steps from the scope to the candidate elements and the
/// value program for a trailing attribute step. `None` unless the path is a forward path of
/// child and descendant steps with name tests, optionally from the document or a number of
/// ancestors of the context, ending in an element step or one attribute step.
fn streamable(ir: &Ir) -> Option<(Scope, Vec<NeedStep>, Option<Program>)> {
    let mut steps = match ir {
        Ir::Path { steps } => steps.as_slice(),
        Ir::Step { .. } => from_ref(ir),
        _ => return None,
    };
    let scope = if let [Ir::Root, rest @ ..] = steps {
        steps = rest;

        Scope::Document
    } else {
        if let [Ir::ContextItem, rest @ ..] = steps {
            steps = rest;
        }
        let mut up = 0;
        while let [Ir::Step { step }, rest @ ..] = steps {
            if step.axis != Axis::Parent
                || !matches!(step.test, NodeTest::AnyKind)
                || !step.predicates.is_empty()
            {
                break;
            }
            up += 1;
            steps = rest;
        }

        Scope::Context { up }
    };

    let mut candidate = Vec::new();
    let mut value = None;
    for (position, ir) in steps.iter().enumerate() {
        let Ir::Step { step } = ir else {
            return None;
        };
        if !step.predicates.is_empty() {
            return None;
        }
        let last = position + 1 == steps.len();
        match (step.axis, &step.test) {
            (Axis::Child, test) => candidate.push(NeedStep::Child(element_test(test)?)),
            (Axis::Descendant, test) => {
                candidate.push(NeedStep::Descendants);
                candidate.push(NeedStep::Child(element_test(test)?));
            }
            (Axis::DescendantOrSelf, NodeTest::AnyKind) if !last => {
                candidate.push(NeedStep::Descendants);
            }
            (Axis::Attribute, _) if last => value = Some(Program::from_ir(ir.clone())),
            _ => return None,
        }
    }

    matches!(candidate.last(), Some(NeedStep::Child(_))).then_some((scope, candidate, value))
}

/// The name test of an element step, `None` for a test that is not about elements.
fn element_test(test: &NodeTest) -> Option<NameTest> {
    match test {
        NodeTest::Name(test) | NodeTest::Element(Some(test)) => Some(test.clone()),
        NodeTest::Element(None) => Some(NameTest {
            namespace: NamespaceTest::Any,
            local: None,
        }),
        NodeTest::AnyKind | NodeTest::Text | NodeTest::Document | NodeTest::Attribute(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::program::{BuiltIn, FunctionRef, Ir};
    use crate::{Expr, Program, StaticContext};

    use super::super::super::projection::NeedStep;
    use super::super::{Accumulator, FoldKind, Scope};
    use super::{RuleSplit, Split};

    #[test]
    fn counts_and_existence_become_accumulators() {
        for (test, accumulators, rest) in [
            ("count(l) = 3", vec!["count(./l)"], "$0 = 3"),
            ("count(//l) = 4", vec!["count(//l)"], "$0 = 4"),
            ("exists(s/l/v)", vec!["exists(./s/l/v)"], "$0"),
            ("empty(l/e)", vec!["exists(./l/e)"], "not($0)"),
            ("not(l/d)", vec!["exists(./l/d)"], "not($0)"),
            (
                "l/c and not(//q)",
                vec!["exists(./l/c)", "exists(//q)"],
                "$0 and not($1)",
            ),
            ("count(../v) = 2", vec!["count(../v)"], "$0 = 2"),
            ("count(.//a) = 3", vec!["count(.//a)"], "$0 = 3"),
            ("count(l/@t) = 3", vec!["count(./l/@t)"], "$0 = 3"),
        ] {
            let expected: (Vec<String>, String) = (
                accumulators.into_iter().map(str::to_owned).collect(),
                rest.to_owned(),
            );
            assert_eq!(render(&split(test)), expected, "{test}");
        }
    }

    #[test]
    fn out_of_scope_forms_stay_in_the_rest() {
        for test in [
            "count(following::x) = 0",
            "count(l[1]/v) = 2",
            "count((l, s)) = 4",
            "string(.) = ''",
            "exists(@x)",
        ] {
            assert!(!split(test).is_streamed(), "{test}");
        }
        assert_eq!(
            render(&split("count(l) = last()")),
            (vec!["count(./l)".to_owned()], "$0 = last()".to_owned())
        );
    }

    fn split(test: &str) -> Split {
        let program = Program::compile(&Expr::parse(test).unwrap(), &StaticContext::new()).unwrap();

        RuleSplit::new(&[], &[program]).tests()[0].clone()
    }

    /// The accumulators as `count(./a/b)` and the rest with slots as `$n`.
    fn render(split: &Split) -> (Vec<String>, String) {
        let accumulators = split.accumulators().iter().map(accumulator).collect();

        (accumulators, show(split.rest().ir()))
    }

    fn accumulator(accumulator: &Accumulator) -> String {
        let mut path = match accumulator.scope {
            Scope::Document => String::new(),
            Scope::Context { up: 0 } => ".".to_owned(),
            Scope::Context { up } => vec![".."; up].join("/"),
        };
        for step in &accumulator.candidates[0] {
            match step {
                NeedStep::Child(test) => {
                    path.push('/');
                    path.push_str(test.local.as_deref().unwrap_or("*"));
                }
                NeedStep::Descendants => path.push('/'),
            }
        }
        if accumulator.value.is_some() {
            path.push_str("/@t");
        }
        let fold = match accumulator.fold {
            FoldKind::Count => "count",
            FoldKind::Exists => "exists",
        };

        format!("{fold}({path})")
    }

    fn show(ir: &Ir) -> String {
        match ir {
            Ir::Slot { index } => format!("${index}"),
            Ir::Literal { value } => format!("{value:?}")
                .trim_start_matches("Integer(")
                .trim_end_matches(')')
                .to_owned(),
            Ir::GeneralCompare { left, right, .. } => format!("{} = {}", show(left), show(right)),
            Ir::And { operands } => operands.iter().map(show).collect::<Vec<_>>().join(" and "),
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Not),
                args,
            } => format!("not({})", show(&args[0])),
            Ir::Call {
                function: FunctionRef::BuiltIn(BuiltIn::Last),
                ..
            } => "last()".to_owned(),
            other => format!("{other:?}"),
        }
    }
}
