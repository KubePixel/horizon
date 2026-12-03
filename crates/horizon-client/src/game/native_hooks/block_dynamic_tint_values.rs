use super::*;

impl Game<'_> {
    /// The dynamic tint values of the block `state` at `pos`, by tint index; asked at the tick-end
    /// pass of the model data store. Client-side.
    pub(in crate::game) fn native_block_dynamic_tint_values(
        &self,
        state: BlockStateId,
        pos: BlockPos,
        values: &mut Vec<u32>,
    ) {
        self.fire_block_dynamic_tint_values(state, pos, values);
    }
}
