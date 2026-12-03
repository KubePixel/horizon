use super::*;

impl GameLevel<'_> {
    /// `IBlockExtension.getRelocability` for a piston's structure and a moving structure's
    /// assembly: may the block `state` at `pos` be moved as it is? `relocatable` starts true; the
    /// parts of the state's block may set it false. Server-side.
    #[inline(never)]
    pub(in crate::game) fn native_block_relocatable_in_level(
        &self,
        pos: BlockPos,
        state: BlockStateId,
        relocatable: &mut bool,
    ) {
        self.fire_block_relocatable_in_level(pos, state, relocatable);
    }
}
