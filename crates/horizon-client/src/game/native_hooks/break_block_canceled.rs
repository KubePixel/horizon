use super::*;

impl Game<'_> {
    /// A `break_block` listener kept the block `state` at `pos`. Server-side.
    pub(in crate::game) fn native_break_block_canceled(&mut self, pos: [i32; 3], state: BlockStateId) {
        self.fire_break_block_canceled(pos, state);
    }
}
