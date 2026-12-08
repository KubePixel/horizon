use super::*;

impl Game<'_> {
    /// The window's own player broke the block `state` at `pos`. Client-side.
    pub(in crate::game) fn native_client_player_broke_block(&mut self, pos: [i32; 3], state: BlockStateId) {
        self.fire_client_player_broke_block(pos, state);
    }

    /// `native_client_player_broke_block` when a mod listens.
    pub(in crate::game) fn client_player_broke_block(&mut self, pos: [i32; 3], state: BlockStateId) {
        if mod_api::__private::listened(mod_api::HookId::ClientPlayerBrokeBlock) {
            self.native_client_player_broke_block(pos, state);
        }
    }
}
