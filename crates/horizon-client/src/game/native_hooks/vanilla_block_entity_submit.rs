use super::*;

impl Game<'_> {
    /// Vanilla block entity `block` at `pos`, in state `state`, was drawn by its vanilla renderer
    /// this frame (`BlockEntityRenderer.submit`): a mod adds geometry under `draw`, posed at the
    /// block's lower north-west corner, or sets `canceled` to leave the vanilla geometry out.
    pub(in crate::game) fn native_vanilla_block_entity_submit(
        &self,
        pos: [i32; 3],
        block: &str,
        state: BlockStateId,
        draw: &mut BlockEntityDraw,
        canceled: &mut bool,
    ) {
        self.fire_vanilla_block_entity_submit(pos, block, state, draw, canceled);
    }
}
