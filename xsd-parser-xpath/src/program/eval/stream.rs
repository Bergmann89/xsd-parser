//! Evaluation of the accumulator slots of a streamed program.

use crate::node::XNode;
use crate::program::context::DynamicContext;
use crate::program::ir::Ir;
use crate::program::SlotValue;
use crate::value::{EvalError, Item, Sequence};

use super::{Evaluator, Focus};

impl<'a, N> Evaluator<'_, 'a, N>
where
    N: XNode<'a>,
{
    /// The value of the keyed accumulator `index` for the atomized value of `key`.
    pub(super) fn slot_lookup(
        &mut self,
        index: usize,
        key: &Ir,
        focus: &Focus<N>,
    ) -> Result<Sequence<N>, EvalError> {
        let key = self.eval(key, focus).map(|key| key.atomize());
        let slot = self.ctx.slot(index).ok_or_else(|| missing_slot(index))?;

        slot.lookup(key)
            .map(|values| values.into_iter().map(Item::Atomic).collect())
    }

    /// The value of accumulator `index`, an error if the slot holds one or does not exist.
    pub(super) fn slot(
        ctx: &DynamicContext<'a, N>,
        index: usize,
    ) -> Result<Sequence<N>, EvalError> {
        match ctx.slot(index).map(SlotValue::scalar_result) {
            Some(Ok(values)) => Ok(values.iter().cloned().map(Item::Atomic).collect()),
            Some(Err(error)) => Err(error),
            None => Err(missing_slot(index)),
        }
    }
}

/// `XPDY0002`: the dynamic context holds no value for slot `index`.
fn missing_slot(index: usize) -> EvalError {
    EvalError::new("XPDY0002", format!("no value for slot {index}"))
}

#[cfg(test)]
mod tests {
    use crate::program::ir::{BuiltIn, FunctionRef, Ir};
    use crate::program::SlotValue;
    use crate::{AtomicValue, DynamicContext, EvalError, Program, RoxNode};

    #[test]
    fn slots_are_read_lazily() {
        let doc = roxmltree::Document::parse("<r/>").unwrap();
        let error = EvalError::new("FORG0001", "bad");
        let slots = vec![
            SlotValue::scalar(Ok(vec![AtomicValue::Integer(3)])),
            SlotValue::scalar(Err(error.clone())),
        ];
        let ctx = DynamicContext::new(RoxNode::root(&doc)).slots(slots);
        let program = |ir| Program::from_ir(ir);
        let slot = |index| Ir::Slot { index };
        let no = Ir::Call {
            function: FunctionRef::BuiltIn(BuiltIn::False),
            args: vec![],
        };

        let read = program(slot(0)).evaluate(&ctx).unwrap();
        assert_eq!(read.atomize(), [AtomicValue::Integer(3)]);
        let masked = program(Ir::And {
            operands: vec![no, slot(1)],
        });
        assert_eq!(
            masked.evaluate(&ctx).unwrap().effective_boolean_value(),
            Ok(false)
        );
        assert_eq!(program(slot(1)).evaluate(&ctx).map(|_| ()), Err(error));
        assert_eq!(
            program(slot(7)).evaluate(&ctx).map_err(|e| e.code),
            Err("XPDY0002")
        );
    }
}
