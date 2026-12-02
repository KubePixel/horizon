use super::*;
use horizon_core::geometry::Direction;

impl Game<'_> {
    /// `IBlockExtension.getAppearance`: the state the block `state` at `pos` shows on `side`;
    /// `appearance` arrives as `state` and its parts may change it.
    pub(in crate::game) fn native_block_appearance(
        &self,
        state: BlockStateId,
        pos: BlockPos,
        side: Direction,
        query_state: Option<BlockStateId>,
        query_pos: Option<BlockPos>,
        appearance: &mut BlockStateId,
    ) {
        self.fire_block_appearance(state, pos, side, query_state, query_pos, appearance);
    }
}
