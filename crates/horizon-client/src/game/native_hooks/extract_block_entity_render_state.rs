use super::*;
use mod_api::ModBlockEntity;

impl Game<'_> {
    /// A mod block entity's render state is extracted (Fabric's `FabricRenderState` on
    /// `BlockEntityRenderState`): mods store their data on `data`.
    pub(in crate::game) fn native_extract_block_entity_render_state(
        &self,
        pos: [i32; 3],
        block: &str,
        state: BlockStateId,
        entity: &ModBlockEntity,
        data: &mut mod_api::RenderData,
    ) {
        self.fire_extract_block_entity_render_state(pos, block, state, entity, data);
    }
}
