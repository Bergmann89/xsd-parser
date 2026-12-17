//! Evaluation of the accumulator slots of a streamed program.

use crate::node::XNode;
use crate::program::{context::DynamicContext, ir::Ir, SlotValue};
use crate::value::{EvalError, Item, Sequence};

use super::{Evaluator, Focus};

impl<'a, TNode> Evaluator<'_, 'a, TNode>
where
    TNode: XNode<'a>,
{
    /// The value of the keyed accumulator `index` for the atomized value of `key`.
    pub(super) fn slot_lookup(
        &mut self,
        index: usize,
        key: &Ir,
        focus: &Focus<TNode>,
    ) -> Result<Sequence<TNode>, EvalError> {
        let key = self.eval(key, focus).map(|key| key.atomize());
        let slot = self
            .ctx
            .slot(index)
            .ok_or_else(|| EvalError::missing_slot(index))?;

        slot.lookup(key, self.ctx.pass())
            .map(|values| values.into_iter().map(Item::Atomic).collect())
    }

    /// The value of accumulator `index`, an error if the slot holds one or does not exist.
    pub(super) fn slot(
        ctx: &DynamicContext<'a, TNode>,
        index: usize,
    ) -> Result<Sequence<TNode>, EvalError> {
        match ctx.slot(index).map(SlotValue::scalar_result) {
            Some(Ok(values)) => Ok(values.iter().cloned().map(Item::Atomic).collect()),
            Some(Err(error)) => Err(error),
            None => Err(EvalError::missing_slot(index)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use roxmltree::Document;

    use crate::program::ir::{BuiltIn, FunctionRef, Ir};
    use crate::program::SlotValue;
    use crate::{AtomicValue, DynamicContext, EvalError, Program, RoxNode};

    #[test]
    fn slots_are_read_lazily() -> Result<(), Box<dyn Error>> {
        let doc = Document::parse("<r/>")?;
        let error = EvalError::new("FORG0001", "bad");
        let slots = vec![
            SlotValue::Scalar(Ok(vec![AtomicValue::from(3)])),
            SlotValue::Scalar(Err(error.clone())),
        ];
        let ctx = DynamicContext::new(RoxNode::root(&doc)).slots(slots);
        let no = Ir::Call {
            function: FunctionRef::BuiltIn(BuiltIn::False),
            args: vec![],
        };

        let read = Program::from_ir(slot(0)).evaluate(&ctx)?;
        assert_eq!(read.atomize(), [AtomicValue::from(3)]);
        let masked = Program::from_ir(Ir::And {
            operands: vec![no, slot(1)],
        });
        assert_eq!(masked.evaluate(&ctx)?.effective_boolean_value(), Ok(false));
        assert_eq!(
            Program::from_ir(slot(1)).evaluate(&ctx).map(|_| ()),
            Err(error)
        );
        assert_eq!(
            Program::from_ir(slot(7)).evaluate(&ctx).map_err(|e| e.code),
            Err("XPDY0002")
        );

        Ok(())
    }

    fn slot(index: usize) -> Ir {
        Ir::Slot { index }
    }
}
