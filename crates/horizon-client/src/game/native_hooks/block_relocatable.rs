use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IBlockExtension.getRelocability` for a moving structure's assembly: may the block
    /// `state` at `pos` be lifted out of the level as it is? `relocatable` starts true; the
    /// parts of the state's block may set it false. Server-side.
    #[inline(never)]
    pub(in crate::game) fn native_block_relocatable(
        &self,
        pos: BlockPos,
        state: BlockStateId,
        relocatable: &mut bool,
    ) {
        self.fire_block_relocatable(pos, state, relocatable);
    }
}
