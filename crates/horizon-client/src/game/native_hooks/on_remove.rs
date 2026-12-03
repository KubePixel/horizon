use super::*;

impl GameLevel<'_> {
    /// `Block.onRemove`: the block `state` at `pos` was replaced by `new_state` (`moved`: by a
    /// piston) before the neighbours were told. `ticks` is the write's.
    #[inline(always)]
    pub(in crate::game) fn native_on_remove(
        &mut self,
        ticks: &mut Ticks,
        dimension: LevelDimension,
        pos: BlockPos,
        state: BlockStateId,
        new_state: BlockStateId,
        moved: bool,
    ) {
        self.fire_on_remove(ticks, dimension, pos, state, new_state, moved);
    }
}
