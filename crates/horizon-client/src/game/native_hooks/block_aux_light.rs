use super::*;
use mod_api::ModBlockEntity;

impl Game<'_> {
    /// The extra block light the mod block entity at `pos`, of block `block`, gives off (see
    /// `block_aux_light`). Asked on the client thread at the end of a tick, once for each copy
    /// that asked with `request_model_data_update`. Client-side.
    pub(in crate::game) fn native_block_aux_light(
        &self,
        pos: [i32; 3],
        block: &str,
        state: BlockStateId,
        entity: &ModBlockEntity,
        level: &mut Option<u8>,
    ) {
        self.fire_block_aux_light(pos, block, state, entity, level);
    }
}
