use super::*;

/// The hook points. Each does nothing in Horizon.
impl GameLevel<'_> {
    /// `IBlockExtension.getRelocability`, for a moving structure's assembly and a piston's
    /// structure: may the block `state` at `pos` be moved as it is? `relocatable` starts true; the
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
