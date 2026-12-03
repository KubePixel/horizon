use super::*;
use mod_api::ModelEntry;

impl Game<'_> {
    /// `IBlockExtension.getModelData`: what the parts of the block `state` add at `pos` to the
    /// model data the tick-end pass is building. Client-side.
    pub(in crate::game) fn native_block_state_model_data(
        &self,
        state: BlockStateId,
        pos: BlockPos,
        data: &mut Vec<ModelEntry>,
    ) {
        self.fire_block_state_model_data(state, pos, data);
    }
}
