use super::*;
use mod_api::{ModBlockEntity, ModelEntry};

impl Game<'_> {
    /// The model data of the mod block entity at `pos`, of block `block`
    /// (NeoForge's `IBlockEntityExtension.getModelData`): push a `ModelEntry` per property that is
    /// set, by the id `native_register_model_properties` registered. Asked on the client thread at
    /// the end of a tick, once for each copy that asked with `request_model_data_update`. Client-side.
    pub(in crate::game) fn native_block_model_data(
        &self,
        pos: [i32; 3],
        block: &str,
        state: BlockStateId,
        entity: &ModBlockEntity,
        data: &mut Vec<ModelEntry>,
    ) {
        self.fire_block_model_data(pos, block, state, entity, data);
    }
}
