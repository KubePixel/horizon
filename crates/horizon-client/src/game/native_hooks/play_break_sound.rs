use super::*;
use horizon_core::position::BlockPos;

impl Game<'_> {
    /// Whether a block part played a broken block's sound itself
    /// (`IClientBlockExtensions.playBreakSound`), so vanilla's stays silent.
    pub(in crate::game) fn block_break_sound_handled(
        &mut self,
        state: BlockStateId,
        pos: [i32; 3],
    ) -> bool {
        let mut cancel = false;
        if mod_api::__private::has_scoped_hook(mod_api::HookId::PlayBreakSound) {
            self.native_play_break_sound(super::fire::PlayBreakSoundCall {
                state,
                pos: BlockPos::new(pos[0], pos[1], pos[2]),
                cancel: &mut cancel,
            });
        }
        cancel
    }

    pub(in crate::game) fn native_play_break_sound(
        &mut self,
        call: super::fire::PlayBreakSoundCall<'_>,
    ) {
        self.fire_play_break_sound(call);
    }
}
